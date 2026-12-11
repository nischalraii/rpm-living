use app::mail::{AdminOrderNotice, OrderReceipt};
use app::models::{DeliveryMethod, Order, OrderItem, OrderStatus, PaymentKind, Product, ProductVariant, Size};
use app::payments::esewa_signature;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

const ESEWA_SECRET: &str = "test-esewa-secret";
const ORDER_NUMBER: &str = "RPM-2026-000001";
const TOTAL_PAISA: i64 = 9_700_000;

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn helmet_large() -> (i64, i64) {
    let product = Product::query()
        .filter(Product::slug.eq("apex-carbon"))
        .first_or_fail()
        .await
        .unwrap();
    let variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .filter(ProductVariant::size.eq(Size::L))
        .first_or_fail()
        .await
        .unwrap();

    (product.id, variant.id)
}

/// A pending order with two large helmets at 48,500 each: NPR 97,000.
async fn pending_order(app: &Application, method: PaymentKind, gateway_ref: Option<&str>) -> (Order, i64, i64) {
    seeded(app).await;
    let (product_id, variant_id) = helmet_large().await;
    let product = Product::query().find_or_fail(product_id).await.unwrap();

    let order = create!(Order {
        number: ORDER_NUMBER,
        email: "siddhartha@example.com",
        name: "Siddhartha Thapa",
        phone: "+977 9800000000",
        address_line: "House 42, Lazimpat Road",
        city: "Kathmandu",
        zone: "Kathmandu Metro",
        postal_code: Some("44600".to_string()),
        delivery_method: DeliveryMethod::Standard,
        subtotal_paisa: TOTAL_PAISA,
        shipping_paisa: 0,
        total_paisa: TOTAL_PAISA,
        payment_method: method,
        gateway_ref: gateway_ref.map(str::to_string),
    })
    .await
    .unwrap();

    create!(OrderItem {
        order_id: order.id,
        product_id: Some(product_id),
        variant_id: Some(variant_id),
        product_name: product.name,
        variant_label: Some("Size L".to_string()),
        unit_price_paisa: 4_850_000,
        quantity: 2,
    })
    .await
    .unwrap();

    (order, product_id, variant_id)
}

async fn stock_of(variant_id: i64) -> i64 {
    ProductVariant::query().find_or_fail(variant_id).await.unwrap().stock
}

async fn reload(order_id: i64) -> Order {
    Order::query().find_or_fail(order_id).await.unwrap()
}

fn encode_query(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '+' => "%2B".to_string(),
            '/' => "%2F".to_string(),
            '=' => "%3D".to_string(),
            '%' => "%25".to_string(),
            _ => character.to_string(),
        })
        .collect()
}

fn esewa_data(amount: &str, secret: &str) -> String {
    let signature = esewa_signature(amount, ORDER_NUMBER, "EPAYTEST", secret);
    let payload = json!({
        "status": "COMPLETE",
        "total_amount": amount,
        "transaction_uuid": ORDER_NUMBER,
        "transaction_code": "ESW-TXN-1",
        "product_code": "EPAYTEST",
        "signed_field_names": "total_amount,transaction_uuid,product_code",
        "signature": signature,
    });

    BASE64.encode(serde_json::to_vec(&payload).unwrap())
}

#[laravel::test]
async fn a_valid_esewa_payment_pays_the_order_exactly_once(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Esewa, Some(ORDER_NUMBER)).await;
    assert_eq!(stock_of(variant_id).await, 5);

    let http = client::fake().with(
        "rc-epay.esewa.com.np/*",
        json!({
            "status": "COMPLETE",
            "total_amount": "97000.00",
            "transaction_code": "ESW-TXN-1",
        }),
    );
    let mail = mail::fake();

    let data = esewa_data("97000.00", ESEWA_SECRET);
    let url = format!("/checkout/success?data={}", encode_query(&data));

    app.get(&url)
        .await
        .assert_inertia()
        .component("CheckoutReturn")
        .equals("outcome", "success");

    let paid = reload(order.id).await;
    assert_eq!(paid.status, OrderStatus::Paid);
    assert!(paid.paid_at.is_some());
    assert_eq!(paid.gateway_txn_id.as_deref(), Some("ESW-TXN-1"));
    assert_eq!(stock_of(variant_id).await, 3, "two helmets leave stock");

    mail.assert_queued::<OrderReceipt>();
    mail.assert_queued::<AdminOrderNotice>();

    // The gateway's page is reloaded: status guard makes it a no-op.
    app.get(&url).await.assert_inertia().equals("outcome", "success");

    let replayed = reload(order.id).await;
    assert_eq!(replayed.status, OrderStatus::Paid);
    assert_eq!(stock_of(variant_id).await, 3, "stock must not drop twice");
    assert_eq!(mail.queued::<OrderReceipt>().len(), 1, "one receipt only");

    drop((http, mail));
}

