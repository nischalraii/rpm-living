//! Login and logout — two doors (stage 13): customers at `/login`,
//! admins at `/admin/login`. The framework registers exactly one login
//! page (the customer one, so `Authenticate` keeps sending account
//! guests there); `RequireAdmin` routes admin guests to the admin door
//! instead. Each door rejects the other principal's credentials before
//! any session is established.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use serde::Deserialize;

use crate::cart;
use crate::http::handlers::{account, admin};
use crate::models::{Address, Cart, CartLine, PaymentMethod, SavedVehicle, User, Wishlist};

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Login", props! {})
}

/// Absorb the guest session cart into the member's account cart after
/// signing in: capture the lines *before* the session may regenerate,
/// merge with stock caps, clear the session cart, and flash a summary
/// the storefront banners show. Logout leaves the account cart untouched;
/// only the session cart is cleared here.
async fn absorb_guest_cart(session: &Session, guest_lines: &[cart::CartLine], user_id: i64) -> laravel::Result<()> {
    if guest_lines.is_empty() {
        return Ok(());
    }

    let report = cart::merge_guest_cart(user_id, guest_lines).await?;
    cart::write(session, &[]);

    if let Some(message) = report.message() {
        session.flash("cart_status", message);
    }

    Ok(())
}

pub async fn login(auth: Auth<User>, session: Session, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    // Read the guest cart before attempting: login may regenerate the session.
    let guest_lines = cart::read(&session);

    // Check the credentials without logging in, then reject an admin at
    // the customer door before any session exists (stage 13, D14).
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        return Err(laravel::validation::InvalidInput::new()
            .with("email", "These credentials do not match our records.")
            .into());
    };

    if user.is_admin {
        return Err(laravel::validation::InvalidInput::new()
            .with("email", "This is an admin account. Please sign in at the admin login.")
            .into());
    }

    auth.login(&user).remember(form.remember).await?;

    absorb_guest_cart(&session, &guest_lines, user.id).await?;

    Ok(Redirect::intended(account::overview, ()))
}

pub async fn show_admin_login() -> Page {
    inertia::render("AdminLogin", props! {})
}

/// The admin door: same account table, `is_admin` required. A customer
/// who signs in here is rejected before any session is established
/// (stage 13, D14); a successful admin login never merges a guest cart
/// and clears any stale customer shopping data (stage 14, D15).
/// Remove any customer shopping data an admin accumulated before
/// stage 14 (D15): admins are staff, not shoppers, so their cart,
/// wishlist, saved addresses, payment labels and vehicles are deleted
/// when the admin door accepts them. Orders are untouched — staff keep
/// managing them at `/admin/orders`. One transaction; idempotent.
async fn clear_admin_shopping_data(user_id: i64) -> laravel::Result<()> {
    laravel::db::transaction(async move |_tx| {
        let carts = Cart::query().filter(Cart::user_id.eq(user_id)).get().await?;
        for cart in &carts {
            CartLine::query().filter(CartLine::cart_id.eq(cart.id)).delete().await?;
        }
        Cart::query().filter(Cart::user_id.eq(user_id)).delete().await?;
        Wishlist::query().filter(Wishlist::user_id.eq(user_id)).delete().await?;
        Address::query().filter(Address::user_id.eq(user_id)).delete().await?;
        PaymentMethod::query()
            .filter(PaymentMethod::user_id.eq(user_id))
            .delete()
            .await?;
        SavedVehicle::query()
            .filter(SavedVehicle::user_id.eq(user_id))
            .delete()
            .await?;

        Ok(())
    })
    .await
}

pub async fn admin_login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        return Err(laravel::validation::InvalidInput::new()
            .with("email", "These credentials do not match our records.")
            .into());
    };

    if !user.is_admin {
        return Err(laravel::validation::InvalidInput::new()
            .with("email", "Admin only. Customers sign in at the store login.")
            .into());
    }

    auth.login(&user).remember(form.remember).await?;

    // Staff, not shoppers (stage 14, D15): clear any pre-existing
    // customer shopping data under this admin identity.
    clear_admin_shopping_data(user.id).await?;

    Ok(Redirect::intended(admin::dashboard, ()))
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, min_length(8), confirmed)]
    password: Password,
}

pub async fn show_register() -> Page {
    inertia::render("Register", props! {})
}

pub async fn register(auth: Auth<User>, session: Session, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    // Read the guest cart before signing in might regenerate the session.
    let guest_lines = cart::read(&session);
    let email = form.email.trim().to_lowercase();

    let taken = User::query().filter(User::email.eq(email.as_str())).count().await? > 0;
    if taken {
        session.flash("auth_error", "An account with that email already exists.");
        return Ok(Redirect::to("/register"));
    }

    let user = create!(User {
        name: form.name.trim(),
        email: email.as_str(),
        email_verified_at: laravel::now(),
        password: form.password.as_str(),
    })
    .await?;

    auth.login(&user).await?;

    absorb_guest_cart(&session, &guest_lines, user.id).await?;

    Ok(Redirect::to("/account"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
