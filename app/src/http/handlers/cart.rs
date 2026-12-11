use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::cart::{self, CartLine};

#[laravel::input]
pub struct AddItem {
    product_id: i64,
    variant_id: Option<i64>,
    quantity: Option<i64>,
}

#[laravel::input]
pub struct UpdateItem {
    quantity: i64,
}

pub async fn show(session: Session, request: Request) -> laravel::Result<Page> {
    let principal = cart::Principal::from_request(&request).await?;
    let raw = cart::read_for(&principal, &session).await?;
    let (view, kept) = cart::resolve(&raw).await?;

    if kept.len() != raw.len() {
        cart::write_for(&principal, &session, &kept).await?;
    }

    Ok(inertia::render("Cart", props! { cart => view }))
}

pub async fn add(session: Session, request: Request) -> laravel::Result<Redirect> {
    let principal = cart::Principal::from_request(&request).await?;
    let input: AddItem = request.parse()?;
    let quantity = input.quantity.unwrap_or(1).max(1);

    let Some(stock) = cart::available_stock(input.product_id, input.variant_id).await? else {
        session.flash("cart_error", "That item is not available.");
        return Ok(Redirect::back());
    };

    let mut lines = cart::read_for(&principal, &session).await?;
    let existing = lines
        .iter()
        .position(|line| line.product_id == input.product_id && line.variant_id == input.variant_id);
    let requested = existing
        .and_then(|index| lines.get(index))
        .map_or(quantity, |line| line.quantity + quantity);

    if requested > stock {
        session.flash(
            "cart_error",
            format!("Only {stock} left in stock; your cart was not changed."),
        );
        return Ok(Redirect::back());
    }

    match existing {
        Some(index) => lines[index].quantity = requested,
        None => lines.push(CartLine {
            product_id: input.product_id,
            variant_id: input.variant_id,
            quantity,
        }),
    }

    cart::write_for(&principal, &session, &lines).await?;

    Ok(Redirect::back())
}

pub async fn update(Params(index): Params<usize>, session: Session, request: Request) -> laravel::Result<Redirect> {
    let principal = cart::Principal::from_request(&request).await?;
    let input: UpdateItem = request.parse()?;

    if input.quantity < 1 {
        session.flash("cart_error", "Quantity must be at least one.");
        return Ok(Redirect::to("/cart"));
    }

    let raw = cart::read_for(&principal, &session).await?;
    let (_, kept) = cart::resolve(&raw).await?;

    let Some(line) = kept.get(index).copied() else {
        session.flash("cart_error", "That cart line no longer exists.");
        cart::write_for(&principal, &session, &kept).await?;
        return Ok(Redirect::to("/cart"));
    };

    let Some(stock) = cart::available_stock(line.product_id, line.variant_id).await? else {
        session.flash("cart_error", "That item is no longer available.");
        return Ok(Redirect::to("/cart"));
    };

    if input.quantity > stock {
        session.flash(
            "cart_error",
            format!("Only {stock} left in stock; the quantity was not changed."),
        );
        return Ok(Redirect::to("/cart"));
    }

    let mut lines = raw;
    if let Some(stored) = lines
        .iter_mut()
        .find(|stored| stored.product_id == line.product_id && stored.variant_id == line.variant_id)
    {
        stored.quantity = input.quantity;
    }
    cart::write_for(&principal, &session, &lines).await?;

    Ok(Redirect::to("/cart"))
}

pub async fn remove(Params(index): Params<usize>, session: Session, request: Request) -> laravel::Result<Redirect> {
    let principal = cart::Principal::from_request(&request).await?;
    let raw = cart::read_for(&principal, &session).await?;
    let (_, kept) = cart::resolve(&raw).await?;

    let Some(line) = kept.get(index).copied() else {
        session.flash("cart_error", "That cart line no longer exists.");
        cart::write_for(&principal, &session, &kept).await?;
        return Ok(Redirect::to("/cart"));
    };

    let lines = raw
        .into_iter()
        .filter(|stored| !(stored.product_id == line.product_id && stored.variant_id == line.variant_id))
        .collect::<Vec<_>>();
    cart::write_for(&principal, &session, &lines).await?;

    Ok(Redirect::to("/cart"))
}
