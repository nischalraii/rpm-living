use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::images;
use crate::models::{
    Category, HeroSlide, HomeSection, HomeSectionKind, Product, ProductSource, ProductVariant, User, Wishlist,
};

/// One card in a grid. Money stays in paisa; the frontend formats it.
#[derive(Clone, Serialize)]
pub struct ProductCard {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub category: Category,
    pub price_paisa: i64,
    pub image_url: String,
    /// Responsive variants (existence-checked; `None` for uploads).
    pub image_srcset: Option<String>,
    pub image_webp_srcset: Option<String>,
    /// Portrait derivative for the 4:5 tiles, when one was encoded.
    pub image_portrait_url: Option<String>,
    pub image_portrait_srcset: Option<String>,
    pub image_portrait_webp_srcset: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct CategoryTile {
    pub name: &'static str,
    pub href: &'static str,
    pub image_url: &'static str,
    pub image_srcset: Option<String>,
    pub image_webp_srcset: Option<String>,
    /// The tile's shop category, for CMS `category_row` filtering. `None`
    /// for the delisted “Apparel” tile, which belongs to no row filter.
    pub category: Option<Category>,
}

#[derive(Serialize)]
pub struct ShopFilters {
    pub category: Option<String>,
    pub price: Option<String>,
    pub sort: String,
    pub q: Option<String>,
}

#[laravel::query]
pub struct ShopQuery {
    category: Option<Category>,
    price: Option<String>,
    sort: Option<String>,
    q: Option<String>,
}

#[derive(Serialize)]
pub struct ProductDetailProps {
    pub product: ProductCard,
    pub description: String,
    pub stock: i64,
    pub variants: Vec<VariantView>,
}

#[derive(Serialize)]
pub struct VariantView {
    pub id: i64,
    pub size: String,
    pub stock: i64,
}

#[derive(Serialize)]
pub struct SlideView {
    pub id: i64,
    pub eyebrow: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    pub image_url: String,
    pub image_srcset: Option<String>,
    pub image_webp_srcset: Option<String>,
}

#[derive(Serialize)]
pub struct SectionView {
    pub kind: String,
    pub title: Option<String>,
    pub eyebrow: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    pub text: Option<String>,
    pub products: Vec<ProductCard>,
    pub category_tiles: Vec<CategoryTile>,
}

pub async fn home() -> laravel::Result<Page> {
    let slides = HeroSlide::query()
        .filter(HeroSlide::is_active.eq(true))
        .order_by(HeroSlide::position)
        .order_by(HeroSlide::id)
        .get()
        .await?
        .into_iter()
        .map(|slide| SlideView {
            id: slide.id,
            eyebrow: slide.eyebrow,
            title: slide.title,
            subtitle: slide.subtitle,
            cta_label: slide.cta_label,
            cta_url: slide.cta_url,
            image_url: format!("/storage/{}", slide.image_path),
            image_srcset: images::srcset_for(&slide.image_path, HERO_VARIANTS, Some(1392)),
            image_webp_srcset: images::webp_srcset_for(&slide.image_path, HERO_VARIANTS, Some(1392)),
        })
        .collect::<Vec<_>>();

    let section_rows = HomeSection::query()
        .filter(HomeSection::is_active.eq(true))
        .order_by(HomeSection::position)
        .order_by(HomeSection::id)
        .get()
        .await?;

    let mut sections = Vec::with_capacity(section_rows.len());

    for section in &section_rows {
        let (products, tiles) = section_products(section).await?;

        sections.push(SectionView {
            kind: section.kind.as_str().to_string(),
            title: section.title.clone(),
            eyebrow: section.eyebrow.clone(),
            cta_label: section.cta_label.clone(),
            cta_url: section.cta_url.clone(),
            text: section.text.clone(),
            products,
            category_tiles: tiles,
        });
    }

    Ok(inertia::render("Home", props! { slides, sections }))
}

/// Resolve one section's products (or category tiles) server-side.
/// Inactive products never resolve: `newest`/`category` filter `is_active`
/// in the query and `manual` drops ids whose product is inactive or gone.
async fn section_products(section: &HomeSection) -> laravel::Result<(Vec<ProductCard>, Vec<CategoryTile>)> {
    match section.kind {
        HomeSectionKind::TextBlock => Ok((Vec::new(), Vec::new())),
        HomeSectionKind::CategoryRow => {
            let tiles = match section.category {
                Some(category) => category_tiles()
                    .into_iter()
                    .filter(|tile| tile.category == Some(category))
                    .collect(),
                None => category_tiles(),
            };

            Ok((Vec::new(), tiles))
        }
        HomeSectionKind::ProductRow => {
            let limit = section.limit.unwrap_or(4).clamp(1, 48);
            let products = match section.product_source {
                Some(ProductSource::Manual) => manual_products(section, limit).await?,
                Some(ProductSource::Category) => {
                    let category = section.category.unwrap_or(Category::Gear);
                    Product::query()
                        .filter(Product::is_active.eq(true))
                        .filter(Product::category.eq(category))
                        .order_by(Product::created_at.desc())
                        .limit(limit.max(0) as u64)
                        .get()
                        .await?
                        .into_iter()
                        .map(ProductCard::from)
                        .collect()
                }
                _ => Product::query()
                    .filter(Product::is_active.eq(true))
                    .order_by(Product::created_at.desc())
                    .limit(limit.max(0) as u64)
                    .get()
                    .await?
                    .into_iter()
                    .map(ProductCard::from)
                    .collect(),
            };

            Ok((products, Vec::new()))
        }
    }
}

/// Manual rows keep the admin's id order, skip missing/inactive products,
/// and dedupe repeats.
async fn manual_products(section: &HomeSection, limit: i64) -> laravel::Result<Vec<ProductCard>> {
    let ids = section
        .product_ids
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .collect::<Vec<_>>();

    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let products = Product::query()
        .filter(Product::is_active.eq(true))
        .filter(Product::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|product| (product.id, ProductCard::from(&product)))
        .collect::<std::collections::HashMap<_, _>>();

    let mut seen = std::collections::HashSet::new();
    let mut resolved = Vec::new();

    for id in ids {
        if resolved.len() as i64 >= limit {
            break;
        }
        if seen.insert(id) {
            if let Some(card) = products.get(&id) {
                resolved.push(card.clone());
            }
        }
    }

    Ok(resolved)
}

pub async fn shop(Query(query): Query<ShopQuery>) -> laravel::Result<Page> {
    let mut products = Product::query().filter(Product::is_active.eq(true));

    // Stage 12 search: a non-blank `q` trims to a case-insensitive substring
    // match over name, description, colourway and category label. Blank or
    // whitespace-only values behave as no filter at all. All other filters
    // compose with it; the trimmed term is echoed back in `filters.q`.
    let term = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);

