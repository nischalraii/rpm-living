use app::models::{Product, ProductVariant, Size};
use laravel::model::update;
use laravel::testing::prelude::*;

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

#[laravel::test]
async fn adding_a_size_puts_one_line_in_the_cart(app: Application) {
    seeded(&app).await;
    let (product_id, variant_id) = helmet_size(Size::L).await;
    let product = product_id.to_string();
    let variant = variant_id.to_string();

    let added = app
        .post("/cart/items")
        .form([
            ("product_id", product.as_str()),
            ("variant_id", variant.as_str()),
            ("quantity", "2"),
        ])
        .await;
    added.assert_redirect();

    app.get("/cart")
        .with_cookies_from(&added)
        .await
        .assert_inertia()
        .component("Cart")
        .has_count("cart.lines", 1)
        .equals("cart.lines.0.size", "L")
        .equals("cart.lines.0.quantity", 2)
        .equals("cart.item_count", 2);
}

#[laravel::test]
async fn two_sizes_of_one_product_are_two_lines(app: Application) {
    seeded(&app).await;
    let (product_id, medium) = helmet_size(Size::M).await;
    let (_, large) = helmet_size(Size::L).await;
    let product = product_id.to_string();
    let medium = medium.to_string();
    let large = large.to_string();

    let first = app
        .post("/cart/items")
        .form([("product_id", product.as_str()), ("variant_id", medium.as_str())])
        .await;
    let second = app
        .post("/cart/items")
        .with_cookies_from(&first)
        .form([("product_id", product.as_str()), ("variant_id", large.as_str())])
        .await;

    app.get("/cart")
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .has_count("cart.lines", 2)
        .equals("cart.item_count", 2);
}

#[laravel::test]
async fn the_cart_shows_the_current_database_price(app: Application) {
    seeded(&app).await;
    let (product_id, variant_id) = helmet_size(Size::L).await;

    let mut product = Product::query().find_or_fail(product_id).await.unwrap();
    update!(product { price_paisa: 5_000_000 }).await.unwrap();

    app.get("/cart")
        .with_session(json!({
            "cart": [{ "product_id": product_id, "variant_id": variant_id, "quantity": 1 }]
        }))
        .await
        .assert_inertia()
        .equals("cart.lines.0.unit_price_paisa", 5_000_000)
        .equals("cart.lines.0.line_total_paisa", 5_000_000);
}

#[laravel::test]
async fn an_inactive_product_is_dropped_with_a_notice(app: Application) {
    seeded(&app).await;
    let (product_id, variant_id) = helmet_size(Size::L).await;

    let mut product = Product::query().find_or_fail(product_id).await.unwrap();
    update!(product { is_active: false }).await.unwrap();

    app.get("/cart")
        .with_session(json!({
            "cart": [{ "product_id": product_id, "variant_id": variant_id, "quantity": 1 }]
        }))
        .await
        .assert_inertia()
        .has_count("cart.lines", 0)
        .has_count("cart.notices", 1)
        .equals("cart.item_count", 0);
}

#[laravel::test]
async fn a_quantity_beyond_stock_is_rejected(app: Application) {
    seeded(&app).await;
    let (product_id, variant_id) = helmet_size(Size::L).await;
    let product = product_id.to_string();
    let variant = variant_id.to_string();

    // The large helmet seeds with five in stock.
    let added = app
        .post("/cart/items")
        .form([
            ("product_id", product.as_str()),
            ("variant_id", variant.as_str()),
            ("quantity", "5"),
        ])
        .await;

    let rejected = app
        .post("/cart/items")
        .with_cookies_from(&added)
        .form([
            ("product_id", product.as_str()),
            ("variant_id", variant.as_str()),
            ("quantity", "1"),
        ])
        .await;
    rejected.assert_session_present("cart_error");

    app.get("/cart")
        .with_cookies_from(&rejected)
        .await
        .assert_inertia()
        .equals("cart.lines.0.quantity", 5);
}

#[laravel::test]
async fn an_empty_cart_renders_its_own_screen(app: Application) {
    seeded(&app).await;

    app.get("/cart")
        .await
        .assert_inertia()
        .component("Cart")
        .equals("cart.item_count", 0)
        .has_count("cart.lines", 0);
}

#[laravel::test]
async fn totals_match_the_server_function_and_threshold(app: Application) {
    seeded(&app).await;
    let (helmet_id, variant_id) = helmet_size(Size::L).await;
    let gloves_id = gloves_id().await;

    // 4,850,000 + 1,250,000 clears the NPR 50,000 free-shipping threshold.
    app.get("/cart")
        .with_session(json!({
            "cart": [
                { "product_id": helmet_id, "variant_id": variant_id, "quantity": 1 },
                { "product_id": gloves_id, "variant_id": null, "quantity": 1 }
            ]
        }))
        .await
        .assert_inertia()
        .equals("cart.subtotal_paisa", 6_100_000)
        .equals("cart.shipping_paisa", 0)
        .equals("cart.total_paisa", 6_100_000);

    // Gloves alone stay under it, so standard delivery is charged.
    app.get("/cart")
        .with_session(json!({
            "cart": [{ "product_id": gloves_id, "variant_id": null, "quantity": 1 }]
        }))
        .await
        .assert_inertia()
        .equals("cart.subtotal_paisa", 1_250_000)
        .equals("cart.shipping_paisa", 25_000)
        .equals("cart.total_paisa", 1_275_000);
}

#[laravel::test]
async fn a_line_can_be_updated_and_removed(app: Application) {
    seeded(&app).await;
    let gloves_id = gloves_id().await;
    let cart = json!({
        "cart": [{ "product_id": gloves_id, "variant_id": null, "quantity": 1 }]
    });

    let updated = app
        .patch("/cart/items/0")
        .with_session(cart.clone())
        .form([("quantity", "3")])
        .await;
    updated.assert_redirect();

    app.get("/cart")
        .with_cookies_from(&updated)
        .await
        .assert_inertia()
        .equals("cart.lines.0.quantity", 3)
        .equals("cart.item_count", 3);

    let removed = app.delete("/cart/items/0").with_session(cart).await;
    removed.assert_redirect();

    app.get("/cart")
        .with_cookies_from(&removed)
        .await
        .assert_inertia()
        .has_count("cart.lines", 0);
}
