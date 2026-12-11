//! The admin backend: products, variants, orders and the COD collection
//! action. Every handler sits behind `Authenticate` + `RequireAdmin`.

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};

use crate::models::{Category, Order, OrderItem, OrderStatus, PaymentKind, Product, ProductVariant, Size};
use crate::payments::paid;

const SIZES: [Size; 4] = [Size::S, Size::M, Size::L, Size::XL];

#[laravel::query]
pub struct ProductFilters {
    q: Option<String>,
    category: Option<Category>,
    active: Option<String>,
}

#[laravel::query]
pub struct OrderFilters {
    status: Option<OrderStatus>,
    payment: Option<PaymentKind>,
    q: Option<String>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct ProductInput {
    #[validate(required, max_length(120))]
    name: String,
    slug: String,
    #[validate(required, one_of("helmets", "gear", "parts", "accessories", "maintenance"))]
    category: String,
    #[validate(required)]
    description: String,
    #[validate(required, min_value(1), max_value(10_000_000))]
    price_npr: i64,
    colorway: Option<String>,
    /// The form sends "1" or "0"; a missing value defaults to active.
    is_active: Option<String>,
    stock: Option<i64>,
    stock_s: Option<i64>,
    stock_m: Option<i64>,
    stock_l: Option<i64>,
    stock_xl: Option<i64>,
    image: Option<UploadedFile>,
}

#[derive(Serialize)]
pub struct ProductRow {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub category: Category,
    pub price_paisa: i64,
    pub stock: i64,
    pub variant_count: usize,
    pub is_active: bool,
    pub image_url: String,
}

#[derive(Serialize)]
pub struct VariantRow {
    pub size: String,
    pub stock: i64,
}

#[derive(Serialize)]
pub struct ProductFormProps {
    pub id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub category: String,
    pub description: String,
    pub price_npr: i64,
    pub colorway: Option<String>,
    pub is_active: bool,
    pub stock: i64,
    pub variants: Vec<VariantRow>,
    pub image_url: Option<String>,
}

#[derive(Serialize)]
pub struct OrderRow {
    pub id: i64,
    pub number: String,
    pub name: String,
    pub email: String,
    pub total_paisa: i64,
    pub status: OrderStatus,
    pub payment_method: PaymentKind,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct OrderItemRow {
    pub name: String,
    pub variant: Option<String>,
    pub quantity: i64,
    pub unit_price_paisa: i64,
}

#[derive(Serialize)]
pub struct OrderDetailProps {
    pub id: i64,
    pub number: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub delivery_method: String,
    pub payment_method: PaymentKind,
    pub status: OrderStatus,
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
    pub gateway_ref: Option<String>,
    pub paid_at: Option<String>,
    pub created_at: String,
    pub items: Vec<OrderItemRow>,
}

#[derive(Serialize)]
pub struct RecentOrder {
    pub id: i64,
    pub number: String,
    pub name: String,
    pub total_paisa: i64,
    pub status: OrderStatus,
    pub payment_method: PaymentKind,
}

#[derive(Serialize)]
pub struct DashboardProps {
    pub order_count: i64,
    pub revenue_paisa: i64,
    pub unpaid_cod: i64,
    pub recent: Vec<RecentOrder>,
}

fn category_names() -> Vec<&'static str> {
    vec!["helmets", "gear", "parts", "accessories", "maintenance"]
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

fn slugify(value: &str) -> String {
    let mut slug = String::new();

    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }

