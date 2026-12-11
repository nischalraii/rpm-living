use laravel::db::seeder;
use laravel::model::create;
use laravel::str;
use serde::Deserialize;

use crate::config::services::StoreAdmin;
use crate::models::{
    Address, Category, HeroSlide, HomeSection, HomeSectionKind, NavAudience, NavItem, Product, ProductSource,
    ProductVariant, Size, User,
};
/// Extracted from `frontend/prototype.html` by `_tools/extract_catalogue.py`.
/// Embedded at compile time so a deployed binary seeds without the workspace.
const CATALOGUE_JSON: &str = include_str!("../../../frontend/catalogue.json");

/// Catalogue images live beside the prototype; the seeder copies them into the
/// app's public storage so the storefront never hotlinks.
const IMAGE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../frontend/assets/images");
const PUBLIC_IMAGE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/storage/app/public/products");

#[derive(Deserialize)]
struct Catalogue {
    products: Vec<CatalogueProduct>,
}

#[derive(Deserialize)]
struct CatalogueProduct {
    slug: String,
    name: String,
    category: Category,
    description: String,
    price_paisa: i64,
    image: String,
    variants: CatalogueVariants,
}

#[derive(Deserialize)]
struct CatalogueVariants {
    #[serde(default)]
    sizes: Vec<Size>,
    #[serde(default)]
    colors: Vec<String>,
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    seed_admin().await?;
    seed_demo_customer().await?;
    seed_catalogue().await?;
    seed_homepage().await?;

    Ok(())
}

async fn seed_admin() -> laravel::Result<()> {
    let config = laravel::config();
    let admin = config.section::<StoreAdmin>();
    let password = admin.password.clone().unwrap_or_else(|| {
        let generated = str::random(20);
        println!("Seeded admin {} with password: {generated}", admin.email);
        generated
    });

    User::first_or_create(
        User::email.eq(admin.email.as_str()),
        create!(User {
            name: "RPM Admin",
            email: admin.email.as_str(),
            email_verified_at: laravel::now(),
            password: password.as_str(),
            is_admin: true,
        }),
    )
    .await?;

    Ok(())
}

async fn seed_demo_customer() -> laravel::Result<()> {
    let customer = User::first_or_create(
        User::email.eq("demo@rpmliving.com.np"),
        create!(User {
            name: "Siddhartha Thapa",
            email: "demo@rpmliving.com.np",
            email_verified_at: laravel::now(),
            password: "password",
        }),
    )
    .await?;

    Address::first_or_create(
        Address::user_id.eq(customer.id),
        create!(Address {
            user_id: customer.id,
            label: "Home",
            recipient: "Siddhartha Thapa",
            phone: "+977 9800000000",
            address_line: "House #42, Lazimpat Road, Ward 2",
            city: "Kathmandu",
            zone: "Bagmati",
            postal_code: Some("44600"),
            is_default: true,
        }),
    )
    .await?;

    Ok(())
}

async fn seed_catalogue() -> laravel::Result<()> {
    let catalogue: Catalogue =
        serde_json::from_str(CATALOGUE_JSON).map_err(|error| laravel::Error::msg(error.to_string()))?;

    for entry in &catalogue.products {
        let image_path = copy_image(&entry.slug, &entry.image).await?;
        let colorway = entry.variants.colors.first().cloned();

        let product = Product::first_or_create(
            Product::slug.eq(entry.slug.as_str()),
            create!(Product {
                name: entry.name.as_str(),
                slug: entry.slug.as_str(),
                category: entry.category,
                description: entry.description.as_str(),
                price_paisa: entry.price_paisa,
                stock: if entry.variants.sizes.is_empty() { 10 } else { 0 },
                colorway: colorway.as_deref(),
                featured_image_path: image_path.as_str(),
            }),
        )
        .await?;

        for size in &entry.variants.sizes {
            ProductVariant::first_or_create(
                ProductVariant::product_id.eq(product.id) & ProductVariant::size.eq(*size),
                create!(ProductVariant {
                    product_id: product.id,
                    size: *size,
                    stock: variant_stock(*size),
                }),
            )
            .await?;
        }
    }

    // Two discontinued lines so the admin screens have an inactive state to show.
    for (slug, name, description, price_paisa) in [
        (
            "rpm-track-day-leathers",
            "RPM Track Day Leathers",
            "One-piece race suit, withdrawn from sale while the next batch is cut.",
            7_800_000,
        ),
        (
            "carbon-lever-guard",
            "Carbon Lever Guard",
            "Universal brake lever guard, discontinued.",
            650_000,
        ),
    ] {
        Product::first_or_create(
            Product::slug.eq(slug),
            create!(Product {
                name,
                slug,
                category: Category::Gear,
                description,
                price_paisa,
                featured_image_path: "products/placeholder.jpg",
                is_active: false,
            }),
        )
        .await?;
    }

    Ok(())
}

