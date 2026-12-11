use app::models::{DeliveryMethod, Order, OrderItem, OrderStatus, PaymentKind, Product, ProductVariant, Size};
use app::payments::fake_charges;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn helmet_size(size: Size) -> (i64, i64) {
    let product = Product::query()
        .filter(Product::slug.eq("apex-carbon"))
        .first_or_fail()
        .await
        .unwrap();
    let variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .filter(ProductVariant::size.eq(size))
        .first_or_fail()
        .await
        .unwrap();

    (product.id, variant.id)
}

async fn gloves_id() -> i64 {
    Product::query()
        .filter(Product::slug.eq("kevlar-moto-riding-gloves"))
        .first_or_fail()
        .await
        .unwrap()
        .id
}

/// The helmet in L plus the gloves: 6,100,000 paisa, above the free-shipping threshold.
async fn two_item_cart() -> Value {
    let (helmet, variant) = helmet_size(Size::L).await;
    let gloves = gloves_id().await;

    json!([
        { "product_id": helmet, "variant_id": variant, "quantity": 1 },
        { "product_id": gloves, "variant_id": null, "quantity": 1 }
    ])
}

fn delivery(method: &str) -> Value {
    json!({
        "label": "Home",
        "recipient": "Siddhartha Thapa",
        "email": "siddhartha@example.com",
        "phone": "+977 9800000000",
        "address_line": "House 42, Lazimpat Road",
        "city": "Kathmandu",
        "zone": "Kathmandu Metro",
        "postal_code": "44600",
        "delivery_method": method
    })
}

fn checkout_session(cart: Value, method: &str) -> Value {
    json!({ "cart": cart, "checkout": delivery(method) })
}

async fn latest_order() -> Order {
    Order::query().order_by(Order::id.desc()).first_or_fail().await.unwrap()
}

#[laravel::test]
async fn cod_writes_a_pending_order_with_item_snapshots(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    let placed = app
        .post("/checkout/payment")
        .with_session(checkout_session(cart, "standard"))
        .form([("payment_method", "cod")])
        .await;
    placed.assert_redirect_contains("/checkout/success");

    let order = latest_order().await;
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!(order.payment_method, PaymentKind::Cod);
    assert_eq!(order.subtotal_paisa, 6_100_000);
    assert_eq!(order.shipping_paisa, 0, "NPR 61,000 clears the threshold");
    assert_eq!(order.total_paisa, 6_100_000);
    assert_eq!(order.currency, "NPR");
    assert_eq!(order.email, "siddhartha@example.com");
    assert_eq!(order.name, "Siddhartha Thapa");
    assert!(order.gateway_ref.is_none(), "COD has no gateway reference");

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await
        .unwrap();

    assert_eq!(items.len(), 2);
    assert_eq!(
        items
            .iter()
            .map(|item| item.unit_price_paisa * item.quantity)
            .sum::<i64>(),
        6_100_000
    );
    assert!(
        items.iter().any(|item| item.variant_label.as_deref() == Some("Size L")),
        "the chosen size is snapshotted"
    );

    let helmet = Product::query()
        .filter(Product::slug.eq("apex-carbon"))
        .first_or_fail()
        .await
        .unwrap();
    assert!(
        items.iter().any(|item| item.product_name == helmet.name),
        "the product name is snapshotted"
    );
}

#[laravel::test]
async fn cod_never_calls_a_gateway(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    app.post("/checkout/payment")
        .with_session(checkout_session(cart, "standard"))
        .form([("payment_method", "cod")])
        .await
        .assert_redirect_contains("/checkout/success");

    let order = latest_order().await;
    assert!(
        fake_charges().iter().all(|charge| charge.order_number != order.number),
        "cash on delivery must not start a gateway charge"
    );
}