    slug.trim_matches('-').to_string()
}

fn product_row(product: &Product) -> ProductRow {
    let stock = if product.variants.is_empty() {
        product.stock
    } else {
        product.variants.iter().map(|variant| variant.stock).sum()
    };

    ProductRow {
        id: product.id,
        name: product.name.clone(),
        slug: product.slug.clone(),
        category: product.category,
        price_paisa: product.price_paisa,
        stock,
        variant_count: product.variants.len(),
        is_active: product.is_active,
        image_url: format!("/storage/{}", product.featured_image_path),
    }
}

fn order_row(order: &Order) -> OrderRow {
    OrderRow {
        id: order.id,
        number: order.number.clone(),
        name: order.name.clone(),
        email: order.email.clone(),
        total_paisa: order.total_paisa,
        status: order.status,
        payment_method: order.payment_method,
        created_at: order.created_at.to_string(),
    }
}

fn stock_for(input: &ProductInput, size: Size) -> Option<i64> {
    match size {
        Size::S => input.stock_s,
        Size::M => input.stock_m,
        Size::L => input.stock_l,
        Size::XL => input.stock_xl,
    }
    .map(|stock| stock.max(0))
}

async fn unique_slug(slug: &str, except: Option<i64>) -> laravel::Result<bool> {
    let mut query = Product::query().filter(Product::slug.eq(slug));

    if let Some(id) = except {
        query = query.filter(Product::id.ne(id));
    }

    Ok(query.count().await? == 0)
}

fn active_value(input: &ProductInput) -> bool {
    input
        .is_active
        .as_deref()
        .map(|value| value != "0" && value != "false")
        .unwrap_or(true)
}

async fn stored_image(input: &ProductInput, fallback: &str) -> laravel::Result<String> {
    match input.image.as_ref() {
        Some(image) => image.store("products").disk("public").await,
        None => Ok(fallback.to_string()),
    }
}

pub async fn dashboard() -> laravel::Result<Page> {
    let order_count = Order::query().count().await?;

    let paid_orders = Order::query()
        .filter(Order::status.is_in([OrderStatus::Paid, OrderStatus::Fulfilled]))
        .get()
        .await?;
    let revenue_paisa: i64 = paid_orders.iter().map(|order| order.total_paisa).sum();

    let unpaid_cod = Order::query()
        .filter(Order::payment_method.eq(PaymentKind::Cod))
        .filter(Order::status.eq(OrderStatus::Pending))
        .count()
        .await?;

    let recent = Order::query()
        .order_by(Order::created_at.desc())
        .limit(6)
        .get()
        .await?
        .iter()
        .map(|order| RecentOrder {
            id: order.id,
            number: order.number.clone(),
            name: order.name.clone(),
            total_paisa: order.total_paisa,
            status: order.status,
            payment_method: order.payment_method,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AdminDashboard",
        props! {
            order_count,
            revenue_paisa,
            unpaid_cod,
            recent,
        },
    ))
}

pub async fn products(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let mut query = Product::query().with(Product::variants);

    if let Some(search) = filters.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        query = query.filter(Product::name.like(format!("%{search}%")));
    }

    if let Some(category) = filters.category {
        query = query.filter(Product::category.eq(category));
    }

    match filters.active.as_deref() {
        Some("active") => query = query.filter(Product::is_active.eq(true)),
        Some("inactive") => query = query.filter(Product::is_active.eq(false)),
        _ => {}
    }

    let products = query
        .order_by(Product::created_at.desc())
        .get()
        .await?
        .iter()
        .map(product_row)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AdminProducts",
        props! {
            products,
            categories => category_names(),
            filters => ProductFiltersView {
                q: filters.q,
                category: filters.category.map(category_slug),
                active: filters.active,
            },
        },
    ))
}

#[derive(Serialize)]
struct ProductFiltersView {
    q: Option<String>,
    category: Option<String>,
    active: Option<String>,
}

pub async fn create_product() -> Page {
    inertia::render(
        "AdminProductForm",
        props! {
            product => empty_product_form(),
            categories => category_names(),
        },
    )
}

fn empty_product_form() -> ProductFormProps {
    ProductFormProps {
        id: None,
        name: String::new(),
        slug: String::new(),
        category: "gear".to_string(),
        description: String::new(),
        price_npr: 0,
        colorway: None,
        is_active: true,
        stock: 0,
        variants: Vec::new(),
        image_url: None,
    }
}

pub async fn store_product(session: Session, Valid(input): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let Some(category) = parse_category(&input.category) else {
        session.flash("admin_error", "Choose a valid category.");
        return Ok(Redirect::to("/admin/products/create"));
    };

    let slug = if input.slug.trim().is_empty() {
        slugify(&input.name)
    } else {
        slugify(&input.slug)
    };

    if slug.is_empty() || !unique_slug(&slug, None).await? {
        session.flash("admin_error", "That slug is already in use; choose another.");
        return Ok(Redirect::to("/admin/products/create"));
    }

    let image_path = stored_image(&input, "products/placeholder.jpg").await?;

    let product = create!(Product {
        name: input.name.trim(),
        slug: slug.as_str(),
        category,
        description: input.description.trim(),
        price_paisa: input.price_npr * 100,
        stock: input.stock.unwrap_or(0).max(0),
        colorway: input
            .colorway
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty()),
        featured_image_path: image_path.as_str(),
        is_active: active_value(&input),
    })
    .await?;

    if category == Category::Helmets {
        for size in SIZES {
            if let Some(stock) = stock_for(&input, size) {
                create!(ProductVariant {
                    product_id: product.id,
                    size,
                    stock,
                })
                .await?;
            }
        }
    }

    session.flash("admin_status", format!("{} was created.", product.name));

    Ok(Redirect::to("/admin/products"))
}

