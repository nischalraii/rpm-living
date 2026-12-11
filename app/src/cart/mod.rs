//! The cart: `(product_id, variant_id, quantity)`, re-resolved against the
//! database on every render. Prices and stock are never trusted from the
//! client, and totals come from the stage 02 function.
//!
//! Stage 10 makes the cart principal-aware: a guest keeps the stage 04
//! session cart, while a signed-in member's cart lives in `carts` /
//! `cart_lines` and survives logout. Stage 14 (D15): an admin is staff,
//! not a shopper — `from_request` never resolves an admin to a member
//! cart, so even a caller that bypasses the route guards sees an empty
//! guest cart for them (and cart writes for admins are refused at the
//! route by `RejectAdminBuyer`). One line per product+variant is
//! enforced in code inside the write/merge transactions: SQLite treats
//! NULL variants as distinct in a unique index, so a
//! `(cart_id, product_id, variant_id)` unique constraint alone would not
//! dedupe variant-less lines.

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Cart as CartModel, CartLine as CartLineModel, DeliveryMethod, Product, ProductVariant, User};
use crate::orders::totals::{self, OrderLine};

pub const SESSION_KEY: &str = "cart";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CartLine {
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub quantity: i64,
}

/// Who is asking for a cart. Guests read and write the session; members
/// read and write their persistent account cart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Principal {
    Guest,
    Member(i64),
}

impl Principal {
    pub async fn from_request(request: &Request) -> laravel::Result<Self> {
        Ok(match request.user::<User>().await? {
            Some(user) if !user.is_admin => Principal::Member(user.id),
            // Guests — and admins, who have no member cart (stage 14).
            _ => Principal::Guest,
        })
    }

    pub fn user_id(&self) -> Option<i64> {
        match self {
            Principal::Guest => None,
            Principal::Member(id) => Some(*id),
        }
    }
}

/// A line as the cart screen shows it, priced from the database.
#[derive(Serialize)]
pub struct CartLineView {
    /// Position in the resolved list; the line's identity in cart routes.
    pub index: usize,
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub size: Option<String>,
    pub image_url: String,
    pub unit_price_paisa: i64,
    pub quantity: i64,
    /// Available stock for this line (variant stock when a size is chosen).
    pub stock: i64,
    pub line_total_paisa: i64,
}

#[derive(Serialize)]
pub struct CartView {
    pub lines: Vec<CartLineView>,
    pub item_count: i64,
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
    /// Lines removed or adjusted, explained in words for the customer.
    pub notices: Vec<String>,
}

pub fn read(session: &Session) -> Vec<CartLine> {
    session.get(SESSION_KEY).unwrap_or_default()
}

pub fn write(session: &Session, lines: &[CartLine]) {
    session.put(SESSION_KEY, lines.to_vec());
}

pub fn item_count(session: &Session) -> i64 {
    read(session).iter().map(|line| line.quantity).sum()
}

/// The member's cart row, created on first use. One cart per user.
async fn ensure_cart(user_id: i64) -> laravel::Result<CartModel> {
    CartModel::first_or_create(CartModel::user_id.eq(user_id), create!(CartModel { user_id })).await
}

/// The member's stored lines as DTOs, in insertion order.
async fn db_lines(user_id: i64) -> laravel::Result<Vec<CartLine>> {
    let Some(cart) = CartModel::query()
        .filter(CartModel::user_id.eq(user_id))
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };

    let rows = CartLineModel::query()
        .filter(CartLineModel::cart_id.eq(cart.id))
        .order_by(CartLineModel::id)
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .map(|row| CartLine {
            product_id: row.product_id,
            variant_id: row.variant_id,
            quantity: row.quantity,
        })
        .collect())
}

/// The raw lines for a principal: session for a guest, database for a member.
pub async fn read_for(principal: &Principal, session: &Session) -> laravel::Result<Vec<CartLine>> {
    match principal {
        Principal::Guest => Ok(read(session)),
        Principal::Member(user_id) => db_lines(*user_id).await,
    }
}

