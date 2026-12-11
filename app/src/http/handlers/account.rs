//! Customer account pages. Every handler takes `Authenticated<User>` and every
//! query filters by `user_id`, so one customer can never read another's rows.
//! Stage 14 (D15): the routes sit behind `RequireCustomer`, so an admin
//! never reaches these handlers — admins are staff, not shoppers.

use laravel::OrAbort;
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use serde::{Deserialize, Serialize};

use crate::cart::{self, CartLine};
use crate::models::{
    Address, Order, OrderItem, OrderStatus, PaymentMethod, PaymentMethodKind, Product, ProductVariant, SavedVehicle,
    Size, User, Wishlist,
};

#[laravel::query]
pub struct OrderHistoryFilters {
    status: Option<OrderStatus>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct ProfileInput {
    #[validate(required, max_length(120))]
    name: String,
    phone: Option<String>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct AddressInput {
    #[validate(required, max_length(40))]
    label: String,
    #[validate(required, max_length(120))]
    recipient: String,
    #[validate(required, min_length(7))]
    phone: String,
    #[validate(required)]
    address_line: String,
    #[validate(required)]
    city: String,
    #[validate(required)]
    zone: String,
    postal_code: Option<String>,
    is_default: Option<String>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct VehicleInput {
    #[validate(required, max_length(80))]
    make_model: String,
    year: Option<i32>,
    notes: Option<String>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct PaymentMethodInput {
    #[validate(required, one_of("esewa", "khalti", "card"))]
    kind: String,
    #[validate(required, max_length(80))]
    label: String,
    masked_ref: Option<String>,
    is_default: Option<String>,
}

#[derive(Serialize)]
pub struct ProfileView {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub member_since: String,
}

#[derive(Serialize)]
pub struct VehicleView {
    pub id: i64,
    pub make_model: String,
    pub year: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize)]
pub struct OrderSummary {
    pub id: i64,
    pub number: String,
    pub created_at: String,
    pub status: OrderStatus,
    pub payment_method: crate::models::PaymentKind,
    pub total_paisa: i64,
    pub summary: String,
}

#[derive(Serialize)]
pub struct AddressView {
    pub id: i64,
    pub label: String,
    pub recipient: String,
    pub phone: String,
    pub address_line: String,
    pub city: String,
    pub zone: String,
    pub postal_code: Option<String>,
    pub is_default: bool,
}

#[derive(Serialize)]
pub struct PaymentMethodView {
    pub id: i64,
    pub kind: String,
    pub kind_label: &'static str,
    pub label: String,
    pub masked_ref: Option<String>,
    pub is_default: bool,
}

#[derive(Serialize)]
pub struct WishlistView {
    pub product_id: i64,
    pub name: String,
    pub slug: String,
    pub image_url: String,
    pub price_paisa: i64,
    pub available: bool,
}

#[derive(Serialize)]
pub struct AccountOrderItem {
    pub name: String,
    pub variant: Option<String>,
    pub quantity: i64,
    pub unit_price_paisa: i64,
}

#[derive(Serialize)]
pub struct AccountOrderDetail {
    pub number: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub delivery_method: String,
    pub payment_method: crate::models::PaymentKind,
    pub status: OrderStatus,
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
    pub paid_at: Option<String>,
    pub created_at: String,
    pub items: Vec<AccountOrderItem>,
}

fn profile(user: &User) -> ProfileView {
    ProfileView {
        name: user.name.clone(),
        email: user.email.clone(),
        phone: user.phone.clone(),
        member_since: user.created_at.to_string(),
    }
}

fn vehicle_view(vehicle: &SavedVehicle) -> VehicleView {
    VehicleView {
        id: vehicle.id,
        make_model: vehicle.make_model.clone(),
        year: vehicle.year,
        notes: vehicle.notes.clone(),
    }
}

fn order_summary(order: &Order) -> OrderSummary {
    let first = order.items.first().map(|item| item.product_name.clone());
    let extra = order.items.len().saturating_sub(1);

    let summary = match first {
        Some(name) if extra > 0 => format!("{name} + {extra} more"),
        Some(name) => name,
        None => "No items".to_string(),
    };

    OrderSummary {
        id: order.id,
        number: order.number.clone(),
        created_at: order.created_at.to_string(),
        status: order.status,
        payment_method: order.payment_method,
        total_paisa: order.total_paisa,
        summary,
    }
}

fn address_view(address: &Address) -> AddressView {
    AddressView {
        id: address.id,
        label: address.label.clone(),
        recipient: address.recipient.clone(),
        phone: address.phone.clone(),
        address_line: address.address_line.clone(),
        city: address.city.clone(),
        zone: address.zone.clone(),
        postal_code: address.postal_code.clone(),
        is_default: address.is_default,
    }
}

fn payment_view(method: &PaymentMethod) -> PaymentMethodView {
    PaymentMethodView {
        id: method.id,
        kind: method.kind.as_str().to_string(),
        kind_label: method.kind.label(),
        label: method.label.clone(),
        masked_ref: method.masked_ref.clone(),
        is_default: method.is_default,
    }
}

fn checked(value: Option<&str>) -> bool {
    matches!(value, Some("1") | Some("on") | Some("true"))
}

async fn load_vehicles(user_id: i64) -> laravel::Result<Vec<SavedVehicle>> {
    SavedVehicle::query()
        .filter(SavedVehicle::user_id.eq(user_id))
        .order_by(SavedVehicle::created_at)
        .get()
        .await
}

pub async fn overview(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let vehicles = load_vehicles(user.id)
        .await?
        .iter()
        .map(vehicle_view)
        .collect::<Vec<_>>();

    let recent = Order::query()
        .with(Order::items)
        .filter(Order::user_id.eq(user.id))
        .order_by(Order::created_at.desc())
        .limit(4)
        .get()
        .await?
        .iter()
        .map(order_summary)
        .collect::<Vec<_>>();

    let wishlist_count = Wishlist::query().filter(Wishlist::user_id.eq(user.id)).count().await?;

    Ok(inertia::render(
        "AccountOverview",
        props! {
            profile => profile(&user),
            vehicles,
            recent,
            wishlist_count,
            account_status => session.get::<String>("account_status"),
            account_error => session.get::<String>("account_error"),
        },
    ))
}

/// Update the display name and phone. Email is the login identity and is not
/// editable here.
pub async fn update_profile(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<ProfileInput>,
) -> laravel::Result<Redirect> {
    let mut user = User::query().find_or_fail(user.id).await?;

    update!(user {
        name: input.name.trim(),
        phone: input.phone.as_deref().map(str::trim).filter(|value| !value.is_empty()),
    })
    .await?;

    session.flash("account_status", "Profile updated.");

    Ok(Redirect::to("/account"))
}

async fn clear_default_addresses(user_id: i64) -> laravel::Result<()> {
    let defaults = Address::query()
        .filter(Address::user_id.eq(user_id))
        .filter(Address::is_default.eq(true))
        .get()
        .await?;

    for mut address in defaults {
        update!(address { is_default: false }).await?;
    }

    Ok(())
}

pub async fn addresses(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let addresses = Address::query()
        .filter(Address::user_id.eq(user.id))
        .order_by(Address::created_at)
        .get()
        .await?
        .iter()
        .map(address_view)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AccountAddresses",
        props! {
            addresses,
            zones => crate::checkout::zones(),
        },
    ))
}

pub async fn store_address(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<AddressInput>,
) -> laravel::Result<Redirect> {
    let first = Address::query().filter(Address::user_id.eq(user.id)).count().await? == 0;
    let wants_default = checked(input.is_default.as_deref());
    let is_default = first || wants_default;

    laravel::db::transaction(async |_tx| {
        if is_default {
            clear_default_addresses(user.id).await?;
        }

        if first && Address::query().filter(Address::user_id.eq(user.id)).count().await? > 0 {
            return Err(laravel::Error::msg("address changed while saving"));
        }

        create!(Address {
            user_id: user.id,
            label: input.label.trim(),
            recipient: input.recipient.trim(),
            phone: input.phone.trim(),
            address_line: input.address_line.trim(),
            city: input.city.trim(),
            zone: input.zone.trim(),
            postal_code: input
                .postal_code
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
            is_default,
        })
        .await?;

        Ok(())
    })
    .await?;

    session.flash("account_status", "Address saved.");

    Ok(Redirect::to("/account/addresses"))
}

pub async fn update_address(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<AddressInput>,
) -> laravel::Result<Redirect> {
    let mut address = Address::query()
        .filter(Address::id.eq(id))
        .filter(Address::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    let is_default = checked(input.is_default.as_deref());

    laravel::db::transaction(async |_tx| {
        if is_default {
            clear_default_addresses(user.id).await?;
        }

        update!(address {
            label: input.label.trim(),
            recipient: input.recipient.trim(),
            phone: input.phone.trim(),
            address_line: input.address_line.trim(),
            city: input.city.trim(),
            zone: input.zone.trim(),
            postal_code: input
                .postal_code
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
            is_default,
        })
        .await?;

        Ok(())
    })
    .await?;

    session.flash("account_status", "Address updated.");

    Ok(Redirect::to("/account/addresses"))
}

pub async fn delete_address(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let address = Address::query()
        .filter(Address::id.eq(id))
        .filter(Address::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    laravel::db::transaction(async |_tx| {
        let was_default = address.is_default;

        Address::query()
            .filter(Address::id.eq(address.id))
            .filter(Address::user_id.eq(user.id))
            .delete()
            .await?;

        if was_default {
            let next = Address::query()
                .filter(Address::user_id.eq(user.id))
                .order_by(Address::created_at)
                .first()
                .await?;

            if let Some(mut next) = next {
                update!(next { is_default: true }).await?;
            }
        }

        Ok(())
    })
    .await?;

    session.flash("account_status", "Address removed.");

    Ok(Redirect::to("/account/addresses"))
}

pub async fn default_address(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let address = Address::query()
        .filter(Address::id.eq(id))
        .filter(Address::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    laravel::db::transaction(async |_tx| {
        clear_default_addresses(user.id).await?;

        let mut address = Address::query().find_or_fail(address.id).await?;
        update!(address { is_default: true }).await?;

        Ok(())
    })
    .await?;

    session.flash("account_status", "Default address updated.");

    Ok(Redirect::to("/account/addresses"))
}

pub async fn payments(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let methods = PaymentMethod::query()
        .filter(PaymentMethod::user_id.eq(user.id))
        .order_by(PaymentMethod::created_at)
        .get()
        .await?
        .iter()
        .map(payment_view)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AccountPayments",
        props! {
            methods,
            kinds => ["esewa", "khalti", "card"],
            account_status => session.get::<String>("account_status"),
            account_error => session.get::<String>("account_error"),
        },
    ))
}

fn mask_card(reference: &str) -> Option<String> {
    let digits = reference.chars().filter(char::is_ascii_digit).collect::<String>();

    let last_four = digits.get(digits.len().saturating_sub(4)..)?;

    (last_four.len() == 4).then(|| format!("•••• {last_four}"))
}

pub async fn store_payment(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<PaymentMethodInput>,
) -> laravel::Result<Redirect> {
    let Some(kind) = (match input.kind.as_str() {
        "esewa" => Some(PaymentMethodKind::Esewa),
        "khalti" => Some(PaymentMethodKind::Khalti),
        "card" => Some(PaymentMethodKind::Card),
        _ => None,
    }) else {
        session.flash("account_error", "Choose a valid payment method kind.");
        return Ok(Redirect::to("/account/payments"));
    };

    let reference = input
        .masked_ref
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let masked_ref = match kind {
        PaymentMethodKind::Card => {
            let Some(masked) = reference.and_then(mask_card) else {
                session.flash(
                    "account_error",
                    "A card label needs the last four digits; no card number is stored.",
                );
                return Ok(Redirect::to("/account/payments"));
            };
            Some(masked)
        }
        _ => reference.map(str::to_string),
    };

    let first = PaymentMethod::query()
        .filter(PaymentMethod::user_id.eq(user.id))
        .count()
        .await?
        == 0;
    let is_default = first || checked(input.is_default.as_deref());

    if is_default {
        let defaults = PaymentMethod::query()
            .filter(PaymentMethod::user_id.eq(user.id))
            .filter(PaymentMethod::is_default.eq(true))
            .get()
            .await?;

        for mut method in defaults {
            update!(method { is_default: false }).await?;
        }
    }

    create!(PaymentMethod {
        user_id: user.id,
        kind,
        label: input.label.trim(),
        masked_ref: masked_ref.as_deref(),
        is_default,
    })
    .await?;

    session.flash(
        "account_status",
        "Payment method saved as a label; no card details are stored.",
    );

    Ok(Redirect::to("/account/payments"))
}

pub async fn delete_payment(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let method = PaymentMethod::query()
        .filter(PaymentMethod::id.eq(id))
        .filter(PaymentMethod::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    PaymentMethod::query()
        .filter(PaymentMethod::id.eq(method.id))
        .filter(PaymentMethod::user_id.eq(user.id))
        .delete()
        .await?;

    session.flash("account_status", "Payment method removed.");

    Ok(Redirect::to("/account/payments"))
}

pub async fn default_payment(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let method = PaymentMethod::query()
        .filter(PaymentMethod::id.eq(id))
        .filter(PaymentMethod::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    let all = PaymentMethod::query()
        .filter(PaymentMethod::user_id.eq(user.id))
        .get()
        .await?;

    for mut saved in all {
        let should = saved.id == method.id;
        if saved.is_default != should {
            update!(saved { is_default: should }).await?;
        }
    }

    session.flash("account_status", "Default payment method updated.");

    Ok(Redirect::to("/account/payments"))
}

pub async fn store_vehicle(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<VehicleInput>,
) -> laravel::Result<Redirect> {
    create!(SavedVehicle {
        user_id: user.id,
        make_model: input.make_model.trim(),
        year: input.year.filter(|year| (1900..=2100).contains(year)),
        notes: input.notes.as_deref().map(str::trim).filter(|value| !value.is_empty()),
    })
    .await?;

    session.flash("account_status", "Motorcycle saved.");

    Ok(Redirect::to("/account"))
}

pub async fn update_vehicle(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
    Valid(input): Valid<VehicleInput>,
) -> laravel::Result<Redirect> {
    let mut vehicle = SavedVehicle::query()
        .filter(SavedVehicle::id.eq(id))
        .filter(SavedVehicle::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    update!(vehicle {
        make_model: input.make_model.trim(),
        year: input.year.filter(|year| (1900..=2100).contains(year)),
        notes: input.notes.as_deref().map(str::trim).filter(|value| !value.is_empty()),
    })
    .await?;

    session.flash("account_status", "Motorcycle updated.");

    Ok(Redirect::to("/account"))
}

pub async fn delete_vehicle(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let vehicle = SavedVehicle::query()
        .filter(SavedVehicle::id.eq(id))
        .filter(SavedVehicle::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    SavedVehicle::query()
        .filter(SavedVehicle::id.eq(vehicle.id))
        .filter(SavedVehicle::user_id.eq(user.id))
        .delete()
        .await?;

    session.flash("account_status", "Motorcycle removed.");

    Ok(Redirect::to("/account"))
}

fn wishlist_view(product: &Product, available: bool) -> WishlistView {
    WishlistView {
        product_id: product.id,
        name: product.name.clone(),
        slug: product.slug.clone(),
        image_url: format!("/storage/{}", product.featured_image_path),
        price_paisa: product.price_paisa,
        available,
    }
}

pub async fn wishlist(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let rows = Wishlist::query()
        .with(Wishlist::product)
        .filter(Wishlist::user_id.eq(user.id))
        .order_by(Wishlist::created_at.desc())
        .get()
        .await?;

    // The wishlist relation eager-loads products without their variants, so
    // availability is resolved from a separate variant-stock lookup rather
    // than touching the unloaded `variants` relation.
    let product_ids: Vec<i64> = rows.iter().map(|row| row.product.id).collect();
    let variants = if product_ids.is_empty() {
        Vec::new()
    } else {
        ProductVariant::query()
            .filter(ProductVariant::product_id.is_in(product_ids.clone()))
            .get()
            .await?
    };
    let mut in_stock_by_product: std::collections::HashMap<i64, bool> = std::collections::HashMap::new();
    for variant in &variants {
        let entry = in_stock_by_product.entry(variant.product_id).or_insert(false);
        *entry = *entry || variant.stock > 0;
    }

    let items = rows
        .iter()
        .filter(|row| row.product.is_active)
        .map(|row| {
            let available = in_stock_by_product
                .get(&row.product.id)
                .copied()
                .unwrap_or(row.product.stock > 0);
            wishlist_view(&row.product, available)
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AccountWishlist",
        props! {
            items,
            account_status => session.get::<String>("account_status"),
            account_error => session.get::<String>("account_error"),
        },
    ))
}

/// The product-page wishlist heart. Signed in, it toggles as below;
/// a guest has no wishlist to toggle, so they are sent to sign in (the
/// framework remembers this page as the intended URL). An admin is
/// staff, not a shopper (stage 14, D15): the toggle bounces back with a
/// message and no row is written. This entry point only branches.
pub async fn toggle_wishlist_guest_entry(
    Params(product_id): Params<i64>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = request.user::<User>().await? else {
        return Ok(Redirect::to("/login").into_response());
    };

    if user.is_admin {
        session.flash("account_error", "Admin accounts cannot use the wishlist.");
        return Ok(Redirect::back().into_response());
    }

    Ok(toggle_wishlist(Authenticated(user), Params(product_id), session)
        .await?
        .into_response())
}

/// Add or toggle a wishlist row from a product page.
pub async fn toggle_wishlist(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let product = Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::is_active.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    let existing = Wishlist::query()
        .filter(Wishlist::user_id.eq(user.id))
        .filter(Wishlist::product_id.eq(product.id))
        .first()
        .await?;

    match existing {
        Some(row) => {
            Wishlist::query().filter(Wishlist::id.eq(row.id)).delete().await?;
            session.flash("account_status", "Removed from wishlist.");
        }
        None => {
            create!(Wishlist {
                user_id: user.id,
                product_id: product.id,
            })
            .await?;
            session.flash("account_status", "Saved to wishlist.");
        }
    }

    Ok(Redirect::back())
}

pub async fn remove_wishlist(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    Wishlist::query()
        .filter(Wishlist::user_id.eq(user.id))
        .filter(Wishlist::product_id.eq(product_id))
        .delete()
        .await?;

    session.flash("account_status", "Removed from wishlist.");

    Ok(Redirect::to("/account/wishlist"))
}

/// Add one unit to the cart and remove the wishlist row. A helmet is added in
/// the first size with stock (M preferred) because the wishlist stores no size.
fn pick_variant(variants: &[ProductVariant]) -> Option<&ProductVariant> {
    [Size::M, Size::L, Size::S, Size::XL].iter().find_map(|size| {
        variants
            .iter()
            .find(|variant| variant.size == *size && variant.stock > 0)
    })
}

pub async fn move_wishlist(
    Authenticated(user): Authenticated<User>,
    Params(product_id): Params<i64>,
    session: Session,
) -> laravel::Result<Redirect> {
    let product = Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::is_active.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .get()
        .await?;

    let variant = if variants.is_empty() {
        None
    } else {
        match pick_variant(&variants) {
            Some(variant) => Some(variant),
            None => {
                session.flash("account_error", "That item is out of stock in every size.");
                return Ok(Redirect::to("/account/wishlist"));
            }
        }
    };

    let available = variant.map_or(product.stock, |variant| variant.stock);
    let variant_id = variant.map(|variant| variant.id);

    let principal = cart::Principal::Member(user.id);
    let mut lines = cart::read_for(&principal, &session).await?;
    let existing = lines
        .iter()
        .position(|line| line.product_id == product.id && line.variant_id == variant_id);
    let requested = existing
        .and_then(|index| lines.get(index))
        .map_or(1, |line| line.quantity + 1);

    if requested > available {
        session.flash("account_error", "That item is out of stock in every size.");
        return Ok(Redirect::to("/account/wishlist"));
    }

    match existing {
        Some(index) => lines[index].quantity = requested,
        None => lines.push(CartLine {
            product_id: product.id,
            variant_id,
            quantity: 1,
        }),
    }

    cart::write_for(&principal, &session, &lines).await?;

    Wishlist::query()
        .filter(Wishlist::user_id.eq(user.id))
        .filter(Wishlist::product_id.eq(product.id))
        .delete()
        .await?;

    session.flash("account_status", "Moved to cart.");

    Ok(Redirect::to("/cart"))
}

pub async fn orders(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderHistoryFilters>,
) -> laravel::Result<Page> {
    let mut query = Order::query().with(Order::items).filter(Order::user_id.eq(user.id));

    if let Some(status) = filters.status {
        query = query.filter(Order::status.eq(status));
    }

    let orders = query
        .order_by(Order::created_at.desc())
        .get()
        .await?
        .iter()
        .map(order_summary)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "AccountOrders",
        props! {
            orders,
            filter => filters.status.map(status_slug),
        },
    ))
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

/// Detail by order number, scoped to the signed-in user. Another user's number
/// is a 404, not a 403, so the order's existence is not disclosed.
pub async fn order(Authenticated(user): Authenticated<User>, Params(number): Params<String>) -> laravel::Result<Page> {
    let order = Order::query()
        .filter(Order::number.eq(number.as_str()))
        .filter(Order::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    let raw_items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;

    let detail = AccountOrderDetail {
        number: order.number.clone(),
        name: order.name.clone(),
        email: order.email.clone(),
        phone: order.phone.clone(),
        address: format!(
            "{}, {}, {}{}",
            order.address_line,
            order.city,
            order.zone,
            order
                .postal_code
                .as_ref()
                .map(|code| format!(" {code}"))
                .unwrap_or_default()
        ),
        delivery_method: order.delivery_method.as_str().to_string(),
        payment_method: order.payment_method,
        status: order.status,
        subtotal_paisa: order.subtotal_paisa,
        shipping_paisa: order.shipping_paisa,
        total_paisa: order.total_paisa,
        paid_at: order.paid_at.map(|paid_at| paid_at.to_string()),
        created_at: order.created_at.to_string(),
        items: raw_items
            .iter()
            .map(|item| AccountOrderItem {
                name: item.product_name.clone(),
                variant: item.variant_label.clone(),
                quantity: item.quantity,
                unit_price_paisa: item.unit_price_paisa,
            })
            .collect(),
    };

    Ok(inertia::render("AccountOrderDetail", props! { order => detail }))
}
