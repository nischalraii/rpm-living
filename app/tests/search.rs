//! Stage 12 search tests: `q` on `/shop` matches name, description,
//! colourway and category label (case-insensitive substring), composes
//! with the existing filters, and never returns inactive products.

use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

fn prop(response: &TestResponse, path: &str) -> Value {
    response.assert_inertia().prop(path).cloned().unwrap_or(Value::Null)
}

fn slugs(response: &TestResponse) -> Vec<String> {
    prop(response, "products")
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|product| product.get("slug").and_then(Value::as_str).map(str::to_string))
        .collect()
}

#[laravel::test]
async fn q_matches_by_name_case_insensitively(app: Application) {
    seeded(&app).await;

    let response = app.get("/shop?q=CAR").await;
    response.assert_inertia().component("Shop").equals("filters.q", "CAR");
    assert_eq!(slugs(&response), vec!["apex-carbon"]);
}

#[laravel::test]
async fn q_matches_a_description_keyword(app: Application) {
    seeded(&app).await;

    // "Pinlock" appears only in the helmet's description.
    let response = app.get("/shop?q=pinlock").await;
    assert_eq!(slugs(&response), vec!["apex-carbon"]);
}

#[laravel::test]
async fn q_matches_by_colourway(app: Application) {
    seeded(&app).await;

    // "Tan Leather" is the helmet's colourway only.
    let response = app.get("/shop?q=tan%20leather").await;
    assert_eq!(slugs(&response), vec!["apex-carbon"]);
}

#[laravel::test]
async fn q_matches_a_category_label(app: Application) {
    seeded(&app).await;

    // "parts" matches the category itself: all three active parts products.
    let response = app.get("/shop?q=parts").await;
    response.assert_inertia().equals("filters.category", Value::Null);
    let mut found = slugs(&response);
    found.sort();
    assert_eq!(
        found,
        vec![
            "akrapovic-slip-on-exhaust-ktm-390".to_string(),
            "brembo-cnc-master-cylinder".to_string(),
            "ohlins-rear-monoshock-re-650".to_string(),
        ]
    );
}

#[laravel::test]
async fn q_composes_with_category_price_and_sort(app: Application) {
    seeded(&app).await;

    // Both must hold: "carbon" + helmets → the helmet; "carbon" + gear → none.
    let helmet = app.get("/shop?q=carbon&category=helmets").await;
    assert_eq!(slugs(&helmet), vec!["apex-carbon"]);

    let gear = app.get("/shop?q=carbon&category=gear").await;
    gear.assert_inertia()
        .has_count("products", 0)
        .equals("products", json!([]));

    // Sort composes: an empty-q sort stays cheapest-first as before, and
    // with q the matches are ordered the same way.
    let sorted = app.get("/shop?q=parts&sort=price-asc").await;
    let ordered = slugs(&sorted);
    assert_eq!(ordered.first().map(String::as_str), Some("brembo-cnc-master-cylinder"));
    assert_eq!(ordered.last().map(String::as_str), Some("ohlins-rear-monoshock-re-650"));
}

#[laravel::test]
async fn inactive_products_never_match(app: Application) {
    seeded(&app).await;

    // The Carbon Lever Guard is inactive (discontinued) though its name
    // and description contain "carbon" / "lever".
    let response = app.get("/shop?q=lever").await;
    response.assert_inertia().has_count("products", 0);
    assert!(slugs(&response).is_empty());

    let carbon = app.get("/shop?q=carbon").await;
    assert!(!slugs(&carbon).iter().any(|slug| slug == "carbon-lever-guard"));
}

#[laravel::test]
async fn a_blank_or_whitespace_q_behaves_as_no_filter(app: Application) {
    seeded(&app).await;

    for path in ["/shop", "/shop?q=", "/shop?q=%20%20"] {
        let response = app.get(path).await;
        response
            .assert_inertia()
            .component("Shop")
            .has_count("products", 8)
            .equals("filters.q", Value::Null);
    }
}

#[laravel::test]
async fn a_no_match_q_returns_empty_and_echoes_the_term(app: Application) {
    seeded(&app).await;

    let response = app.get("/shop?q=zzznomatch").await;
    response
        .assert_inertia()
        .has_count("products", 0)
        .equals("filters.q", "zzznomatch");
}

#[laravel::test]
async fn q_is_trimmed_before_matching_and_echoing(app: Application) {
    seeded(&app).await;

    let response = app.get("/shop?q=%20carbon%20").await;
    response.assert_inertia().equals("filters.q", "carbon");
    assert_eq!(slugs(&response), vec!["apex-carbon"]);
}