    if let Some(term) = term.as_deref() {
        let mut matches =
            Product::name.contains(term) | Product::description.contains(term) | Product::colorway.contains(term);

        // The category column is an enum, not text: a term that names a
        // category also matches every product in it.
        if let Some(category) = Category::parse(&term.to_lowercase()) {
            matches = matches | Product::category.eq(category);
        }

        products = products.filter(matches);
    }

    if let Some(category) = query.category {
        products = products.filter(Product::category.eq(category));
    }

    if let Some(price) = query.price.as_deref() {
        products = match price {
            "under-15k" => products.filter(Product::price_paisa.lt(1_500_000)),
            "15k-50k" => products.filter(Product::price_paisa.ge(1_500_000) & Product::price_paisa.le(5_000_000)),
            "above-50k" => products.filter(Product::price_paisa.gt(5_000_000)),
            _ => products,
        };
    }

    let sort = query.sort.unwrap_or_else(|| "featured".to_string());

    products = match sort.as_str() {
        "price-asc" => products.order_by(Product::price_paisa),
        "price-desc" => products.order_by(Product::price_paisa.desc()),
        _ => products.order_by(Product::created_at.desc()),
    };

    let products = products
        .get()
        .await?
        .into_iter()
        .map(ProductCard::from)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Shop",
        props! {
            products,
            filters => ShopFilters {
                category: query.category.map(category_slug),
                price: query.price,
                sort,
                q: term,
            },
        },
    ))
}