/// Replace a principal's whole cart. Member writes run in one transaction
/// and dedupe by product+variant in code (see the module note): duplicate
/// keys in `lines` are summed, lines with quantity under one are skipped.
pub async fn write_for(principal: &Principal, session: &Session, lines: &[CartLine]) -> laravel::Result<()> {
    match principal {
        Principal::Guest => {
            write(session, lines);
            Ok(())
        }
        Principal::Member(user_id) => {
            let cart = ensure_cart(*user_id).await?;
            let cart_id = cart.id;
            let mut merged: Vec<CartLine> = Vec::new();

            for line in lines.iter().filter(|line| line.quantity >= 1) {
                match merged
                    .iter_mut()
                    .find(|existing| existing.product_id == line.product_id && existing.variant_id == line.variant_id)
                {
                    Some(existing) => existing.quantity += line.quantity,
                    None => merged.push(*line),
                }
            }

            laravel::db::transaction(async move |_tx| {
                CartLineModel::query()
                    .filter(CartLineModel::cart_id.eq(cart_id))
                    .delete()
                    .await?;

                for line in &merged {
                    create!(CartLineModel {
                        cart_id,
                        product_id: line.product_id,
                        variant_id: line.variant_id,
                        quantity: line.quantity,
                    })
                    .await?;
                }

                Ok(())
            })
            .await
        }
    }
}

/// Item count for the shared header prop: the member's database cart when
/// signed in, the session cart for a guest. An admin always counts as
/// zero (stage 14): staff have no cart to count, even a stale one.
pub async fn count_for(user: Option<&User>, session: Option<&Session>) -> laravel::Result<i64> {
    match user {
        Some(user) if !user.is_admin => Ok(db_lines(user.id).await?.iter().map(|line| line.quantity).sum()),
        _ => Ok(session.map_or(0, item_count)),
    }
}

/// What a guest-cart merge did, for the flash summary on the cart page.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MergeReport {
    /// Units actually added to the account cart.
    pub added_units: i64,
    /// Lines whose merged quantity was capped at available stock.
    pub adjusted_lines: usize,
    /// Guest lines dropped because the product is gone, inactive, or out
    /// of stock.
    pub dropped_lines: usize,
}

impl MergeReport {
    pub fn is_empty(&self) -> bool {
        self.added_units == 0 && self.adjusted_lines == 0 && self.dropped_lines == 0
    }

    /// One sentence the customer reads after logging in, or `None` when
    /// the guest cart was empty.
    pub fn message(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }

        fn plural(count: usize, one: &str, many: &str) -> String {
            if count == 1 {
                format!("{count} {one}")
            } else {
                format!("{count} {many}")
            }
        }

        let mut parts: Vec<String> = Vec::new();

        if self.added_units > 0 {
            parts.push(format!(
                "{} from your cart {} added to your account cart.",
                plural(self.added_units as usize, "item", "items"),
                if self.added_units == 1 { "was" } else { "were" }
            ));
        }

        if self.adjusted_lines > 0 {
            parts.push(format!(
                "{} adjusted down to the available stock.",
                plural(self.adjusted_lines, "line was", "lines were")
            ));
        }

        if self.dropped_lines > 0 {
            parts.push(format!(
                "{} unavailable and removed.",
                plural(self.dropped_lines, "line was", "lines were")
            ));
        }

        Some(parts.join(" "))
    }
}

/// Merge guest lines into a member's account cart at login/registration:
/// same product+variant sums, capped at current stock; inactive, missing,
/// or out-of-stock lines are dropped. One line per key is enforced here in
/// code inside the transaction. The caller clears the session cart after.
pub async fn merge_guest_cart(user_id: i64, guest_lines: &[CartLine]) -> laravel::Result<MergeReport> {
    if guest_lines.is_empty() {
        return Ok(MergeReport::default());
    }

    // Sum duplicate keys in the guest cart itself first, keeping order.
    let mut deduped: Vec<CartLine> = Vec::new();
    for line in guest_lines.iter().filter(|line| line.quantity >= 1) {
        match deduped
            .iter_mut()
            .find(|existing| existing.product_id == line.product_id && existing.variant_id == line.variant_id)
        {
            Some(existing) => existing.quantity += line.quantity,
            None => deduped.push(*line),
        }
    }

    let cart = ensure_cart(user_id).await?;
    let cart_id = cart.id;

    laravel::db::transaction(async move |_tx| {
        let rows = CartLineModel::query()
            .filter(CartLineModel::cart_id.eq(cart_id))
            .get()
            .await?;

        let mut existing_rows: HashMap<(i64, Option<i64>), CartLineModel> = rows
            .into_iter()
            .map(|row| ((row.product_id, row.variant_id), row))
            .collect();

        let mut report = MergeReport::default();

        for line in &deduped {
            let stock = available_stock(line.product_id, line.variant_id).await?;

            let Some(stock) = stock.filter(|stock| *stock > 0) else {
                report.dropped_lines += 1;
                continue;
            };

            let key = (line.product_id, line.variant_id);
            let existing_quantity = existing_rows.get(&key).map_or(0, |row| row.quantity);
            let requested = existing_quantity + line.quantity;
            let applied = requested.min(stock);

            if applied < requested {
                report.adjusted_lines += 1;
            }

            report.added_units += (applied - existing_quantity).max(0);

            match existing_rows.remove(&key) {
                Some(mut row) => {
                    if applied == 0 {
                        row.delete().await?;
                    } else if row.quantity != applied {
                        update!(row { quantity: applied }).await?;
                    }
                }
                None => {
                    if applied > 0 {
                        create!(CartLineModel {
                            cart_id,
                            product_id: line.product_id,
                            variant_id: line.variant_id,
                            quantity: applied,
                        })
                        .await?;
                    }
                }
            }
        }

        Ok(report)
    })
    .await
}