#[laravel::test]
async fn the_gateway_receives_the_server_total_and_ignores_a_tampered_one(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    app.post("/checkout/payment")
        .with_session(checkout_session(cart, "standard"))
        .form([
            ("payment_method", "esewa"),
            // The client tries to pay one paisa; the server must ignore both.
            ("total_paisa", "1"),
            ("amount", "1"),
            ("shipping_paisa", "0"),
        ])
        .await
        .assert_redirect_contains("/checkout/success");

    let order = latest_order().await;
    assert_eq!(order.total_paisa, 6_100_000, "totals come from the database");
    assert_eq!(order.status, OrderStatus::Pending, "a redirect is not a payment");

    // eSewa's signed transaction_uuid is stored before the form is shown.
    assert_eq!(order.gateway_ref.as_deref(), Some(order.number.as_str()));

    let charge = fake_charges()
        .into_iter()
        .find(|charge| charge.order_number == order.number)
        .expect("the fake gateway was asked to charge");

    assert_eq!(charge.amount_paisa, order.total_paisa);
    assert_eq!(charge.method, PaymentKind::Esewa);
}

#[laravel::test]
async fn an_empty_cart_cannot_check_out(app: Application) {
    seeded(&app).await;

    let blocked = app
        .post("/checkout/payment")
        .with_session(json!({ "checkout": delivery("standard") }))
        .form([("payment_method", "cod")])
        .await;

    blocked.assert_redirect_to("/cart");
    assert_eq!(Order::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn the_address_form_reports_validation_errors(app: Application) {
    seeded(&app).await;

    let rejected = app
        .post("/checkout/delivery")
        .form([("recipient", ""), ("email", "not-an-email"), ("phone", "12")])
        .await;

    rejected
        .assert_redirect_to("/checkout/delivery")
        .assert_session_present("checkout_error");
    assert_eq!(Order::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_valid_address_moves_to_the_delivery_step(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    let stored = app
        .post("/checkout/delivery")
        .with_session(json!({ "cart": cart }))
        .form([
            ("label", "Workshop"),
            ("recipient", "Siddhartha Thapa"),
            ("email", "siddhartha@example.com"),
            ("phone", "+977 9800000000"),
            ("address_line", "House 42, Lazimpat Road"),
            ("city", "Kathmandu"),
            ("zone", "Kathmandu Metro"),
            ("postal_code", "44600"),
        ])
        .await;

    stored
        .assert_redirect_to("/checkout/delivery-method")
        .assert_session_has("checkout.recipient", "Siddhartha Thapa")
        .assert_session_has("checkout.label", "Workshop")
        .assert_session_has("checkout.delivery_method", "standard");
}

#[laravel::test]
async fn express_delivery_adds_its_rate_to_the_order(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    app.post("/checkout/payment")
        .with_session(checkout_session(cart, "express"))
        .form([("payment_method", "cod")])
        .await
        .assert_redirect_contains("/checkout/success");

    let order = latest_order().await;
    assert_eq!(order.delivery_method, DeliveryMethod::Express);
    assert_eq!(order.shipping_paisa, 270_000);
    assert_eq!(order.total_paisa, order.subtotal_paisa + 270_000);
}

#[laravel::test]
async fn the_review_page_recomputes_totals_for_the_chosen_method(app: Application) {
    seeded(&app).await;
    let cart = two_item_cart().await;

    app.get("/checkout/payment")
        .with_session(checkout_session(cart, "express"))
        .await
        .assert_inertia()
        .component("CheckoutPayment")
        .equals("totals.subtotal_paisa", 6_100_000)
        .equals("totals.shipping_paisa", 270_000)
        .equals("totals.total_paisa", 6_370_000);
}

#[laravel::test]
async fn later_steps_require_a_delivery_address(app: Application) {
    seeded(&app).await;

    app.get("/checkout/payment")
        .await
        .assert_redirect_to("/checkout/delivery");

    app.get("/checkout/delivery-method")
        .await
        .assert_redirect_to("/checkout/delivery");
}
