use laravel::http::{Method, Middleware, Next, Request, Response};
use laravel::prelude::*;

use crate::models::User;

/// Write-aware buying guard (stage 14, D15) for the guest-allowed cart
/// and checkout routes. Guests and customers pass through untouched;
/// a signed-in admin is staff, not a shopper: page visits (`GET`)
/// redirect to the dashboard, and writes (cart/checkout POSTs) bounce
/// back to the previous page with a flashed message, so no admin cart
/// line and no admin order is ever written. Gateway returns
/// (`/checkout/success|failure`) are GETs the framework verifies
/// server-to-server; they are deliberately not guarded — an admin
/// landing on a receipt view changes nothing.
pub struct RejectAdminBuyer;

impl Middleware for RejectAdminBuyer {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(next.run(request).await);
        };

        if !user.is_admin {
            return Ok(next.run(request).await);
        }

        if request.method() == Method::GET {
            return Ok(Redirect::to("/admin").into_response());
        }

        let path = request.path();
        let key = if path.starts_with("/checkout") {
            "checkout_error"
        } else {
            "cart_error"
        };

        if let Ok(session) = request.session() {
            session.flash(key, "Admin accounts cannot shop. Use the admin dashboard.");
        }

        Ok(Redirect::back().into_response())
    }
}