/// Stage 11: the CMS rows that reproduce today's hardcoded homepage
/// exactly — one active hero slide with the current copy, the three
/// current header links, the Categories row, then Featured Pieces
/// (newest 4). Idempotent like the catalogue seed: keyed on natural
/// fields, so re-seeding is a no-op and admin edits survive.
async fn seed_homepage() -> laravel::Result<()> {
    HeroSlide::first_or_create(
        HeroSlide::title.eq("RPM LIVING"),
        create!(HeroSlide {
            image_path: "home/hero.jpg",
            eyebrow: Some("RPM LIVING • MOTORCYCLE APPAREL & GEAR"),
            title: "RPM LIVING",
            subtitle: Some("PARTS. GEAR. EVERYTHING FOR THE RIDE."),
            cta_label: Some("Shop Now"),
            cta_url: Some("/shop"),
            position: 0,
            is_active: true,
        }),
    )
    .await?;

    for (position, label, url) in [
        (0, "Shop", "/shop"),
        (1, "Motorcycle Brands", "/shop?category=parts"),
        (2, "Accessories", "/shop?category=accessories"),
    ] {
        NavItem::first_or_create(
            NavItem::label.eq(label),
            create!(NavItem {
                label,
                url,
                audience: NavAudience::All,
                position,
                is_active: true,
            }),
        )
        .await?;
    }

    HomeSection::first_or_create(
        HomeSection::kind.eq(HomeSectionKind::CategoryRow) & HomeSection::title.eq("Categories"),
        create!(HomeSection {
            kind: HomeSectionKind::CategoryRow,
            title: Some("Categories"),
            eyebrow: Some("01 / Curated Collections"),
            position: 0,
            is_active: true,
            product_source: None::<ProductSource>,
            category: None::<Category>,
            product_ids: None::<String>,
            limit: None::<i64>,
            text: None::<String>,
            cta_label: Some("Explore Full Archive"),
            cta_url: Some("/shop"),
        }),
    )
    .await?;

    HomeSection::first_or_create(
        HomeSection::kind.eq(HomeSectionKind::ProductRow) & HomeSection::title.eq("Featured Pieces"),
        create!(HomeSection {
            kind: HomeSectionKind::ProductRow,
            title: Some("Featured Pieces"),
            eyebrow: Some("02 / Selected Works"),
            position: 1,
            is_active: true,
            product_source: Some(ProductSource::Newest),
            category: None::<Category>,
            product_ids: None::<String>,
            limit: Some(4),
            text: None::<String>,
            cta_label: None::<String>,
            cta_url: None::<String>,
        }),
    )
    .await?;

    Ok(())
}

fn variant_stock(size: Size) -> i64 {
    match size {
        Size::S => 4,
        Size::M => 7,
        Size::L => 5,
        Size::XL => 2,
    }
}

/// Copies a catalogue image into public storage and returns its stored path.
/// A missing source is not fatal: the row still gets a path, and the seed run
/// reports it so the image can be restored.
async fn copy_image(slug: &str, image: &str) -> laravel::Result<String> {
    let stored = format!("products/{slug}.jpg");

    tokio::fs::create_dir_all(PUBLIC_IMAGE_DIR)
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    let source = format!("{IMAGE_DIR}/{image}");
    let destination = format!("{PUBLIC_IMAGE_DIR}/{slug}.jpg");

    if let Err(error) = tokio::fs::copy(&source, &destination).await {
        eprintln!("seed: could not copy {source} to {destination}: {error}");
    }

    Ok(stored)
}
