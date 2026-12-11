use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{NavAudience, NavItem, User, Wishlist};

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct AuthUser {
    id: i64,
    name: String,
    email: String,
    is_admin: bool,
}

#[derive(Serialize)]
struct NavLink {
    label: String,
    url: String,
}

/// The header menu (stage 11 CMS), filtered server-side by principal:
/// a guest receives `all` + `guests` items, a signed-in user `all` +
/// `members`. Inactive rows never reach the browser, so no disabled
/// link's URL is in the page at all. Stage 14 (D15): an admin keeps the
/// browsing items, but an item pointing at a refused customer surface
/// (`/account*`, `/cart`, `/checkout*`) never reaches them either.
async fn nav_links(principal: NavPrincipal) -> laravel::Result<Vec<NavLink>> {
    let audiences = match principal {
        NavPrincipal::Guest => [NavAudience::All, NavAudience::Guests],
        NavPrincipal::Customer | NavPrincipal::Admin => [NavAudience::All, NavAudience::Members],
    };

    Ok(NavItem::query()
        .filter(NavItem::is_active.eq(true))
        .filter(NavItem::audience.is_in(audiences))
        .order_by(NavItem::position)
        .order_by(NavItem::id)
        .get()
        .await?
        .into_iter()
        .map(|item| NavLink {
            label: item.label,
            url: item.url,
        })
        .filter(|link| principal != NavPrincipal::Admin || !is_customer_surface(&link.url))
        .collect())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavPrincipal {
    Guest,
    Customer,
    Admin,
}

/// URLs an admin must never be offered (stage 14, D15).
fn is_customer_surface(url: &str) -> bool {
    url.starts_with("/account")
        || url.starts_with("/order/")
        || url.starts_with("/cart")
        || url.starts_with("/checkout")
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session = request.session().ok();
        let user = request.user::<User>().await?;
        let cart_count = crate::cart::count_for(user.as_ref(), session.as_deref()).await?;
        // Stage 14 (D15): admins have no wishlist (and no cart, per
        // `cart::count_for`), so both header counts are zero for them.
        let wishlist_count = match &user {
            Some(user) if !user.is_admin => Wishlist::query().filter(Wishlist::user_id.eq(user.id)).count().await?,
            _ => 0,
        };
        let auth_user = user.as_ref().map(|user| AuthUser {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            is_admin: user.is_admin,
        });
        let principal = match &user {
            Some(user) if user.is_admin => NavPrincipal::Admin,
            Some(_) => NavPrincipal::Customer,
            None => NavPrincipal::Guest,
        };
        let nav_items = nav_links(principal).await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => session.and_then(|session| session.get::<String>("status")),
            cart_count,
            cart_status => session.and_then(|session| session.get::<String>("cart_status")),
            cart_error => session.and_then(|session| session.get::<String>("cart_error")),
            admin_status => session.and_then(|session| session.get::<String>("admin_status")),
            admin_error => session.and_then(|session| session.get::<String>("admin_error")),
            account_status => session.and_then(|session| session.get::<String>("account_status")),
            account_error => session.and_then(|session| session.get::<String>("account_error")),
            wishlist_count,
            auth_user,
            nav_items,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
