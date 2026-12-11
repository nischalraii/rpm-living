//! The homepage CMS under `/admin/content` (stage 11): hero slides, nav
//! items and home sections. Every handler sits behind `Authenticate` +
//! `RequireAdmin`. The publish toggle (`is_active`) + `position` is the
//! whole lifecycle — there is no draft/preview/scheduling in v1, and the
//! admin page says so.

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};

use crate::models::{Category, HeroSlide, HomeSection, HomeSectionKind, NavAudience, NavItem, Product, ProductSource};

const CATEGORIES: [&str; 5] = ["helmets", "gear", "parts", "accessories", "maintenance"];

// ---------------------------------------------------------------------------
// Shared form helpers
// ---------------------------------------------------------------------------

/// A CMS link is either an internal path (`/shop?category=helmets`) or an
/// absolute http(s) URL. Anything else (`javascript:`, protocol-relative,
/// scheme-less hosts) never reaches the storefront.
pub fn valid_link(url: &str) -> bool {
    let url = url.trim();

    if url.starts_with('/') && !url.starts_with("//") {
        return true;
    }

    url.starts_with("https://") || url.starts_with("http://")
}

fn optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn parse_category(value: &str) -> Option<Category> {
    match value {
        "helmets" => Some(Category::Helmets),
        "gear" => Some(Category::Gear),
        "parts" => Some(Category::Parts),
        "accessories" => Some(Category::Accessories),
        "maintenance" => Some(Category::Maintenance),
        _ => None,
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

/// The admin forms send "1"/"0" (or nothing at all) for the publish toggle;
/// same convention as the product form in stage 07.
fn active_value(value: Option<&str>) -> bool {
    value.map_or(true, |value| value != "0" && value != "false")
}

/// Flash a warning when a toggle would leave a list with nothing published:
/// the storefront then renders an empty hero/body by design, and the admin
/// should know at the moment they do it.
async fn last_active_warning(slides: usize, sections: usize) -> Option<&'static str> {
    if sections == 0 && slides == 0 {
        return Some(
            "Warning: no homepage sections or hero slides are published. The homepage body will be empty and the hero will not show.",
        );
    }

    if sections == 0 {
        return Some("Warning: no homepage sections are published. The homepage body will be empty.");
    }

    if slides == 0 {
        return Some("Warning: no hero slides are published. The homepage hero will not show.");
    }

    None
}

// ---------------------------------------------------------------------------
// Hero slides
// ---------------------------------------------------------------------------

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct SlideInput {
    #[validate(required, max_length(200))]
    title: String,
    eyebrow: Option<String>,
    subtitle: Option<String>,
    cta_label: Option<String>,
    cta_url: Option<String>,
    #[validate(min_value(0))]
    position: Option<i64>,
    is_active: Option<String>,
    image: Option<UploadedFile>,
}

#[derive(Serialize)]
pub struct SlideRow {
    pub id: i64,
    pub title: String,
    pub eyebrow: Option<String>,
    pub subtitle: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    pub image_url: String,
    pub position: i64,
    pub is_active: bool,
}

fn slide_row(slide: &HeroSlide) -> SlideRow {
    SlideRow {
        id: slide.id,
        title: slide.title.clone(),
        eyebrow: slide.eyebrow.clone(),
        subtitle: slide.subtitle.clone(),
        cta_label: slide.cta_label.clone(),
        cta_url: slide.cta_url.clone(),
        image_url: format!("/storage/{}", slide.image_path),
        position: slide.position,
        is_active: slide.is_active,
    }
}

async fn stored_slide_image(input: &SlideInput, fallback: &str) -> laravel::Result<String> {
    match input.image.as_ref() {
        Some(image) => image.store("home").disk("public").await,
        None => Ok(fallback.to_string()),
    }
}

pub async fn index() -> laravel::Result<Page> {
    let slides = HeroSlide::query()
        .order_by(HeroSlide::position)
        .order_by(HeroSlide::id)
        .get()
        .await?
        .iter()
        .map(slide_row)
        .collect::<Vec<_>>();

    let nav_items = NavItem::query()
        .order_by(NavItem::position)
        .order_by(NavItem::id)
        .get()
        .await?
        .iter()
        .map(|item| NavRow {
            id: item.id,
            label: item.label.clone(),
            url: item.url.clone(),
            audience: item.audience.as_str().to_string(),
            position: item.position,
            is_active: item.is_active,
        })
        .collect::<Vec<_>>();

    let sections = HomeSection::query()
        .order_by(HomeSection::position)
        .order_by(HomeSection::id)
        .get()
        .await?
        .iter()
        .map(section_row)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AdminContent",
        props! {
            slides,
            nav_items,
            sections,
            categories => CATEGORIES.to_vec(),
            products => product_options().await?,
        },
    ))
}

