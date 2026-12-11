use laravel::http::{Method, Middleware, Next, Request, Response};
use laravel::prelude::*;

use crate::models::User;

/// Runs before `Authenticate` on `/admin/*` (stage 13): a guest is sent
/// to the admin login instead (the framework's single registered login
/// page serves the customer door), remembering a `GET` page as the
/// intended URL; any signed-in user without `is_admin` gets a 403.
pub struct RequireAdmin;

impl Middleware for RequireAdmin {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<User>().await? else {
            if request.method() == Method::GET
                && let Ok(session) = request.session()
            {
                session.put("url.intended", request.full_url());
            }

            return Ok(Redirect::to("/admin/login").into_response());
        };

        if !user.is_admin {
            return Ok(laravel::abort(403).into_response());
        }

        Ok(next.run(request).await)
    }
}
