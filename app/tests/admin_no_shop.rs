//! Stage 14 tests (D15): admins are staff, not shoppers. A signed-in
//! admin may browse home/shop/product read-only, but every customer
//! buying surface is refused server-side: account pages redirect to
//! `/admin`, cart/checkout page visits redirect to `/admin`, and cart/
//! checkout/wishlist writes bounce back with a message and write
//! nothing. Admin login also clears pre-existing admin shopping data
//! (cart, wishlist, addresses, payment labels, vehicles) while leaving
//! orders untouched.

use app::models::{
    Address, Cart, CartLine, DeliveryMethod, NavAudience, NavItem, Order, PaymentKind, PaymentMethod,
    PaymentMethodKind, Product, SavedVehicle, User, Wishlist,
};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn admin() -> User {
    User::query()
        .filter(User::is_admin.eq(true))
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

async fn gloves() -> Product {
    Product::query()
        .filter(Product::slug.eq("kevlar-moto-riding-gloves"))
        .first_or_fail()
        .await
        .unwrap()
}

fn prop(response: &TestResponse, path: &str) -> serde_json::Value {
    response
        .assert_inertia()
        .prop(path)
        .cloned()
        .unwrap_or(serde_json::Value::Null)
}

#[laravel::test]
async fn an_admin_is_redirected_from_every_account_page(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    for path in [
        "/account",
        "/account/addresses",
        "/account/payments",
        "/account/wishlist",
        "/account/orders",
        "/order/RPM-2026-800001",
    ] {
        app.get(path).acting_as(&admin).await.assert_redirect_to("/admin");
    }

    // Writes inside the account group are refused the same way.
    app.post("/account/profile")
        .acting_as(&admin)
        .form([("name", "Staff Name"), ("phone", "+977 1 4410000")])
        .await
        .assert_redirect_to("/admin");
}

#[laravel::test]
async fn an_admin_is_redirected_from_cart_and_checkout_pages(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    for path in [
        "/cart",
        "/checkout/delivery",
        "/checkout/delivery-method",
        "/checkout/payment",
    ] {
        app.get(path).acting_as(&admin).await.assert_redirect_to("/admin");
    }
}

#[laravel::test]
async fn an_admin_cannot_write_to_the_cart_or_wishlist(app: Application) {
    seeded(&app).await;
    let admin = admin().await;
    let gloves = gloves().await;

    // Add to cart bounces back with the staff message; nothing is written.
    let added = app
        .post("/cart/items")
        .from("/product/kevlar-moto-riding-gloves")
        .acting_as(&admin)
        .form([("product_id", gloves.id.to_string()), ("quantity", "1".to_string())])
        .await;
    added.assert_redirect_to("/product/kevlar-moto-riding-gloves");
    added.assert_session_where::<String>("cart_error", |error| error.contains("Admin accounts cannot shop"));

    assert_eq!(
        Cart::query().filter(Cart::user_id.eq(admin.id)).count().await.unwrap(),
        0,
        "a refused add must not create the admin a cart"
    );

    // Quantity/remove writes bounce too.
    app.patch("/cart/items/0")
        .from("/cart")
        .acting_as(&admin)
        .form([("quantity", "2")])
        .await
        .assert_redirect_to("/cart");
    app.delete("/cart/items/0")
        .from("/cart")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/cart");

    // The product-page heart is refused for admins.
    let heart = app
        .post(&format!("/wishlist/{}", gloves.id))
        .from("/product/kevlar-moto-riding-gloves")
        .acting_as(&admin)
        .await;
    heart.assert_redirect_to("/product/kevlar-moto-riding-gloves");
    heart.assert_session_where::<String>("account_error", |error| error.contains("cannot use the wishlist"));
    assert_eq!(
        Wishlist::query()
            .filter(Wishlist::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0
    );

    // And the member-route wishlist writes redirect to the dashboard.
    app.post(&format!("/account/wishlist/{}", gloves.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
}

#[laravel::test]
async fn an_admin_cannot_check_out(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    let delivery = app
        .post("/checkout/delivery")
        .from("/checkout/delivery")
        .acting_as(&admin)
        .form([
            ("label", "Office"),
            ("recipient", "Staff"),
            ("email", "staff@example.com"),
            ("phone", "+9779800000000"),
            ("address_line", "1 Durbar Marg"),
            ("city", "Kathmandu"),
            ("zone", "Kathmandu Metro"),
        ])
        .await;
    delivery.assert_redirect_to("/checkout/delivery");
    delivery.assert_session_where::<String>("checkout_error", |error| error.contains("Admin accounts cannot shop"));

    let confirm = app
        .post("/checkout/payment")
        .from("/checkout/payment")
        .acting_as(&admin)
        .form([("payment_method", "cod")])
        .await;
    confirm.assert_redirect_to("/checkout/payment");
    confirm.assert_session_where::<String>("checkout_error", |error| error.contains("Admin accounts cannot shop"));

    assert_eq!(
        Order::query()
            .filter(Order::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0,
        "a refused checkout must never create an admin order"
    );
}

#[laravel::test]
async fn an_admin_keeps_read_only_browsing(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    app.get("/").acting_as(&admin).await.assert_inertia().component("Home");
    app.get("/shop")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Shop");
    app.get("/product/kevlar-moto-riding-gloves")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("ProductDetail");

    // Even with a stale cart/wishlist row present (pre-cleanup), the
    // shared counts are zero for an admin.
    let product = gloves().await;
    create!(Wishlist {
        user_id: admin.id,
        product_id: product.id,
    })
    .await
    .unwrap();

    let page = app.get("/").acting_as(&admin).await;
    assert_eq!(prop(&page, "cart_count"), serde_json::json!(0));
    assert_eq!(prop(&page, "wishlist_count"), serde_json::json!(0));
    assert_eq!(prop(&page, "auth_user.is_admin"), serde_json::json!(true));
}

#[laravel::test]
async fn cms_nav_never_offers_an_admin_a_customer_surface(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    create!(NavItem {
        label: "My Account",
        url: "/account",
        audience: NavAudience::Members,
        position: 9,
        is_active: true,
    })
    .await
    .unwrap();
    create!(NavItem {
        label: "Cart Link",
        url: "/cart",
        audience: NavAudience::All,
        position: 10,
        is_active: true,
    })
    .await
    .unwrap();

    let labels = |response: &TestResponse| -> Vec<String> {
        prop(response, "nav_items")
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|item| item.get("label").and_then(|label| label.as_str()).map(str::to_string))
            .collect()
    };

    let admin_page = app.get("/").acting_as(&admin).await;
    let admin_labels = labels(&admin_page);
    assert!(
        !admin_labels.contains(&"My Account".to_string()),
        "admin nav: {admin_labels:?}"
    );
    assert!(
        !admin_labels.contains(&"Cart Link".to_string()),
        "admin nav: {admin_labels:?}"
    );

    // Customers still see both items, as before.
    let customer_page = app.get("/").acting_as(&customer().await).await;
    let customer_labels = labels(&customer_page);
    assert!(
        customer_labels.contains(&"My Account".to_string()),
        "customer nav: {customer_labels:?}"
    );
    assert!(
        customer_labels.contains(&"Cart Link".to_string()),
        "customer nav: {customer_labels:?}"
    );
}

#[laravel::test]
async fn admin_login_clears_stale_shopping_data(app: Application) {
    seeded(&app).await;
    let admin = admin().await;
    let product = gloves().await;

    // Pre-stage-14 shopping data under the admin identity.
    let cart = create!(Cart { user_id: admin.id }).await.unwrap();
    create!(CartLine {
        cart_id: cart.id,
        product_id: product.id,
        variant_id: None::<i64>,
        quantity: 2,
    })
    .await
    .unwrap();
    create!(Wishlist {
        user_id: admin.id,
        product_id: product.id,
    })
    .await
    .unwrap();
    create!(Address {
        user_id: admin.id,
        label: "Office",
        recipient: "Staff",
        phone: "+9779800000000",
        address_line: "1 Durbar Marg",
        city: "Kathmandu",
        zone: "Kathmandu Metro",
        postal_code: Some("44600".to_string()),
        is_default: true,
    })
    .await
    .unwrap();
    create!(PaymentMethod {
        user_id: admin.id,
        kind: PaymentMethodKind::Esewa,
        label: "Staff wallet",
        masked_ref: Some("+9779800000000".to_string()),
        is_default: true,
    })
    .await
    .unwrap();
    create!(SavedVehicle {
        user_id: admin.id,
        make_model: "RE Continental GT 650",
        year: Some(2024),
        notes: None,
    })
    .await
    .unwrap();
    // An order under the admin identity is staff business, not shopping.
    create!(Order {
        number: "RPM-2026-809999",
        email: "staff@example.com",
        name: "Staff",
        phone: "+9779800000000",
        address_line: "1 Durbar Marg",
        city: "Kathmandu",
        zone: "Kathmandu Metro",
        postal_code: Some("44600".to_string()),
        delivery_method: DeliveryMethod::Standard,
        subtotal_paisa: 1_000_000,
        shipping_paisa: 0,
        total_paisa: 1_000_000,
        payment_method: PaymentKind::Cod,
        user_id: admin.id,
    })
    .await
    .unwrap();

    app.post("/admin/login")
        .form([("email", "admin@rpmliving.com.np"), ("password", "admin-test-password")])
        .await
        .assert_redirect_to("/admin");

    assert_eq!(
        Cart::query().filter(Cart::user_id.eq(admin.id)).count().await.unwrap(),
        0
    );
    assert_eq!(CartLine::query().count().await.unwrap(), 0);
    assert_eq!(
        Wishlist::query()
            .filter(Wishlist::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        Address::query()
            .filter(Address::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        PaymentMethod::query()
            .filter(PaymentMethod::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        SavedVehicle::query()
            .filter(SavedVehicle::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        Order::query()
            .filter(Order::user_id.eq(admin.id))
            .count()
            .await
            .unwrap(),
        1,
        "orders are staff business and survive the cleanup"
    );

    // Idempotent: a second admin login is a no-op, not an error.
    app.post("/admin/login")
        .form([("email", "admin@rpmliving.com.np"), ("password", "admin-test-password")])
        .await
        .assert_redirect_to("/admin");
}

#[laravel::test]
async fn customers_keep_the_full_buying_flow(app: Application) {
    seeded(&app).await;
    let customer = customer().await;
    let product = gloves().await;

    app.post("/cart/items")
        .acting_as(&customer)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await
        .assert_redirect_to("/");

    app.get("/account")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("AccountOverview");
    app.get("/cart")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Cart");

    app.post(&format!("/wishlist/{}", product.id))
        .from("/product/kevlar-moto-riding-gloves")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/product/kevlar-moto-riding-gloves");
    assert_eq!(
        Wishlist::query()
            .filter(Wishlist::user_id.eq(customer.id))
            .count()
            .await
            .unwrap(),
        1
    );
}
