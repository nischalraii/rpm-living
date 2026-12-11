mod handle_inertia_requests;
mod redirect_if_authenticated;
mod reject_admin_buyer;
mod require_admin;
mod require_customer;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use redirect_if_authenticated::RedirectIfAuthenticated;
pub use reject_admin_buyer::RejectAdminBuyer;
pub use require_admin::RequireAdmin;
pub use require_customer::RequireCustomer;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