async fn product_options() -> laravel::Result<Vec<ProductOption>> {
    Ok(Product::query()
        .order_by(Product::name)
        .get()
        .await?
        .into_iter()
        .map(|product| ProductOption {
            id: product.id,
            name: product.name,
            is_active: product.is_active,
        })
        .collect())
}

#[derive(Serialize)]
pub struct ProductOption {
    pub id: i64,
    pub name: String,
    pub is_active: bool,
}

pub async fn store_slide(session: Session, Valid(input): Valid<SlideInput>) -> laravel::Result<Redirect> {
    let cta_url = optional_text(input.cta_url.clone());
    let cta_label = optional_text(input.cta_label.clone());

    if let Some(url) = cta_url.as_deref() {
        if !valid_link(url) {
            session.flash("admin_error", "The button link must start with / or http(s)://.");
            return Ok(Redirect::to("/admin/content"));
        }
    }

    let is_active = active_value(input.is_active.as_deref());
    let image_path = stored_slide_image(&input, "home/hero.jpg").await?;
    let eyebrow = optional_text(input.eyebrow.clone());
    let subtitle = optional_text(input.subtitle.clone());

    let slide = create!(HeroSlide {
        image_path: image_path.as_str(),
        eyebrow: eyebrow.as_deref(),
        title: input.title.trim(),
        subtitle: subtitle.as_deref(),
        cta_label: cta_label.as_deref(),
        cta_url: cta_url.as_deref(),
        position: input.position.unwrap_or(0).max(0),
        is_active,
    })
    .await?;

    session.flash("admin_status", format!("Slide “{}” was created.", slide.title));

    Ok(Redirect::to("/admin/content"))
}

pub async fn update_slide(
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<SlideInput>,
) -> laravel::Result<Redirect> {
    let mut slide = HeroSlide::query().find_or_fail(id).await?;

    let cta_url = optional_text(input.cta_url.clone());

    if let Some(url) = cta_url.as_deref() {
        if !valid_link(url) {
            session.flash("admin_error", "The button link must start with / or http(s)://.");
            return Ok(Redirect::to("/admin/content"));
        }
    }

    let image_path = stored_slide_image(&input, &slide.image_path).await?;
    let eyebrow = optional_text(input.eyebrow.clone());
    let subtitle = optional_text(input.subtitle.clone());
    let cta_label = optional_text(input.cta_label.clone());

    update!(slide {
        image_path: image_path.as_str(),
        eyebrow: eyebrow.as_deref(),
        title: input.title.trim(),
        subtitle: subtitle.as_deref(),
        cta_label: cta_label.as_deref(),
        cta_url: cta_url.as_deref(),
        position: input.position.unwrap_or(slide.position).max(0),
        is_active: active_value(input.is_active.as_deref()),
    })
    .await?;

    session.flash("admin_status", format!("Slide “{}” was updated.", slide.title));

    Ok(Redirect::to("/admin/content"))
}

pub async fn toggle_slide(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut slide = HeroSlide::query().find_or_fail(id).await?;
    let is_active = !slide.is_active;

    update!(slide { is_active }).await?;

    let slides = HeroSlide::query().filter(HeroSlide::is_active.eq(true)).count().await?;
    let sections = HomeSection::query()
        .filter(HomeSection::is_active.eq(true))
        .count()
        .await?;

    if let Some(warning) = last_active_warning(slides as usize, sections as usize).await {
        session.flash("admin_error", warning);
    } else {
        session.flash(
            "admin_status",
            format!(
                "Slide “{}” is now {}.",
                slide.title,
                if is_active { "published" } else { "hidden" }
            ),
        );
    }

    Ok(Redirect::to("/admin/content"))
}

pub async fn destroy_slide(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let slide = HeroSlide::query().find_or_fail(id).await?;

    HeroSlide::query().filter(HeroSlide::id.eq(slide.id)).delete().await?;

    session.flash("admin_status", format!("Slide “{}” was deleted.", slide.title));

    Ok(Redirect::to("/admin/content"))
}

// ---------------------------------------------------------------------------
// Nav items
// ---------------------------------------------------------------------------

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct NavInput {
    #[validate(required, max_length(80))]
    label: String,
    #[validate(required, max_length(300))]
    url: String,
    #[validate(required, one_of("all", "guests", "members"))]
    audience: String,
    #[validate(min_value(0))]
    position: Option<i64>,
    is_active: Option<String>,
}

#[derive(Serialize)]
pub struct NavRow {
    pub id: i64,
    pub label: String,
    pub url: String,
    pub audience: String,
    pub position: i64,
    pub is_active: bool,
}