pub async fn edit_product(Params(id): Params<i64>) -> laravel::Result<Page> {
    let product = Product::query().with(Product::variants).find_or_fail(id).await?;

    let mut variants = product
        .variants
        .iter()
        .map(|variant| VariantRow {
            size: variant.size.to_string(),
            stock: variant.stock,
        })
        .collect::<Vec<_>>();
    variants.sort_by_key(|variant| variant.size.clone());

    let form = ProductFormProps {
        id: Some(product.id),
        name: product.name.clone(),
        slug: product.slug.clone(),
        category: category_slug(product.category),
        description: product.description.clone(),
        price_npr: product.price_paisa / 100,
        colorway: product.colorway.clone(),
        is_active: product.is_active,
        stock: product.stock,
        variants,
        image_url: Some(format!("/storage/{}", product.featured_image_path)),
    };

    Ok(inertia::render(
        "AdminProductForm",
        props! {
            product => form,
            categories => category_names(),
        },
    ))
}

pub async fn update_product(
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    let Some(category) = parse_category(&input.category) else {
        session.flash("admin_error", "Choose a valid category.");
        return Ok(Redirect::to(format!("/admin/products/{id}/edit")));
    };

    let mut product = Product::query().find_or_fail(id).await?;

    let slug = if input.slug.trim().is_empty() {
        slugify(&input.name)
    } else {
        slugify(&input.slug)
    };

    if slug.is_empty() || !unique_slug(&slug, Some(product.id)).await? {
        session.flash("admin_error", "That slug is already in use; choose another.");
        return Ok(Redirect::to(format!("/admin/products/{id}/edit")));
    }

    let image_path = stored_image(&input, &product.featured_image_path).await?;

    update!(product {
        name: input.name.trim(),
        slug: slug.as_str(),
        category,
        description: input.description.trim(),
        price_paisa: input.price_npr * 100,
        stock: input.stock.unwrap_or(product.stock).max(0),
        colorway: input
            .colorway
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty()),
        featured_image_path: image_path.as_str(),
        is_active: active_value(&input),
    })
    .await?;

    if category == Category::Helmets {
        for size in SIZES {
            let Some(stock) = stock_for(&input, size) else {
                continue;
            };

            let existing = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id))
                .filter(ProductVariant::size.eq(size))
                .first()
                .await?;

            match existing {
                Some(mut variant) => {
                    update!(variant { stock }).await?;
                }
                None => {
                    create!(ProductVariant {
                        product_id: product.id,
                        size,
                        stock,
                    })
                    .await?;
                }
            }
        }
    }

    session.flash("admin_status", format!("{} was updated.", product.name));

    Ok(Redirect::to("/admin/products"))
}

pub async fn toggle_product(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut product = Product::query().find_or_fail(id).await?;
    let is_active = !product.is_active;

    update!(product { is_active }).await?;

    session.flash(
        "admin_status",
        format!(
            "{} is now {}.",
            product.name,
            if is_active { "active" } else { "inactive" }
        ),
    );

    Ok(Redirect::to("/admin/products"))
}

pub async fn destroy_product(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let product = Product::query().find_or_fail(id).await?;

    Product::query().filter(Product::id.eq(product.id)).delete().await?;

    session.flash("admin_status", format!("{} was deleted.", product.name));

    Ok(Redirect::to("/admin/products"))
}

