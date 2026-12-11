//! Stage 11 CMS tests: the seeded homepage reproduces the pre-CMS homepage,
//! inactive rows never reach the browser, nav items filter by principal,
//! the admin manages slides/nav/sections through `/admin/content`, and
//! text blocks render escaped.

use app::models::{HeroSlide, HomeSection, NavItem, Product, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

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

fn prop(response: &TestResponse, path: &str) -> Value {
    response.assert_inertia().prop(path).cloned().unwrap_or(Value::Null)
}

fn nav_labels(response: &TestResponse) -> Vec<String> {
    prop(response, "nav_items")
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|item| item.get("label").and_then(Value::as_str).map(str::to_string))
        .collect()
}

#[laravel::test]
async fn the_seed_reproduces_todays_homepage(app: Application) {
    seeded(&app).await;

    let response = app.get("/").await;
    response.assert_inertia().component("Home");

    // One active slide with today's copy.
    let slides = prop(&response, "slides").as_array().unwrap().clone();
    assert_eq!(slides.len(), 1);
    assert_eq!(slides[0]["title"], "RPM LIVING");
    assert_eq!(slides[0]["subtitle"], "PARTS. GEAR. EVERYTHING FOR THE RIDE.");
    assert_eq!(slides[0]["cta_label"], "Shop Now");
    assert_eq!(slides[0]["cta_url"], "/shop");
    assert_eq!(slides[0]["image_url"], "/storage/home/hero.jpg");

    // The three header links, unchanged.
    assert_eq!(nav_labels(&response), vec!["Shop", "Motorcycle Brands", "Accessories"]);

    // Categories row first, then Featured Pieces (newest 4).
    let sections = prop(&response, "sections").as_array().unwrap().clone();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0]["kind"], "category_row");
    assert_eq!(sections[0]["title"], "Categories");
    assert_eq!(sections[0]["category_tiles"].as_array().unwrap().len(), 6);

    assert_eq!(sections[1]["kind"], "product_row");
    assert_eq!(sections[1]["title"], "Featured Pieces");
    let featured = sections[1]["products"].as_array().unwrap().clone();
    assert_eq!(featured.len(), 4, "seeded Featured row shows the newest 4");

    let newest = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::created_at.desc())
        .limit(4)
        .get()
        .await
        .unwrap();
    let expected: Vec<i64> = newest.iter().map(|product| product.id).collect();
    let actual: Vec<i64> = featured
        .iter()
        .filter_map(|product| product.get("id").and_then(Value::as_i64))
        .collect();
    assert_eq!(actual, expected, "Featured Pieces are the newest four active products");
}

#[laravel::test]
async fn a_second_slide_appears_after_the_first_in_position_order(app: Application) {
    seeded(&app).await;

    create!(HeroSlide {
        image_path: "home/hero-second.jpg",
        eyebrow: None::<String>,
        title: "Second Slide",
        subtitle: None::<String>,
        cta_label: None::<String>,
        cta_url: None::<String>,
        position: 1,
        is_active: true,
    })
    .await
    .unwrap();

    app.get("/")
        .await
        .assert_inertia()
        .has_count("slides", 2)
        .equals("slides.0.title", "RPM LIVING")
        .equals("slides.1.title", "Second Slide");
}

#[laravel::test]
async fn an_inactive_slide_never_reaches_the_homepage_props(app: Application) {
    seeded(&app).await;

    create!(HeroSlide {
        image_path: "home/hero-hidden.jpg",
        eyebrow: None::<String>,
        title: "Hidden Slide",
        subtitle: None::<String>,
        cta_label: None::<String>,
        cta_url: None::<String>,
        position: 1,
        is_active: false,
    })
    .await
    .unwrap();

    let response = app.get("/").await;
    response.assert_inertia().has_count("slides", 1);
    let body = response.text();
    assert!(
        !body.contains("Hidden Slide"),
        "inactive slide copy must not be in the page at all"
    );
}

#[laravel::test]
async fn nav_items_filter_by_principal(app: Application) {
    seeded(&app).await;

    create!(NavItem {
        label: "Members Lounge",
        url: "/account",
        audience: app::models::NavAudience::Members,
        position: 3,
        is_active: true,
    })
    .await
    .unwrap();
    create!(NavItem {
        label: "Guest Deals",
        url: "/shop",
        audience: app::models::NavAudience::Guests,
        position: 4,
        is_active: true,
    })
    .await
    .unwrap();

    let guest = app.get("/").await;
    assert_eq!(
        nav_labels(&guest),
        vec!["Shop", "Motorcycle Brands", "Accessories", "Guest Deals"],
        "guests see all + guests items, never the members item"
    );
    assert!(
        !guest.text().contains("Members Lounge"),
        "members URL/label must not reach a guest page"
    );

    let member = app.get("/").acting_as(&customer().await).await;
    assert_eq!(
        nav_labels(&member),
        vec!["Shop", "Motorcycle Brands", "Accessories", "Members Lounge"],
        "members see all + members items, never the guests item"
    );
    assert!(
        !member.text().contains("Guest Deals"),
        "guests URL/label must not reach a member page"
    );
}

