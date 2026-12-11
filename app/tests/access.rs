//! Stage 10 access tests: member-only areas are unreachable by guests at
//! the route, signed-in users are kept off the auth pages, the guest
//! session cart merges into the persistent account cart at login, and
//! checkout prefills for members while guest checkout stays guest-capable.

use app::models::{Cart, CartLine, Order, Product, ProductVariant, Size, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

async fn customer() -> User {
    User::query()
        .filter(User::email.eq("demo@rpmliving.com.np"))
        .first_or_fail()
        .await
        .unwrap()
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

async fn account_cart(user_id: i64) -> Cart {
    Cart::first_or_create(Cart::user_id.eq(user_id), create!(Cart { user_id }))
        .await
        .unwrap()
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

#[laravel::test]
async fn a_guest_cannot_reach_any_account_page(app: Application) {
    seeded(&app).await;

    for path in [
        "/account",
        "/account/addresses",
        "/account/orders",
        "/account/payments",
        "/account/wishlist",
        "/order/RPM-2026-000001",
    ] {
        app.get(path).await.assert_redirect_contains("/login");
    }

    // Writes are gated at the route too, not merely unlinked.
    app.post("/account/profile")
        .form([("name", "Guest")])
        .await
        .assert_redirect_contains("/login");
}

#[laravel::test]
async fn a_guest_deep_link_lands_back_after_login(app: Application) {
    seeded(&app).await;

    // The intended URL lives in the guest session, so the login POST must
    // carry the cookies the deep-link GET was given.
    let deep_link = app.get("/account/addresses").await;
    deep_link.assert_redirect_contains("/login");

    let login = app
        .post("/login")
        .with_cookies_from(&deep_link)
        .form([("email", "demo@rpmliving.com.np"), ("password", "password")])
        .await;
    login.assert_redirect_to("/account/addresses");
}

#[laravel::test]
async fn a_signed_in_customer_is_redirected_off_the_auth_pages(app: Application) {
    seeded(&app).await;
    let customer = customer().await;

    app.get("/login")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account");
    app.get("/register")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account");

    let admin = User::query()
        .filter(User::is_admin.eq(true))
        .first_or_fail()
        .await
        .unwrap();
    app.get("/login").acting_as(&admin).await.assert_redirect_to("/admin");
    app.get("/register")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
}

#[laravel::test]
async fn guest_header_props_carry_no_account_or_wishlist(app: Application) {
    seeded(&app).await;

    app.get("/")
        .await
        .assert_inertia()
        .equals("auth_user", Value::Null)
        .equals("wishlist_count", 0);
}

#[laravel::test]
async fn login_merges_the_guest_cart_summing_capping_and_dropping(app: Application) {
    seeded(&app).await;
    let customer = customer().await;
    let (helmet, large) = helmet_size(Size::L).await;
    let gloves = gloves_id().await;

    // The account already holds one large helmet.
    let cart = account_cart(customer.id).await;
    create!(CartLine {
        cart_id: cart.id,
        product_id: helmet,
        variant_id: Some(large),
        quantity: 1,
    })
    .await
    .unwrap();

    // The guest session cart: 2 more large helmets (stock is 5, so 1 + 2
    // fits) and 99 gloves (capped at stock). The inactive-line drop is
    // covered by login_merge_drops_inactive_lines_for_a_new_account.
    let session = json!({
        "cart": [
            { "product_id": helmet, "variant_id": large, "quantity": 2 },
            { "product_id": gloves, "variant_id": null, "quantity": 99 }
        ]
    });

    let login = app
        .post("/login")
        .with_session(session)
        .form([("email", "demo@rpmliving.com.np"), ("password", "password")])
        .await;
    login.assert_redirect_contains("/account");
    login.assert_session_present("cart_status");

    // Account cart now: helmet L = 1 + 2 = 3, gloves capped at seed stock.
    let lines = CartLine::query()
        .filter(CartLine::cart_id.eq(cart.id))
        .get()
        .await
        .unwrap();
    let helmet_line = lines
        .iter()
        .find(|line| line.product_id == helmet && line.variant_id == Some(large))
        .unwrap();
    assert_eq!(helmet_line.quantity, 3, "same product+variant sums at login");

    let gloves_line = lines.iter().find(|line| line.product_id == gloves).unwrap();
    let gloves_stock = Product::query().find_or_fail(gloves).await.unwrap().stock;
    assert_eq!(gloves_line.quantity, gloves_stock, "merged quantity is capped at stock");
    assert!(gloves_line.quantity < 99);

    app.get("/cart")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("cart.item_count", 3 + gloves_stock);
}

#[laravel::test]
async fn login_merge_drops_inactive_lines_for_a_new_account(app: Application) {
    seeded(&app).await;
    let gloves = gloves_id().await;
    let (helmet, large) = helmet_size(Size::L).await;

    use laravel::model::update;
    let mut gloves_row = Product::query().find_or_fail(gloves).await.unwrap();
    update!(gloves_row { is_active: false }).await.unwrap();

    let session = json!({
        "cart": [
            { "product_id": helmet, "variant_id": large, "quantity": 1 },
            { "product_id": gloves, "variant_id": null, "quantity": 1 }
        ]
    });

    let registered = app
        .post("/register")
        .with_session(session)
        .form([
            ("name", "Merge Rider"),
            ("email", "merge.rider@example.com"),
            ("password", "long-enough-password"),
            ("password_confirmation", "long-enough-password"),
        ])
        .await;
    registered.assert_redirect_to("/account");

    let user = User::query()
        .filter(User::email.eq("merge.rider@example.com"))
        .first_or_fail()
        .await
        .unwrap();
    let cart = account_cart(user.id).await;
    let lines = CartLine::query()
        .filter(CartLine::cart_id.eq(cart.id))
        .get()
        .await
        .unwrap();

    assert_eq!(
        lines.len(),
        1,
        "the inactive gloves line was dropped at registration merge"
    );
    assert_eq!(lines[0].product_id, helmet);
    assert_eq!(lines[0].quantity, 1);
}

#[laravel::test]
async fn the_member_cart_survives_logout_and_a_fresh_login(app: Application) {
    seeded(&app).await;
    let customer = customer().await;
    let gloves = gloves_id().await;

    // Add as a signed-in member; it must land in the database cart.
    let product = gloves.to_string();
    app.post("/cart/items")
        .acting_as(&customer)
        .form([("product_id", product.as_str()), ("quantity", "2")])
        .await
        .assert_redirect();

    let cart = account_cart(customer.id).await;
    assert_eq!(
        CartLine::query()
            .filter(CartLine::cart_id.eq(cart.id))
            .count()
            .await
            .unwrap(),
        1
    );

    // Log out (session gone), log back in with no cookies at all.
    let login = app
        .post("/login")
        .form([("email", "demo@rpmliving.com.np"), ("password", "password")])
        .await;
    login.assert_redirect_contains("/account");

    app.get("/cart")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .has_count("cart.lines", 1)
        .equals("cart.lines.0.product_id", gloves)
        .equals("cart.lines.0.quantity", 2)
        .equals("cart.item_count", 2);
}

#[laravel::test]
async fn checkout_prefills_the_default_address_for_a_member(app: Application) {
    seeded(&app).await;
    let customer = customer().await;
    let gloves = gloves_id().await;

    let cart = account_cart(customer.id).await;
    create!(CartLine {
        cart_id: cart.id,
        product_id: gloves,
        variant_id: None::<i64>,
        quantity: 1,
    })
    .await
    .unwrap();

    app.get("/checkout/delivery")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("CheckoutDelivery")
        .has_count("saved_addresses", 1)
        .equals("saved_addresses.0.is_default", true)
        .equals("account.email", "demo@rpmliving.com.np");
}

#[laravel::test]
async fn a_guest_checkout_places_an_order_with_no_user(app: Application) {
    seeded(&app).await;
    let gloves = gloves_id().await;

    let session = json!({
        "cart": [{ "product_id": gloves, "variant_id": null, "quantity": 1 }],
        "checkout": delivery()
    });

    app.post("/checkout/payment")
        .with_session(session)
        .form([("payment_method", "cod")])
        .await
        .assert_redirect_contains("/checkout/success");

    let order = Order::query().order_by(Order::id.desc()).first_or_fail().await.unwrap();
    assert_eq!(order.user_id, None, "guest checkout stays unlinked (D12)");
}

#[laravel::test]
async fn a_member_order_clears_the_account_cart(app: Application) {
    seeded(&app).await;
    let customer = customer().await;
    let gloves = gloves_id().await;

    let cart = account_cart(customer.id).await;
    create!(CartLine {
        cart_id: cart.id,
        product_id: gloves,
        variant_id: None::<i64>,
        quantity: 1,
    })
    .await
    .unwrap();

    let session = json!({ "checkout": delivery() });

    app.post("/checkout/payment")
        .acting_as(&customer)
        .with_session(session)
        .form([("payment_method", "cod")])
        .await
        .assert_redirect_contains("/checkout/success");

    assert_eq!(
        CartLine::query()
            .filter(CartLine::cart_id.eq(cart.id))
            .count()
            .await
            .unwrap(),
        0,
        "a placed member order clears the account cart"
    );
}

#[laravel::test]
async fn a_guest_wishlist_heart_post_redirects_to_login(app: Application) {
    seeded(&app).await;
    let gloves = gloves_id().await;

    app.post(&format!("/wishlist/{gloves}"))
        .await
        .assert_redirect_to("/login");

    // The member route stays member-only as well.
    app.post(&format!("/account/wishlist/{gloves}"))
        .await
        .assert_redirect_contains("/login");
}