pub async fn product(Params(slug): Params<String>, request: Request) -> laravel::Result<Page> {
    let product = Product::query()
        .with(Product::variants)
        .filter(Product::is_active.eq(true))
        .filter(Product::slug.eq(slug.as_str()))
        .first_or_fail()
        .await?;

    let mut variants = product.variants.iter().map(VariantView::from).collect::<Vec<_>>();
    variants.sort_by_key(|variant| size_rank(&variant.size));

    let is_wishlisted = match request.user::<User>().await? {
        Some(user) => {
            Wishlist::query()
                .filter(Wishlist::user_id.eq(user.id))
                .filter(Wishlist::product_id.eq(product.id))
                .count()
                .await?
                > 0
        }
        None => false,
    };

    Ok(inertia::render(
        "ProductDetail",
        props! {
            description => product.description.clone(),
            stock => product.stock,
            variants,
            is_wishlisted,
            product => ProductCard::from(&product),
        },
    ))
}

/// Sizes read S, M, L, XL, not alphabetically.
fn size_rank(size: &str) -> u8 {
    match size {
        "S" => 0,
        "M" => 1,
        "L" => 2,
        "XL" => 3,
        _ => u8::MAX,
    }
}

impl From<&ProductVariant> for VariantView {
    fn from(variant: &ProductVariant) -> Self {
        Self {
            id: variant.id,
            size: variant.size.to_string(),
            stock: variant.stock,
        }
    }
}

/// Derivative widths encoded beside the seeded masters.
const PRODUCT_VARIANTS: &[(&str, u32)] = &[("-640", 640)];
const HERO_VARIANTS: &[(&str, u32)] = &[("-768", 768)];
const CATEGORY_VARIANTS: &[(&str, u32)] = &[("-480", 480)];

impl From<Product> for ProductCard {
    fn from(product: Product) -> Self {
        Self::from(&product)
    }
}

impl From<&Product> for ProductCard {
    fn from(product: &Product) -> Self {
        let portrait = images::portrait_variants(&product.featured_image_path);
        Self {
            id: product.id,
            slug: product.slug.clone(),
            name: product.name.clone(),
            category: product.category,
            price_paisa: product.price_paisa,
            image_url: format!("/storage/{}", product.featured_image_path),
            image_srcset: images::srcset_for(&product.featured_image_path, PRODUCT_VARIANTS, Some(1184)),
            image_webp_srcset: images::webp_srcset_for(&product.featured_image_path, PRODUCT_VARIANTS, Some(1184)),
            image_portrait_url: portrait.0,
            image_portrait_srcset: portrait.1,
            image_portrait_webp_srcset: portrait.2,
        }
    }
}

fn category_slug(category: Category) -> String {
    match category {
        Category::Helmets => "helmets",
        Category::Gear => "gear",
        Category::Parts => "parts",
        Category::Accessories => "accessories",
        Category::Maintenance => "maintenance",
    }
    .to_string()
}

fn category_tile(
    name: &'static str,
    href: &'static str,
    stored_path: &'static str,
    category: Option<Category>,
) -> CategoryTile {
    CategoryTile {
        name,
        href,
        image_url: Box::leak(format!("/storage/{stored_path}").into_boxed_str()),
        image_srcset: images::srcset_for(stored_path, CATEGORY_VARIANTS, Some(704)),
        image_webp_srcset: images::webp_srcset_for(stored_path, CATEGORY_VARIANTS, Some(704)),
        category,
    }
}

fn category_tiles() -> Vec<CategoryTile> {
    vec![
        category_tile(
            "Helmets",
            "/shop?category=helmets",
            "home/cat-helmets.jpg",
            Some(Category::Helmets),
        ),
        category_tile(
            "Riding Gear",
            "/shop?category=gear",
            "home/cat-riding-gear.jpg",
            Some(Category::Gear),
        ),
        category_tile(
            "Accessories",
            "/shop?category=accessories",
            "home/cat-accessories.jpg",
            Some(Category::Accessories),
        ),
        category_tile(
            "Parts",
            "/shop?category=parts",
            "home/cat-parts.jpg",
            Some(Category::Parts),
        ),
        category_tile(
            "Maintenance",
            "/shop?category=maintenance",
            "home/cat-maintenance.jpg",
            Some(Category::Maintenance),
        ),
        category_tile("Apparel", "/shop", "home/cat-apparel.jpg", None),
    ]
}