#[laravel::test]
async fn an_esewa_signature_that_does_not_verify_is_rejected(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Esewa, Some(ORDER_NUMBER)).await;

    let http = client::fake().with(
        "rc-epay.esewa.com.np/*",
        json!({ "status": "COMPLETE", "total_amount": "97000.00" }),
    );
    let mail = mail::fake();

    let data = esewa_data("97000.00", "wrong-secret");
    let url = format!("/checkout/success?data={}", encode_query(&data));

    app.get(&url)
        .await
        .assert_inertia()
        .component("CheckoutReturn")
        .equals("outcome", "failure");

    assert_eq!(reload(order.id).await.status, OrderStatus::Pending);
    assert_eq!(stock_of(variant_id).await, 5);
    assert!(mail.queued::<OrderReceipt>().is_empty());

    drop((http, mail));
}

#[laravel::test]
async fn an_esewa_status_that_is_not_complete_changes_nothing(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Esewa, Some(ORDER_NUMBER)).await;

    let http = client::fake().with(
        "rc-epay.esewa.com.np/*",
        json!({ "status": "NOT_COMPLETE", "total_amount": "97000.00" }),
    );
    let mail = mail::fake();

    let data = esewa_data("97000.00", ESEWA_SECRET);
    let url = format!("/checkout/success?data={}", encode_query(&data));

    app.get(&url).await.assert_inertia().equals("outcome", "failure");

    assert_eq!(reload(order.id).await.status, OrderStatus::Pending);
    assert_eq!(stock_of(variant_id).await, 5);
    assert!(mail.queued::<OrderReceipt>().is_empty());

    drop((http, mail));
}

#[laravel::test]
async fn an_esewa_amount_mismatch_alerts_and_changes_nothing(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Esewa, Some(ORDER_NUMBER)).await;

    let http = client::fake().with(
        "rc-epay.esewa.com.np/*",
        json!({ "status": "COMPLETE", "total_amount": "1.00" }),
    );
    let mail = mail::fake();

    let data = esewa_data("97000.00", ESEWA_SECRET);
    let url = format!("/checkout/success?data={}", encode_query(&data));

    app.get(&url)
        .await
        .assert_inertia()
        .component("CheckoutReturn")
        .equals("outcome", "mismatch");

    assert_eq!(reload(order.id).await.status, OrderStatus::Pending);
    assert_eq!(stock_of(variant_id).await, 5);
    assert!(mail.queued::<OrderReceipt>().is_empty());

    drop((http, mail));
}

#[laravel::test]
async fn a_completed_khalti_lookup_pays_the_order(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Khalti, Some("pidx-abc")).await;

    let http = client::fake().with(
        "khalti.com/*",
        json!({
            "status": "Completed",
            "total_amount": TOTAL_PAISA,
            "transaction_id": "KHL-TXN-1",
        }),
    );
    let mail = mail::fake();

    app.get("/checkout/success?pidx=pidx-abc&status=Completed")
        .await
        .assert_inertia()
        .component("CheckoutReturn")
        .equals("outcome", "success");

    let paid = reload(order.id).await;
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.gateway_txn_id.as_deref(), Some("KHL-TXN-1"));
    assert_eq!(stock_of(variant_id).await, 3);
    mail.assert_queued::<OrderReceipt>();

    drop((http, mail));
}

#[laravel::test]
async fn a_pending_khalti_lookup_changes_nothing(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Khalti, Some("pidx-abc")).await;

    let http = client::fake().with(
        "khalti.com/*",
        json!({ "status": "Pending", "total_amount": TOTAL_PAISA }),
    );
    let mail = mail::fake();

    app.get("/checkout/success?pidx=pidx-abc&status=Completed")
        .await
        .assert_inertia()
        .equals("outcome", "failure");

    assert_eq!(reload(order.id).await.status, OrderStatus::Pending);
    assert_eq!(stock_of(variant_id).await, 5);
    assert!(mail.queued::<OrderReceipt>().is_empty());

    drop((http, mail));
}

#[laravel::test]
async fn a_khalti_amount_mismatch_changes_nothing(app: Application) {
    let (order, _, variant_id) = pending_order(&app, PaymentKind::Khalti, Some("pidx-abc")).await;

    let http = client::fake().with(
        "khalti.com/*",
        json!({ "status": "Completed", "total_amount": 100, "transaction_id": "KHL-TXN-1" }),
    );
    let mail = mail::fake();

    app.get("/checkout/success?pidx=pidx-abc&status=Completed")
        .await
        .assert_inertia()
        .equals("outcome", "mismatch");

    assert_eq!(reload(order.id).await.status, OrderStatus::Pending);
    assert_eq!(stock_of(variant_id).await, 5);
    assert!(mail.queued::<OrderReceipt>().is_empty());

    drop((http, mail));
}
