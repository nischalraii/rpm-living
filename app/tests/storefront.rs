use laravel::testing::prelude::*;

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

// Stage 11: the homepage is CMS-driven. The seeded sections reproduce
// the old hardcoded layout — a Categories row of six tiles, then Featured
// Pieces with the four newest products — so the assertions move to the
// section props (deep equivalence lives in tests/cms.rs).
#[laravel::test]
async fn the_home_page_features_four_active_products(app: Application) {
    seeded(&app).await;

    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .has_count("slides", 1)
        .has_count("sections", 2)
        .has_count("sections.0.category_tiles", 6)
        .has_count("sections.1.products", 4)
        .each("sections.1.products", |product| {
            product.has("slug").has("price_paisa").has("image_url").etc()
        });
}

#[laravel::test]
async fn the_shop_lists_active_products_only(app: Application) {
    seeded(&app).await;

    app.get("/shop")
        .await
        .assert_inertia()
        .component("Shop")
        .has_count("products", 8)
        .each("products", |product| product.has("slug").has("price_paisa").etc());
}

#[laravel::test]
async fn the_category_filter_narrows_the_grid(app: Application) {
    seeded(&app).await;

    app.get("/shop?category=parts")
        .await
        .assert_inertia()
        .component("Shop")
        .has_count("products", 3)
        .equals("filters.category", "parts")
        .each("products", |product| product.equals("category", "parts").etc());
}

#[laravel::test]
async fn the_price_filter_narrows_the_grid(app: Application) {
    seeded(&app).await;

    app.get("/shop?price=under-15k")
        .await
        .assert_inertia()
        .component("Shop")
        .has_count("products", 3)
        .equals("filters.price", "under-15k")
        .each("products", |product| {
            product.satisfies("price_paisa", |price: i64| price < 1_500_000).etc()
        });
}

#[laravel::test]
async fn the_sort_orders_by_price(app: Application) {
    seeded(&app).await;

    app.get("/shop?sort=price-asc")
        .await
        .assert_inertia()
        .first("products", |product| product.equals("price_paisa", 980_000).etc());

    app.get("/shop?sort=price-desc")
        .await
        .assert_inertia()
        .first("products", |product| product.equals("price_paisa", 11_500_000).etc());
}

#[laravel::test]
async fn unknown_and_inactive_products_are_not_found(app: Application) {
    seeded(&app).await;

    app.get("/product/does-not-exist").await.assert_not_found();
    app.get("/product/carbon-lever-guard").await.assert_not_found();
}

#[laravel::test]
async fn the_helmet_shows_its_sizes_and_the_gloves_show_none(app: Application) {
    seeded(&app).await;

    app.get("/product/apex-carbon")
        .await
        .assert_inertia()
        .component("ProductDetail")
        .equals("product.name", "Apex Carbon Helmet")
        .equals("product.price_paisa", 4_850_000)
        .has_count("variants", 4)
        .equals("variants.0.size", "S")
        .equals("variants.3.size", "XL")
        .each("variants", |variant| {
            variant.has("size").satisfies("stock", |stock: i64| stock > 0).etc()
        });

    app.get("/product/kevlar-moto-riding-gloves")
        .await
        .assert_inertia()
        .component("ProductDetail")
        .has_count("variants", 0)
        .satisfies("stock", |stock: i64| stock > 0);
}