pub async fn store_nav(session: Session, Valid(input): Valid<NavInput>) -> laravel::Result<Redirect> {
    if !valid_link(&input.url) {
        session.flash("admin_error", "Nav URLs must start with / or http(s)://.");
        return Ok(Redirect::to("/admin/content"));
    }

    let Some(audience) = NavAudience::parse(&input.audience) else {
        session.flash("admin_error", "Choose who the item is for.");
        return Ok(Redirect::to("/admin/content"));
    };

    let item = create!(NavItem {
        label: input.label.trim(),
        url: input.url.trim(),
        audience,
        position: input.position.unwrap_or(0).max(0),
        is_active: active_value(input.is_active.as_deref()),
    })
    .await?;

    session.flash("admin_status", format!("“{}” was added to the navigation.", item.label));

    Ok(Redirect::to("/admin/content"))
}

pub async fn update_nav(
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<NavInput>,
) -> laravel::Result<Redirect> {
    let mut item = NavItem::query().find_or_fail(id).await?;

    if !valid_link(&input.url) {
        session.flash("admin_error", "Nav URLs must start with / or http(s)://.");
        return Ok(Redirect::to("/admin/content"));
    }

    let Some(audience) = NavAudience::parse(&input.audience) else {
        session.flash("admin_error", "Choose who the item is for.");
        return Ok(Redirect::to("/admin/content"));
    };

    update!(item {
        label: input.label.trim(),
        url: input.url.trim(),
        audience,
        position: input.position.unwrap_or(item.position).max(0),
        is_active: active_value(input.is_active.as_deref()),
    })
    .await?;

    session.flash("admin_status", format!("“{}” was updated.", item.label));

    Ok(Redirect::to("/admin/content"))
}

pub async fn toggle_nav(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut item = NavItem::query().find_or_fail(id).await?;
    let is_active = !item.is_active;

    update!(item { is_active }).await?;

    session.flash(
        "admin_status",
        format!(
            "“{}” is now {}.",
            item.label,
            if is_active {
                "in the menu"
            } else {
                "hidden from the menu"
            }
        ),
    );

    Ok(Redirect::to("/admin/content"))
}

pub async fn destroy_nav(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let item = NavItem::query().find_or_fail(id).await?;

    NavItem::query().filter(NavItem::id.eq(item.id)).delete().await?;

    session.flash(
        "admin_status",
        format!("“{}” was removed from the navigation.", item.label),
    );

    Ok(Redirect::to("/admin/content"))
}

// ---------------------------------------------------------------------------
// Home sections
// ---------------------------------------------------------------------------

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct SectionInput {
    #[validate(required, one_of("product_row", "category_row", "text_block"))]
    kind: String,
    title: Option<String>,
    eyebrow: Option<String>,
    #[validate(min_value(0))]
    position: Option<i64>,
    is_active: Option<String>,
    product_source: Option<String>,
    category: Option<String>,
    product_ids: Option<String>,
    #[validate(min_value(1))]
    limit: Option<i64>,
    text: Option<String>,
    cta_label: Option<String>,
    cta_url: Option<String>,
}

#[derive(Serialize)]
pub struct SectionRow {
    pub id: i64,
    pub kind: String,
    pub title: Option<String>,
    pub eyebrow: Option<String>,
    pub position: i64,
    pub is_active: bool,
    pub product_source: Option<String>,
    pub category: Option<String>,
    pub product_ids: Option<String>,
    pub limit: Option<i64>,
    pub text: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
}

fn section_row(section: &HomeSection) -> SectionRow {
    SectionRow {
        id: section.id,
        kind: section.kind.as_str().to_string(),
        title: section.title.clone(),
        eyebrow: section.eyebrow.clone(),
        position: section.position,
        is_active: section.is_active,
        product_source: section.product_source.map(|source| source.as_str().to_string()),
        category: section.category.map(category_slug),
        product_ids: section.product_ids.clone(),
        limit: section.limit,
        text: section.text.clone(),
        cta_label: section.cta_label.clone(),
        cta_url: section.cta_url.clone(),
    }
}