/// Drops lines whose product vanished or went inactive, and reports why.
/// Returns the view plus the lines worth keeping, in the same order, so a
/// handler can map a view index back to its cart identity.
pub async fn resolve(raw: &[CartLine]) -> laravel::Result<(CartView, Vec<CartLine>)> {
    let mut notices = Vec::new();
    let mut kept = Vec::new();

    if raw.is_empty() {
        let view = CartView {
            lines: Vec::new(),
            item_count: 0,
            subtotal_paisa: 0,
            shipping_paisa: 0,
            total_paisa: 0,
            notices,
        };

        return Ok((view, kept));
    }

    let product_ids = raw.iter().map(|line| line.product_id).collect::<Vec<_>>();

    let products = Product::query()
        .filter(Product::id.is_in(&product_ids))
        .get()
        .await?
        .into_iter()
        .map(|product| (product.id, product))
        .collect::<HashMap<_, _>>();

    let variants = ProductVariant::query()
        .filter(ProductVariant::product_id.is_in(&product_ids))
        .get()
        .await?
        .into_iter()
        .map(|variant| (variant.id, variant))
        .collect::<HashMap<_, _>>();

    let mut lines = Vec::new();

    for line in raw {
        let Some(product) = products.get(&line.product_id) else {
            notices.push("An item in your cart is no longer available and was removed.".to_string());
            continue;
        };

        if !product.is_active {
            notices.push(format!(
                "{} is no longer available and was removed from your cart.",
                product.name
            ));
            continue;
        }

        let variant = match line.variant_id {
            Some(variant_id) => match variants.get(&variant_id) {
                Some(variant) if variant.product_id == product.id => Some(variant),
                _ => {
                    notices.push(format!(
                        "The selected size for {} is no longer available; the line was removed.",
                        product.name
                    ));
                    continue;
                }
            },
            None => None,
        };

        let stock = variant.map_or(product.stock, |variant| variant.stock);
        let size = variant.map(|variant| variant.size.to_string());

        if line.quantity > stock {
            notices.push(format!(
                "Only {stock} of {} left; lower the quantity to continue.",
                product.name
            ));
        }

        lines.push(CartLineView {
            index: lines.len(),
            product_id: product.id,
            variant_id: variant.map(|variant| variant.id),
            name: product.name.clone(),
            slug: product.slug.clone(),
            size: size.clone(),
            image_url: format!("/storage/{}", product.featured_image_path),
            unit_price_paisa: product.price_paisa,
            quantity: line.quantity,
            stock,
            line_total_paisa: totals::line_total_paisa(product.price_paisa, line.quantity),
        });

        kept.push(*line);
    }

    let order_lines = lines
        .iter()
        .map(|line| OrderLine {
            unit_price_paisa: line.unit_price_paisa,
            quantity: line.quantity,
        })
        .collect::<Vec<_>>();

    // The cart shows the standard-delivery estimate; express is chosen at checkout.
    let totals = totals::totals(&order_lines, DeliveryMethod::Standard);

    let view = CartView {
        item_count: lines.iter().map(|line| line.quantity).sum(),
        lines,
        subtotal_paisa: totals.subtotal_paisa,
        shipping_paisa: totals.shipping_paisa,
        total_paisa: totals.total_paisa,
        notices,
    };

    Ok((view, kept))
}

/// Available stock for a product or one of its variants.
pub async fn available_stock(product_id: i64, variant_id: Option<i64>) -> laravel::Result<Option<i64>> {
    let Some(product) = Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::is_active.eq(true))
        .first()
        .await?
    else {
        return Ok(None);
    };

    match variant_id {
        Some(variant_id) => {
            let variant = ProductVariant::query()
                .filter(ProductVariant::id.eq(variant_id))
                .filter(ProductVariant::product_id.eq(product_id))
                .first()
                .await?;

            Ok(variant.map(|variant| variant.stock))
        }
        None => Ok(Some(product.stock)),
    }
}
