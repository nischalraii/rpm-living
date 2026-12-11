//! Stage 09 hardening tests: throttles on the abuse-prone routes, styled
//! error pages, and the contract walk (signed-in COD order -> admin collects
//! -> the order shows in the customer's history).

use app::models::{Cart, CartLine, Order, OrderStatus, PaymentKind, Product, ProductVariant, Size, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn user_by_email(email: &str) -> User {
    User::query()
        .filter(User::email.eq(email))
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

fn delivery() -> Value {
    json!({
        "label": "Home",
        "recipient": "Siddhartha Thapa",
        "email": "siddhartha@example.com",
        "phone": "+977 9800000000",
        "address_line": "House 42, Lazimpat Road",
        "city": "Kathmandu",
        "zone": "Kathmandu Metro",
        "postal_code": "44600",
        "delivery_method": "standard"
    })
}

async fn latest_order() -> Order {
    Order::query().order_by(Order::id.desc()).first_or_fail().await.unwrap()
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) {
    seeded(&app).await;

    // Ten attempts a minute are allowed through to the handler.
    for _ in 0..10 {
        app.post("/login")
            .form([("email", "demo@rpmliving.com.np"), ("password", "wrong-password")])
            .await;
    }

    app.post("/login")
        .form([("email", "demo@rpmliving.com.np"), ("password", "wrong-password")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn registrations_are_throttled(app: Application) {
    seeded(&app).await;

    for index in 0..5 {
        let email = format!("stage9-{index}@example.com");
        app.post("/register")
            .form([
                ("name", "Stage Nine"),
                ("email", email.as_str()),
                ("password", "stage-nine-password"),
                ("password_confirmation", "stage-nine-password"),
            ])
            .await;
    }

    app.post("/register")
        .form([
            ("name", "Stage Nine"),
            ("email", "stage9-sixth@example.com"),
            ("password", "stage-nine-password"),
            ("password_confirmation", "stage-nine-password"),
        ])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn cart_writes_are_throttled(app: Application) {
    seeded(&app).await;
    let gloves = Product::query()
        .filter(Product::slug.eq("kevlar-moto-riding-gloves"))
        .first_or_fail()
        .await
        .unwrap();
    let product = gloves.id.to_string();

    for _ in 0..30 {
        app.post("/cart/items")
            .form([("product_id", product.as_str()), ("quantity", "1")])
            .await;
    }

    app.post("/cart/items")
        .form([("product_id", product.as_str()), ("quantity", "1")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn checkout_submits_are_throttled(app: Application) {
    seeded(&app).await;

    // Five submits a minute pass the throttle (these bounce to the delivery
    // step for lack of a session address, which still counts as an attempt).
    for _ in 0..5 {
        app.post("/checkout/payment").form([("payment_method", "cod")]).await;
    }

    app.post("/checkout/payment")
        .form([("payment_method", "cod")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn gateway_returns_are_throttled(app: Application) {
    // A reloaded or replayed return URL is a no-op in the handler; the
    // throttle just stops loops. Thirty a minute are allowed through.
    for _ in 0..30 {
        app.get("/checkout/success?order=RPM-2026-999999").await;
    }

    app.get("/checkout/success?order=RPM-2026-999999")
        .await
        .assert_status(429);
}

#[laravel::test]
async fn unknown_pages_get_the_styled_404(app: Application) {
    app.get("/definitely-not-a-page")
        .await
        .assert_status(404)
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn the_500_view_is_styled_and_shows_no_detail(app: Application) {
    let page = laravel::view::view(
        "errors.500",
        laravel::view::data! { status => 500, message => "Server Error" },
    )
    .render()
    .unwrap();

    let html = page.as_str();
    assert!(html.contains("Something went wrong"), "500 page heading: {html}");
    assert!(html.contains("RPM LIVING"), "500 page brand: {html}");
    assert!(!html.contains("panicked"), "no panic text on the 500 page");
    assert!(!html.contains("backtrace"), "no stack trace on the 500 page");
}

#[laravel::test]
async fn cod_walk_customer_order_admin_collect_then_history(app: Application) {
    seeded(&app).await;
    let customer = user_by_email("demo@rpmliving.com.np").await;
    let admin = User::query()
        .filter(User::is_admin.eq(true))
        .first_or_fail()
        .await
        .unwrap();
    let (helmet, variant) = helmet_large().await;

    // Stage 10 changes what a browse-side cart is for a signed-in user: a
    // persistent database cart, not a session value. Seed one helmet,
    // size L, into the customer's account cart, then the delivery step.
    let account_cart = Cart::first_or_create(Cart::user_id.eq(customer.id), create!(Cart { user_id: customer.id }))
        .await
        .unwrap();
    create!(CartLine {
        cart_id: account_cart.id,
        product_id: helmet,
        variant_id: Some(variant),
        quantity: 1,
    })
    .await
    .unwrap();

    let session = json!({ "checkout": delivery() });

    let placed = app
        .post("/checkout/payment")
        .acting_as(&customer)
        .with_session(session)
        .form([("payment_method", "cod")])
        .await;
    placed.assert_redirect_contains("/checkout/success?order=");

    let order = latest_order().await;
    assert_eq!(order.payment_method, PaymentKind::Cod);
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!(
        order.user_id,
        Some(customer.id),
        "a signed-in customer's COD order is linked to their account"
    );

    // Admin marks the cash collected; stock moves exactly once.
    app.post(&format!("/admin/orders/{}/collect", order.id))
        .acting_as(&admin)
        .await
        .assert_redirect_contains(&format!("/admin/orders/{}", order.id));

    let collected = Order::query().find_or_fail(order.id).await.unwrap();
    assert_eq!(collected.status, OrderStatus::Paid);
    assert!(collected.paid_at.is_some(), "collection stamps paid_at");

    // The customer's history and order page now show it.
    let history = app.get("/account/orders").acting_as(&customer).await;
    history.assert_see(&order.number);
    history.assert_inertia().component("AccountOrders");

    app.get(&format!("/order/{}", order.number))
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("AccountOrderDetail");
}
