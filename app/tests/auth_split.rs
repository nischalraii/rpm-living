//! Stage 13 auth-split tests (D14): customers sign in at `/login`,
//! admins at `/admin/login`; each door rejects the other principal
//! before any session is established; guests deep-linking into
//! `/admin/*` land on the admin door and return to the intended page,
//! while `/account/*` guests keep the customer door.

use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const ADMIN_EMAIL: &str = "admin@rpmliving.com.np";
const ADMIN_PASSWORD: &str = "admin-test-password";
const CUSTOMER_EMAIL: &str = "demo@rpmliving.com.np";

async fn seeded(app: &Application) {
    app.seed(app::seeders::database).await;
}

#[laravel::test]
async fn both_login_doors_render_for_guests(app: Application) {
    seeded(&app).await;

    app.get("/login").await.assert_inertia().component("Login");
    app.get("/admin/login").await.assert_inertia().component("AdminLogin");
}

#[laravel::test]
async fn the_customer_door_rejects_an_admin_without_a_session(app: Application) {
    seeded(&app).await;

    let rejected = app
        .post("/login")
        .from("/login")
        .form([("email", ADMIN_EMAIL), ("password", ADMIN_PASSWORD)])
        .await;
    // Back to the customer form with the door message beside the email.
    rejected.assert_redirect_to("/login");
    rejected.assert_session_has(
        "errors",
        json!({ "default": { "email": ["This is an admin account. Please sign in at the admin login."] } }),
    );

    // No session was established: the account stays unreachable.
    app.get("/account")
        .with_cookies_from(&rejected)
        .await
        .assert_redirect_to("/login");
    app.get("/admin")
        .with_cookies_from(&rejected)
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn the_admin_door_rejects_a_customer_without_a_session(app: Application) {
    seeded(&app).await;

    let rejected = app
        .post("/admin/login")
        .from("/admin/login")
        .form([("email", CUSTOMER_EMAIL), ("password", "password")])
        .await;
    rejected.assert_redirect_to("/admin/login");
    rejected.assert_session_has(
        "errors",
        json!({ "default": { "email": ["Admin only. Customers sign in at the store login."] } }),
    );

    app.get("/account")
        .with_cookies_from(&rejected)
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn a_bad_password_is_still_a_bad_password_on_both_doors(app: Application) {
    seeded(&app).await;

    app.post("/login")
        .from("/login")
        .form([("email", CUSTOMER_EMAIL), ("password", "wrong-password")])
        .await
        .assert_redirect_to("/login")
        .assert_session_has(
            "errors",
            json!({ "default": { "email": ["These credentials do not match our records."] } }),
        );

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", ADMIN_EMAIL), ("password", "wrong-password")])
        .await
        .assert_redirect_to("/admin/login")
        .assert_session_has(
            "errors",
            json!({ "default": { "email": ["These credentials do not match our records."] } }),
        );
}

#[laravel::test]
async fn a_guest_admin_deep_link_returns_after_admin_login(app: Application) {
    seeded(&app).await;

    // The intended URL lives in the guest session, so the POST must carry
    // the cookies the deep-link GET received (as in stage 10/12 walks).
    let deep_link = app.get("/admin/products").await;
    deep_link.assert_redirect_to("/admin/login");

    let login = app
        .post("/admin/login")
        .with_cookies_from(&deep_link)
        .form([("email", ADMIN_EMAIL), ("password", ADMIN_PASSWORD)])
        .await;
    login.assert_redirect_to("/admin/products");

    app.get("/admin/products")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("AdminProducts");
}

#[laravel::test]
async fn a_guest_account_deep_link_still_returns_via_the_customer_door(app: Application) {
    seeded(&app).await;

    let deep_link = app.get("/account/addresses").await;
    deep_link.assert_redirect_contains("/login");

    let login = app
        .post("/login")
        .with_cookies_from(&deep_link)
        .form([("email", CUSTOMER_EMAIL), ("password", "password")])
        .await;
    login.assert_redirect_to("/account/addresses");
}

#[laravel::test]
async fn a_signed_in_user_is_sent_home_from_both_doors(app: Application) {
    seeded(&app).await;

    let admin = User::query()
        .filter(User::email.eq(ADMIN_EMAIL))
        .first_or_fail()
        .await
        .unwrap();
    let customer = User::query()
        .filter(User::email.eq(CUSTOMER_EMAIL))
        .first_or_fail()
        .await
        .unwrap();

    app.get("/admin/login")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
    app.get("/admin/login")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account");
    app.get("/login").acting_as(&admin).await.assert_redirect_to("/admin");
    app.get("/login")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account");
}

#[laravel::test]
async fn a_customer_guest_post_to_an_admin_write_lands_on_the_admin_door(app: Application) {
    seeded(&app).await;

    // Writes redirect without an intended URL (same convention as stage
    // 10's wishlist POST), but the door is the admin one.
    app.post("/admin/products").await.assert_redirect_to("/admin/login");

    let customer = User::query()
        .filter(User::email.eq(CUSTOMER_EMAIL))
        .first_or_fail()
        .await
        .unwrap();
    app.post("/admin/products")
        .acting_as(&customer)
        .await
        .assert_status(403);
}