#[laravel::test]
async fn an_admin_text_block_and_manual_row_render_in_position_order(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    // Text block at position 1 — between the seeded Categories (0) and
    // Featured Pieces (1, pushed after by id tiebreak is not enough, so
    // use position 5 to sit after both).
    app.post("/admin/content/sections")
        .acting_as(&admin)
        .form([
            ("kind", "text_block"),
            ("title", "Ride Notice"),
            ("text", "Monsoon closures apply until the roads clear."),
            ("position", "5"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/admin/content");

    let gloves = Product::query()
        .filter(Product::slug.eq("kevlar-moto-riding-gloves"))
        .first_or_fail()
        .await
        .unwrap();
    let helmet = Product::query()
        .filter(Product::slug.eq("apex-carbon"))
        .first_or_fail()
        .await
        .unwrap();

    app.post("/admin/content/sections")
        .acting_as(&admin)
        .form([
            ("kind", "product_row"),
            ("title", "Hand Picked"),
            ("product_source", "manual"),
            ("product_ids", &format!("{}, {}", gloves.id, helmet.id)),
            ("limit", "4"),
            ("position", "6"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/admin/content");

    let response = app.get("/").await;
    response.assert_inertia().has_count("sections", 4);

    let sections = prop(&response, "sections").as_array().unwrap().clone();
    assert_eq!(sections[0]["title"], "Categories");
    assert_eq!(sections[1]["title"], "Featured Pieces");
    assert_eq!(sections[2]["kind"], "text_block");
    assert_eq!(sections[2]["title"], "Ride Notice");
    assert_eq!(sections[2]["text"], "Monsoon closures apply until the roads clear.");
    assert_eq!(sections[3]["title"], "Hand Picked");

    let picked = sections[3]["products"].as_array().unwrap().clone();
    let picked_ids: Vec<i64> = picked
        .iter()
        .filter_map(|product| product.get("id").and_then(Value::as_i64))
        .collect();
    assert_eq!(
        picked_ids,
        vec![gloves.id, helmet.id],
        "manual rows keep the admin's id order"
    );
}

#[laravel::test]
async fn a_script_text_block_renders_as_escaped_plain_text(app: Application) {
    seeded(&app).await;

    create!(HomeSection {
        kind: app::models::HomeSectionKind::TextBlock,
        title: Some("Escaping".to_string()),
        eyebrow: None::<String>,
        position: 9,
        is_active: true,
        product_source: None::<app::models::ProductSource>,
        category: None::<app::models::Category>,
        product_ids: None::<String>,
        limit: None::<i64>,
        text: Some("<script>alert(1)</script>".to_string()),
        cta_label: None::<String>,
        cta_url: None::<String>,
    })
    .await
    .unwrap();

    let response = app.get("/").await;
    // The prop carries the raw string as data...
    response
        .assert_inertia()
        .equals("sections.2.text", "<script>alert(1)</script>");
    // ...and the rendered HTML contains no script element from it: the
    // exact payload appears only as JSON-escaped text inside the Inertia
    // page script, never as a live tag.
    let body = response.text();
    assert!(
        !body.contains(r#"<script>alert(1)</script>"#),
        "a live script tag from CMS text must never reach the page"
    );
}

#[laravel::test]
async fn content_is_admin_only_at_the_route(app: Application) {
    seeded(&app).await;

    app.get("/admin/content").await.assert_redirect_to("/admin/login");

    app.get("/admin/content")
        .acting_as(&customer().await)
        .await
        .assert_status(403);

    app.get("/admin/content")
        .acting_as(&admin().await)
        .await
        .assert_inertia()
        .component("AdminContent")
        .has_count("slides", 1)
        .has_count("nav_items", 3)
        .has_count("sections", 2);
}

#[laravel::test]
async fn an_admin_can_publish_a_slide_and_toggle_it_off(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    app.post("/admin/content/slides")
        .acting_as(&admin)
        .form([
            ("title", "Dashain Sale"),
            ("eyebrow", "Limited Time"),
            ("subtitle", "Up to 30% off riding gear."),
            ("cta_label", "See Deals"),
            ("cta_url", "/shop"),
            ("position", "1"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/admin/content");

    app.get("/")
        .await
        .assert_inertia()
        .has_count("slides", 2)
        .equals("slides.1.title", "Dashain Sale");

    let slide = HeroSlide::query()
        .filter(HeroSlide::title.eq("Dashain Sale"))
        .first_or_fail()
        .await
        .unwrap();

    app.post(&format!("/admin/content/slides/{}/toggle", slide.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/content");

    app.get("/").await.assert_inertia().has_count("slides", 1);
}

#[laravel::test]
async fn a_bad_link_is_rejected_without_touching_the_storefront(app: Application) {
    seeded(&app).await;
    let admin = admin().await;

    app.post("/admin/content/nav")
        .acting_as(&admin)
        .form([
            ("label", "Evil"),
            ("url", "javascript:alert(1)"),
            ("audience", "all"),
            ("position", "9"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/admin/content");

    assert_eq!(
        NavItem::query()
            .filter(NavItem::label.eq("Evil"))
            .count()
            .await
            .unwrap(),
        0,
        "a javascript: link never becomes a nav row"
    );
}