/// Validate kind-specific input and normalize it into storable columns.
/// Returns an admin-facing error message on the first problem.
fn section_columns(input: &SectionInput) -> Result<SectionColumns, &'static str> {
    let kind = HomeSectionKind::parse(&input.kind).ok_or("Choose a section kind.")?;

    let cta_url = optional_text(input.cta_url.clone());
    if let Some(url) = cta_url.as_deref() {
        if !valid_link(url) {
            return Err("Section links must start with / or http(s)://.");
        }
    }

    let mut columns = SectionColumns {
        kind,
        product_source: None,
        category: None,
        product_ids: None,
        limit: None,
        text: None,
        cta_label: optional_text(input.cta_label.clone()),
        cta_url,
    };

    match kind {
        HomeSectionKind::TextBlock => {
            let text = optional_text(input.text.clone()).ok_or("A text block needs body text.")?;
            columns.text = Some(text);
        }
        HomeSectionKind::CategoryRow => {
            if let Some(category) = input
                .category
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                columns.category = Some(parse_category(category).ok_or("Choose a valid category for the row.")?);
            }
        }
        HomeSectionKind::ProductRow => {
            let source_name = input
                .product_source
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("newest");
            let source = ProductSource::parse(source_name).ok_or("Choose where the row gets its products.")?;
            columns.product_source = Some(source);
            columns.limit = Some(input.limit.unwrap_or(4).clamp(1, 48));

            match source {
                ProductSource::Newest => {}
                ProductSource::Category => {
                    let category = input
                        .category
                        .as_deref()
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .ok_or("A category row needs a category.")?;
                    columns.category = Some(parse_category(category).ok_or("Choose a valid category for the row.")?);
                }
                ProductSource::Manual => {
                    let ids = optional_text(input.product_ids.clone()).unwrap_or_default();
                    let parsed = ids
                        .split(',')
                        .filter_map(|part| part.trim().parse::<i64>().ok())
                        .collect::<Vec<_>>();
                    if parsed.is_empty() {
                        return Err("A manual row needs at least one product id.");
                    }
                    columns.product_ids = Some(parsed.iter().map(|id| id.to_string()).collect::<Vec<_>>().join(","));
                }
            }
        }
    }

    Ok(columns)
}

struct SectionColumns {
    kind: HomeSectionKind,
    product_source: Option<ProductSource>,
    category: Option<Category>,
    product_ids: Option<String>,
    limit: Option<i64>,
    text: Option<String>,
    cta_label: Option<String>,
    cta_url: Option<String>,
}

pub async fn store_section(session: Session, Valid(input): Valid<SectionInput>) -> laravel::Result<Redirect> {
    let columns = match section_columns(&input) {
        Ok(columns) => columns,
        Err(message) => {
            session.flash("admin_error", message);
            return Ok(Redirect::to("/admin/content"));
        }
    };

    let title = optional_text(input.title.clone());
    let eyebrow = optional_text(input.eyebrow.clone());

    create!(HomeSection {
        kind: columns.kind,
        title: title.as_deref(),
        eyebrow: eyebrow.as_deref(),
        position: input.position.unwrap_or(0).max(0),
        is_active: active_value(input.is_active.as_deref()),
        product_source: columns.product_source,
        category: columns.category,
        product_ids: columns.product_ids.as_deref(),
        limit: columns.limit,
        text: columns.text.as_deref(),
        cta_label: columns.cta_label.as_deref(),
        cta_url: columns.cta_url.as_deref(),
    })
    .await?;

    session.flash("admin_status", "Section was created.");

    Ok(Redirect::to("/admin/content"))
}

pub async fn update_section(
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    let mut section = HomeSection::query().find_or_fail(id).await?;

    let columns = match section_columns(&input) {
        Ok(columns) => columns,
        Err(message) => {
            session.flash("admin_error", message);
            return Ok(Redirect::to("/admin/content"));
        }
    };

    let title = optional_text(input.title.clone());
    let eyebrow = optional_text(input.eyebrow.clone());

    update!(section {
        kind: columns.kind,
        title: title.as_deref(),
        eyebrow: eyebrow.as_deref(),
        position: input.position.unwrap_or(section.position).max(0),
        is_active: active_value(input.is_active.as_deref()),
        product_source: columns.product_source,
        category: columns.category,
        product_ids: columns.product_ids.as_deref(),
        limit: columns.limit,
        text: columns.text.as_deref(),
        cta_label: columns.cta_label.as_deref(),
        cta_url: columns.cta_url.as_deref(),
    })
    .await?;

    session.flash("admin_status", "Section was updated.");

    Ok(Redirect::to("/admin/content"))
}

pub async fn toggle_section(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut section = HomeSection::query().find_or_fail(id).await?;
    let is_active = !section.is_active;

    update!(section { is_active }).await?;

    let slides = HeroSlide::query().filter(HeroSlide::is_active.eq(true)).count().await?;
    let sections = HomeSection::query()
        .filter(HomeSection::is_active.eq(true))
        .count()
        .await?;

    if let Some(warning) = last_active_warning(slides as usize, sections as usize).await {
        session.flash("admin_error", warning);
    } else {
        session.flash(
            "admin_status",
            format!("Section is now {}.", if is_active { "published" } else { "hidden" }),
        );
    }

    Ok(Redirect::to("/admin/content"))
}

pub async fn destroy_section(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    HomeSection::query().filter(HomeSection::id.eq(id)).delete().await?;

    session.flash("admin_status", "Section was deleted.");

    Ok(Redirect::to("/admin/content"))
}
