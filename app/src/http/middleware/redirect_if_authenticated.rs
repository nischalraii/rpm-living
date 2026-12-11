use laravel::http::{Middleware, Next, Request, Response};
use laravel::prelude::*;

use crate::models::User;

/// For pages that only make sense signed out (`GET /login`, `GET
/// /register`): a signed-in customer goes to their account, an admin to
/// the dashboard, and a guest passes through.
pub struct RedirectIfAuthenticated;

impl Middleware for RedirectIfAuthenticated {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Some(user) = request.user::<User>().await? {
            let target = if user.is_admin { "/admin" } else { "/account" };
            return Ok(Redirect::to(target).into_response());
        }

        Ok(next.run(request).await)
    }
}
