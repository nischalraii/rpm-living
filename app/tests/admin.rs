use app::models::{DeliveryMethod, Order, OrderItem, OrderStatus, PaymentKind, Product, ProductVariant, Size, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

const ADMIN_EMAIL: &str = "admin@rpmliving.com.np";
const ADMIN_PASSWORD: &str = "admin-test-password";

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn admin() -> User {
    User::query()
        .filter(User::email.eq(ADMIN_EMAIL))
        .first_or_fail()
        .await
        .unwrap()
}

async fn customer() -> User {
    User::query()
        .filter(User::email.eq("demo@rpmliving.com.np"))
        .first_or_fail()
        .await
        .unwrap()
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

/// A pending COD order for one large helmet, with one item snapshot.
async fn pending_cod_order(app: &Application) -> (Order, i64) {
    seeded(app).await;
    let (product_id, variant_id) = helmet_large().await;
    let product = Product::query().find_or_fail(product_id).await.unwrap();

    let order = create!(Order {
        number: "RPM-2026-700001",
        email: "siddhartha@example.com",
        name: "Siddhartha Thapa",
        phone: "+977 9800000000",
        address_line: "House 42, Lazimpat Road",
        city: "Kathmandu",
        zone: "Kathmandu Metro",
        postal_code: Some("44600".to_string()),
        delivery_method: DeliveryMethod::Standard,
        subtotal_paisa: 4_850_000,
        shipping_paisa: 0,
        total_paisa: 4_850_000,
        payment_method: PaymentKind::Cod,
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
        quantity: 1,
    })
    .await
    .unwrap();

    (order, variant_id)
}

async fn variant_stock(variant_id: i64) -> i64 {
    ProductVariant::query().find_or_fail(variant_id).await.unwrap().stock
}

#[laravel::test]
async fn a_guest_is_sent_to_the_login_page(app: Application) {
    seeded(&app).await;

    app.get("/admin/orders").await.assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn a_signed_in_customer_is_forbidden(app: Application) {
    seeded(&app).await;
    let customer = customer().await;

    app.get("/admin/orders").acting_as(&customer).await.assert_status(403);
}

#[laravel::test]
async fn the_seeded_admin_can_log_in_and_reach_the_orders_page(app: Application) {
    seeded(&app).await;

    let login = app
        .post("/admin/login")
        .form([("email", ADMIN_EMAIL), ("password", ADMIN_PASSWORD)])
        .await;
    login.assert_redirect_contains("/admin");

    app.get("/admin/orders")
        .with_cookies_from(&login)
        .await
        .assert_successful();
}

#[laravel::test]
async fn the_admin_can_create_a_product_with_an_image_and_sizes(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    let created = app
        .post("/admin/products")
        .attach(
            "image",
            Attachment::from_path("../frontend/assets/images/img-01.jpg").named("admin-helmet.jpg"),
        )
        .form([
            ("name", "Admin Test Helmet"),
            ("slug", "admin-test-helmet"),
            ("category", "helmets"),
            ("description", "A helmet created by the admin test."),
            ("price_npr", "12345"),
            ("is_active", "1"),
            ("stock_s", "2"),
            ("stock_m", "3"),
            ("stock_l", "4"),
            ("stock_xl", "5"),
        ])
        .acting_as(&admin)
        .await;
    created.assert_redirect_to("/admin/products");

    let product = Product::query()
        .filter(Product::slug.eq("admin-test-helmet"))
        .first_or_fail()
        .await
        .unwrap();

    assert_eq!(product.price_paisa, 1_234_500);
    assert!(product.is_active);
    assert!(
        product.featured_image_path.starts_with("products/")
            && product.featured_image_path != "products/placeholder.jpg",
        "the uploaded image path is stored, not the placeholder"
    );

    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .get()
        .await
        .unwrap();
    assert_eq!(variants.len(), 4);

    let large = variants.iter().find(|variant| variant.size == Size::L).unwrap();
    assert_eq!(large.stock, 4);

    let _ = tokio::fs::remove_file(format!("storage/app/public/{}", product.featured_image_path)).await;
}

#[laravel::test]
async fn editing_a_size_stock_persists(app: Application) {
    seeded(&app).await;
    let admin = admin().await;
    let (product_id, variant_id) = helmet_large().await;

    app.post(&format!("/admin/products/{product_id}"))
        .form([
            ("name", "Apex Carbon Helmet"),
            ("slug", "apex-carbon"),
            ("category", "helmets"),
            ("description", "Full-face carbon shell for sport and touring."),
            ("price_npr", "48500"),
            ("is_active", "1"),
            ("stock_l", "9"),
        ])
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");

    assert_eq!(variant_stock(variant_id).await, 9);
}

#[laravel::test]
async fn collecting_cod_pays_once_and_a_second_click_changes_nothing(app: Application) {
    let (order, variant_id) = pending_cod_order(&app).await;
    let admin = admin().await;

    app.post(&format!("/admin/orders/{}/collect", order.id))
        .acting_as(&admin)
        .await
        .assert_redirect_contains(&format!("/admin/orders/{}", order.id));

    let paid = Order::query().find_or_fail(order.id).await.unwrap();
    assert_eq!(paid.status, OrderStatus::Paid);
    let paid_at = paid.paid_at.clone().expect("paid_at is set");
    assert_eq!(variant_stock(variant_id).await, 4);

    app.post(&format!("/admin/orders/{}/collect", order.id))
        .acting_as(&admin)
        .await
        .assert_redirect_contains(&format!("/admin/orders/{}", order.id));

    let replayed = Order::query().find_or_fail(order.id).await.unwrap();
    assert_eq!(replayed.status, OrderStatus::Paid);
    assert_eq!(replayed.paid_at, Some(paid_at), "paid_at is not rewritten");
    assert_eq!(variant_stock(variant_id).await, 4, "stock is decremented once");
}

#[laravel::test]
async fn invalid_status_transitions_are_rejected(app: Application) {
    let (order, _) = pending_cod_order(&app).await;
    let admin = admin().await;

    app.post(&format!("/admin/orders/{}/fulfill", order.id))
        .acting_as(&admin)
        .await
        .assert_session_present("admin_error");
    assert_eq!(
        Order::query().find_or_fail(order.id).await.unwrap().status,
        OrderStatus::Pending
    );

    app.post(&format!("/admin/orders/{}/collect", order.id))
        .acting_as(&admin)
        .await;
    app.post(&format!("/admin/orders/{}/cancel", order.id))
        .acting_as(&admin)
        .await
        .assert_session_present("admin_error");
    assert_eq!(
        Order::query().find_or_fail(order.id).await.unwrap().status,
        OrderStatus::Paid
    );
}