pub async fn orders(Query(filters): Query<OrderFilters>) -> laravel::Result<Page> {
    let mut query = Order::query();

    if let Some(status) = filters.status {
        query = query.filter(Order::status.eq(status));
    }

    if let Some(payment) = filters.payment {
        query = query.filter(Order::payment_method.eq(payment));
    }

    if let Some(search) = filters.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let pattern = format!("%{search}%");
        query = query.filter(
            Order::number.like(pattern.clone()) | Order::name.like(pattern.clone()) | Order::phone.like(pattern),
        );
    }

    let orders = query
        .order_by(Order::created_at.desc())
        .get()
        .await?
        .iter()
        .map(order_row)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AdminOrders",
        props! {
            orders,
            filters => OrderFiltersView {
                status: filters.status.map(status_slug),
                payment: filters.payment.map(|payment| payment.as_str().to_string()),
                q: filters.q,
            },
        },
    ))
}

#[derive(Serialize)]
struct OrderFiltersView {
    status: Option<String>,
    payment: Option<String>,
    q: Option<String>,
}

fn status_slug(status: OrderStatus) -> String {
    match status {
        OrderStatus::Pending => "pending",
        OrderStatus::AwaitingPayment => "awaiting_payment",
        OrderStatus::Paid => "paid",
        OrderStatus::Fulfilled => "fulfilled",
        OrderStatus::Cancelled => "cancelled",
    }
    .to_string()
}

pub async fn order(Params(id): Params<i64>) -> laravel::Result<Page> {
    let order = Order::query().find_or_fail(id).await?;
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?
        .iter()
        .map(|item| OrderItemRow {
            name: item.product_name.clone(),
            variant: item.variant_label.clone(),
            quantity: item.quantity,
            unit_price_paisa: item.unit_price_paisa,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AdminOrderDetail",
        props! {
            order => OrderDetailProps {
                id: order.id,
                number: order.number.clone(),
                name: order.name.clone(),
                email: order.email.clone(),
                phone: order.phone.clone(),
                address: format!(
                    "{}, {}, {}{}",
                    order.address_line,
                    order.city,
                    order.zone,
                    order.postal_code.as_ref().map(|code| format!(" {code}")).unwrap_or_default()
                ),
                delivery_method: order.delivery_method.as_str().to_string(),
                payment_method: order.payment_method,
                status: order.status,
                subtotal_paisa: order.subtotal_paisa,
                shipping_paisa: order.shipping_paisa,
                total_paisa: order.total_paisa,
                gateway_ref: order.gateway_ref.clone(),
                paid_at: order.paid_at.map(|paid_at| paid_at.to_string()),
                created_at: order.created_at.to_string(),
                items,
            },
        },
    ))
}

/// COD collection reuses stage 06's paid transition; it has no copy of the
/// status/stock/mail work.
pub async fn collect_cod(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let order = Order::query().find_or_fail(id).await?;

    if order.payment_method != PaymentKind::Cod {
        session.flash("admin_error", "Only cash-on-delivery orders are collected this way.");
        return Ok(Redirect::to(format!("/admin/orders/{id}")));
    }

    match paid::mark_paid(order.id, None).await {
        Ok(paid) if paid.already_paid => session.flash("admin_status", "This order was already paid; nothing changed."),
        Ok(_) => session.flash("admin_status", "Cash recorded. The order is paid."),
        Err(error) => session.flash("admin_error", format!("Could not mark the order paid: {error}")),
    }

    Ok(Redirect::to(format!("/admin/orders/{id}")))
}

pub async fn fulfill_order(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut order = Order::query().find_or_fail(id).await?;

    if order.status != OrderStatus::Paid {
        session.flash("admin_error", "Only a paid order can be marked fulfilled.");
        return Ok(Redirect::to(format!("/admin/orders/{id}")));
    }

    update!(order {
        status: OrderStatus::Fulfilled
    })
    .await?;
    session.flash("admin_status", "Order marked fulfilled.");

    Ok(Redirect::to(format!("/admin/orders/{id}")))
}

pub async fn cancel_order(Params(id): Params<i64>, session: Session) -> laravel::Result<Redirect> {
    let mut order = Order::query().find_or_fail(id).await?;

    if !matches!(order.status, OrderStatus::Pending | OrderStatus::AwaitingPayment) {
        session.flash(
            "admin_error",
            "Only an unpaid order can be cancelled. Paid orders are refunded through the gateway dashboard.",
        );
        return Ok(Redirect::to(format!("/admin/orders/{id}")));
    }

    update!(order {
        status: OrderStatus::Cancelled
    })
    .await?;
    session.flash(
        "admin_status",
        "Order cancelled. Stock is not restocked in v1; adjust it on the product page.",
    );

    Ok(Redirect::to(format!("/admin/orders/{id}")))
}
