use app::models::{
    Address, Cart, CartLine, DeliveryMethod, Order, PaymentKind, PaymentMethod, PaymentMethodKind, Product,
    SavedVehicle, User, Wishlist,
};
use laravel::model::create;
use laravel::testing::prelude::*;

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

async fn gloves() -> Product {
    Product::query()
        .filter(Product::slug.eq("kevlar-moto-riding-gloves"))
        .first_or_fail()
        .await
        .unwrap()
}

async fn order_for(user_id: Option<i64>, number: &str) -> Order {
    create!(Order {
        number,
        email: "rider@example.com",
        name: "Rider One",
        phone: "+977 9800000000",
        address_line: "House 42, Lazimpat Road",
        city: "Kathmandu",
        zone: "Kathmandu Metro",
        postal_code: Some("44600".to_string()),
        delivery_method: DeliveryMethod::Standard,
        subtotal_paisa: 1_000_000,
        shipping_paisa: 0,
        total_paisa: 1_000_000,
        payment_method: PaymentKind::Cod,
        user_id,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn a_guest_is_redirected_to_login_from_account_pages(app: Application) {
    seeded(&app).await;

    app.get("/account").await.assert_redirect_contains("/login");
    app.get("/account/orders").await.assert_redirect_contains("/login");
    app.get("/account/addresses").await.assert_redirect_contains("/login");
    app.get("/account/wishlist").await.assert_redirect_contains("/login");
}

#[laravel::test]
async fn registration_creates_an_account_and_signs_the_customer_in(app: Application) {
    seeded(&app).await;

    let registered = app
        .post("/register")
        .form([
            ("name", "New Rider"),
            ("email", "new.rider@example.com"),
            ("password", "long-enough-password"),
            ("password_confirmation", "long-enough-password"),
        ])
        .await;
    registered.assert_redirect_to("/account");

    let user = User::query()
        .filter(User::email.eq("new.rider@example.com"))
        .first_or_fail()
        .await
        .unwrap();
    assert_eq!(user.name, "New Rider");

    app.get("/account")
        .with_cookies_from(&registered)
        .await
        .assert_inertia()
        .component("AccountOverview")
        .equals("profile.name", "New Rider");
}

#[laravel::test]
async fn registering_an_existing_email_is_rejected(app: Application) {
    seeded(&app).await;

    let duplicate = app
        .post("/register")
        .form([
            ("name", "Copy Cat"),
            ("email", "demo@rpmliving.com.np"),
            ("password", "long-enough-password"),
            ("password_confirmation", "long-enough-password"),
        ])
        .await;

    duplicate.assert_session_present("auth_error");
    assert_eq!(
        User::query()
            .filter(User::email.eq("demo@rpmliving.com.np"))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test]
async fn login_logout_and_a_customer_lands_on_the_account_page(app: Application) {
    seeded(&app).await;

    let login = app
        .post("/login")
        .form([("email", "demo@rpmliving.com.np"), ("password", "password")])
        .await;
    login.assert_redirect_contains("/account");

    app.get("/account").with_cookies_from(&login).await.assert_successful();

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn addresses_crud_keeps_exactly_one_default(app: Application) {
    seeded(&app).await;
    let user = customer().await;

    // The seeded demo customer already has one default address ("Home").
    // Capture it so assertions below are relative and the single-default
    // invariant is checked across all rows, seeded included.
    let seeded_addresses = Address::query()
        .filter(Address::user_id.eq(user.id))
        .order_by(Address::id)
        .get()
        .await
        .unwrap();
    assert_eq!(seeded_addresses.len(), 1);
    assert!(seeded_addresses[0].is_default);
    let baseline = seeded_addresses.len();

    // Adding a non-default address leaves the seeded default in place.
    app.post("/account/addresses")
        .form([
            ("label", "Garage"),
            ("recipient", "Siddhartha Thapa"),
            ("phone", "+977 9800000000"),
            ("address_line", "House 42, Lazimpat Road"),
            ("city", "Kathmandu"),
            ("zone", "Bagmati"),
            ("postal_code", "44600"),
            ("is_default", "0"),
        ])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account/addresses");

    // The next one is requested as default and displaces all others.
    app.post("/account/addresses")
        .form([
            ("label", "Workshop"),
            ("recipient", "Siddhartha Thapa"),
            ("phone", "+977 9811111111"),
            ("address_line", "Moto Hub, Industrial Estate"),
            ("city", "Lalitpur"),
            ("zone", "Bagmati"),
            ("is_default", "1"),
        ])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account/addresses");

    let addresses = Address::query()
        .filter(Address::user_id.eq(user.id))
        .order_by(Address::id)
        .get()
        .await
        .unwrap();
    assert_eq!(addresses.len(), baseline + 2);
    let garage = addresses.iter().find(|address| address.label == "Garage").unwrap();
    let workshop = addresses.iter().find(|address| address.label == "Workshop").unwrap();
    assert!(!garage.is_default);
    assert!(workshop.is_default);
    assert_eq!(
        addresses.iter().filter(|address| address.is_default).count(),
        1,
        "exactly one default across seeded + added rows"
    );

    // Editing the garage address makes it the default again.
    app.post(&format!("/account/addresses/{}", garage.id))
        .form([
            ("label", "Home Base"),
            ("recipient", "Siddhartha Thapa"),
            ("phone", "+977 9800000000"),
            ("address_line", "House 43, Lazimpat Road"),
            ("city", "Kathmandu"),
            ("zone", "Bagmati"),
            ("is_default", "1"),
        ])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account/addresses");

    let edited = Address::query().find_or_fail(garage.id).await.unwrap();
    assert_eq!(edited.label, "Home Base");
    assert!(edited.is_default);

    // Removing the default promotes another remaining address.
    app.post(&format!("/account/addresses/{}/delete", edited.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/account/addresses");

    let remaining = Address::query()
        .filter(Address::user_id.eq(user.id))
        .get()
        .await
        .unwrap();
    assert_eq!(remaining.len(), baseline + 1);
    assert_eq!(
        remaining.iter().filter(|address| address.is_default).count(),
        1,
        "a remaining address is promoted to sole default"
    );
}

#[laravel::test]
async fn a_wishlist_item_moves_to_the_cart_and_leaves_the_wishlist(app: Application) {
    seeded(&app).await;
    let user = customer().await;
    let gloves = gloves().await;

    app.post(&format!("/account/wishlist/{}", gloves.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(
        Wishlist::query()
            .filter(Wishlist::user_id.eq(user.id))
            .count()
            .await
            .unwrap(),
        1
    );

    // The wishlist page itself renders (regression: it once read an
    // unloaded Product::variants relation and panicked with a 500).
    app.get("/account/wishlist")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("AccountWishlist")
        .has_count("items", 1)
        .equals("items.0.product_id", gloves.id)
        .equals("items.0.available", true);

    let moved = app
        .post(&format!("/account/wishlist/{}/move", gloves.id))
        .acting_as(&user)
        .await;
    moved.assert_redirect_to("/cart");

    assert_eq!(
        Wishlist::query()
            .filter(Wishlist::user_id.eq(user.id))
            .count()
            .await
            .unwrap(),
        0
    );

    // Stage 10: a signed-in user's cart lives in the database, not the
    // session, so the confirming GET must run as the member.
    let account_cart = Cart::first_or_create(Cart::user_id.eq(user.id), create!(Cart { user_id: user.id }))
        .await
        .unwrap();
    assert_eq!(
        CartLine::query()
            .filter(CartLine::cart_id.eq(account_cart.id))
            .count()
            .await
            .unwrap(),
        1,
        "the moved item lands in the persistent account cart"
    );

    app.get("/cart")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("cart.lines", 1)
        .equals("cart.lines.0.product_id", gloves.id)
        .equals("cart.lines.0.quantity", 1);
}

#[laravel::test]
async fn a_customer_sees_only_their_own_order_history(app: Application) {
    seeded(&app).await;
    let user = customer().await;

    order_for(Some(user.id), "RPM-2026-800001").await;
    order_for(Some(user.id), "RPM-2026-800002").await;
    order_for(None, "RPM-2026-800003").await;

    app.get("/account/orders")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("AccountOrders")
        .has_count("orders", 2)
        .each("orders", |order| {
            order
                .satisfies("number", |number: String| number.starts_with("RPM-2026-80000"))
                .etc()
        });

    // A second customer, not the admin: since stage 14 (D15) an admin
    // is redirected to `/admin` before ever reaching ownership checks.
    let other = User::factory().create().await.unwrap();
    app.get("/account/orders")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("orders", 0);
}

#[laravel::test]
async fn another_customers_order_number_returns_404(app: Application) {
    seeded(&app).await;
    let user = customer().await;
    // A second customer, not the admin: since stage 14 (D15) an admin
    // is redirected to `/admin` before ever reaching ownership checks.
    let other = User::factory().create().await.unwrap();

    let order = order_for(Some(user.id), "RPM-2026-800004").await;

    app.get(&format!("/order/{}", order.number))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("AccountOrderDetail")
        .equals("order.number", "RPM-2026-800004");

    app.get(&format!("/order/{}", order.number))
        .acting_as(&other)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn card_payment_labels_store_only_masked_digits(app: Application) {
    seeded(&app).await;
    let user = customer().await;

    app.post("/account/payments")
        .form([
            ("kind", "card"),
            ("label", "Travel Card"),
            ("masked_ref", "4242"),
            ("is_default", "1"),
        ])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account/payments");

    let saved = PaymentMethod::query()
        .filter(PaymentMethod::user_id.eq(user.id))
        .first_or_fail()
        .await
        .unwrap();
    assert_eq!(saved.kind, PaymentMethodKind::Card);
    assert_eq!(saved.masked_ref.as_deref(), Some("•••• 4242"));

    app.post("/account/payments")
        .form([("kind", "card"), ("label", "No Digits"), ("masked_ref", "not-a-card")])
        .acting_as(&user)
        .await
        .assert_session_present("account_error");

    assert_eq!(
        PaymentMethod::query()
            .filter(PaymentMethod::user_id.eq(user.id))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test]
async fn saved_motorcycles_are_scoped_to_their_owner(app: Application) {
    seeded(&app).await;
    let user = customer().await;
    // A second customer, not the admin: since stage 14 (D15) an admin
    // is redirected to `/admin` before ever reaching ownership checks.
    let other = User::factory().create().await.unwrap();

    app.post("/account/vehicles")
        .form([("make_model", "RE Continental GT 650"), ("year", "2022")])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    let vehicle = SavedVehicle::query()
        .filter(SavedVehicle::user_id.eq(user.id))
        .first_or_fail()
        .await
        .unwrap();
    assert_eq!(vehicle.year, Some(2022));

    app.post(&format!("/account/vehicles/{}", vehicle.id))
        .form([("make_model", "RE Himalayan 450"), ("year", "2024")])
        .acting_as(&other)
        .await
        .assert_status(404);

    app.post(&format!("/account/vehicles/{}/delete", vehicle.id))
        .acting_as(&other)
        .await
        .assert_status(404);

    app.post(&format!("/account/vehicles/{}", vehicle.id))
        .form([("make_model", "RE Himalayan 450"), ("year", "2024")])
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    let edited = SavedVehicle::query().find_or_fail(vehicle.id).await.unwrap();
    assert_eq!(edited.make_model, "RE Himalayan 450");
    assert_eq!(edited.year, Some(2024));
}
