use laravel::http::{Method, Middleware, Next, Request, Response};
use laravel::prelude::*;

use crate::models::User;

/// The mirror of `RequireAdmin` for customer surfaces (stage 14, D15):
/// admins are staff, not shoppers, so a signed-in admin is sent to the
/// dashboard instead of the account pages. Runs before `Authenticate`
/// on the `/account/*` group: a guest is sent to the customer login
/// (remembering a `GET` page as intended, exactly as `RequireAdmin`
/// does for the admin door), a customer passes through.
pub struct RequireCustomer;

impl Middleware for RequireCustomer {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<User>().await? else {
            if request.method() == Method::GET
                && let Ok(session) = request.session()
            {
                session.put("url.intended", request.full_url());
            }

            return Ok(Redirect::to("/login").into_response());
        };

        if user.is_admin {
            return Ok(Redirect::to("/admin").into_response());
        }

        Ok(next.run(request).await)
    }
}
