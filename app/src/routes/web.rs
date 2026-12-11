use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::{account, admin, auth, cart, checkout, content, storefront};
use crate::http::middleware::{RedirectIfAuthenticated, RejectAdminBuyer, RequireAdmin, RequireCustomer};

pub fn routes(route: &mut Router) {
    route.get("/", storefront::home);
    route.get("/shop", storefront::shop);
    route.get("/product/{slug}", storefront::product);
    // The product-page wishlist heart posts here: members toggle, guests
    // are sent to /login (stage 10) instead of hitting the member route.
    route.post("/wishlist/{product}", account::toggle_wishlist_guest_entry);

    // Stage 14 (D15): admins browse read-only — cart/checkout pages and
    // writes are refused for them (guest/customer flow untouched).
    route.get("/cart", cart::show).middleware(RejectAdminBuyer);
    // Cart writes: generous for a human clicking around, useless for a
    // script hammering stock checks. Counted per user, or per IP for guests.
    route
        .post("/cart/items", cart::add)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(30).bucket("cart-writes"));
    route
        .patch("/cart/items/{line}", cart::update)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(30).bucket("cart-writes"));
    route
        .delete("/cart/items/{line}", cart::remove)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(30).bucket("cart-writes"));

    route
        .get("/checkout/delivery", checkout::delivery_form)
        .middleware(RejectAdminBuyer);
    route
        .post("/checkout/delivery", checkout::store_delivery)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(30).bucket("checkout-steps"));
    route
        .get("/checkout/delivery-method", checkout::delivery_method_form)
        .middleware(RejectAdminBuyer);
    route
        .post("/checkout/delivery-method", checkout::store_delivery_method)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(30).bucket("checkout-steps"));
    route
        .get("/checkout/payment", checkout::payment_form)
        .middleware(RejectAdminBuyer);
    // Submitting payment writes an order: keep it tight.
    route
        .post("/checkout/payment", checkout::confirm)
        .middleware(RejectAdminBuyer)
        .middleware(Throttle::per_minute(5).bucket("checkout-submit"));
    // Gateway returns are browser redirects, often reloaded: allow reloads,
    // block loops. Verification itself is server-to-server (stage 06).
    route
        .get("/checkout/success", checkout::success)
        .middleware(Throttle::per_minute(30).bucket("gateway-returns"));
    route
        .get("/checkout/failure", checkout::failure)
        .middleware(Throttle::per_minute(30).bucket("gateway-returns"));

    route
        .get("/login", auth::show_login)
        .middleware(RedirectIfAuthenticated);
    route
        .post("/login", auth::login)
        .middleware(Throttle::per_minute(10).and(Limit::per_hour(50)).bucket("login"));
    route
        .get("/register", auth::show_register)
        .middleware(RedirectIfAuthenticated);
    route
        .post("/register", auth::register)
        .middleware(Throttle::per_minute(5).and(Limit::per_hour(20)).bucket("register"));
    route.post("/logout", auth::logout);

    // The admin door (stage 13, D14): outside the admin group so a guest
    // can reach it; signed-in users are sent home like the customer door.
    route
        .get("/admin/login", auth::show_admin_login)
        .middleware(RedirectIfAuthenticated);
    route
        .post("/admin/login", auth::admin_login)
        .middleware(Throttle::per_minute(10).and(Limit::per_hour(50)).bucket("admin-login"));

    route
        .middleware(RequireCustomer)
        .middleware(Authenticate)
        .group(|route| {
            route.get("/account", account::overview);
            route.post("/account/profile", account::update_profile);

            route.get("/account/addresses", account::addresses);
            route.post("/account/addresses", account::store_address);
            route.post("/account/addresses/{address}", account::update_address);
            route.post("/account/addresses/{address}/delete", account::delete_address);
            route.post("/account/addresses/{address}/default", account::default_address);

            route.get("/account/payments", account::payments);
            route.post("/account/payments", account::store_payment);
            route.post("/account/payments/{payment}/delete", account::delete_payment);
            route.post("/account/payments/{payment}/default", account::default_payment);

            route.get("/account/wishlist", account::wishlist);
            route.post("/account/wishlist/{product}", account::toggle_wishlist);
            route.post("/account/wishlist/{product}/remove", account::remove_wishlist);
            route.post("/account/wishlist/{product}/move", account::move_wishlist);

            route.post("/account/vehicles", account::store_vehicle);
            route.post("/account/vehicles/{vehicle}", account::update_vehicle);
            route.post("/account/vehicles/{vehicle}/delete", account::delete_vehicle);

            route.get("/account/orders", account::orders);
            route.get("/order/{number}", account::order);
        });

    route.middleware(RequireAdmin).middleware(Authenticate).group(|route| {
        route.get("/admin", admin::dashboard);

        route.get("/admin/products", admin::products);
        route.get("/admin/products/create", admin::create_product);
        route.post("/admin/products", admin::store_product);
        route.get("/admin/products/{product}/edit", admin::edit_product);
        route.post("/admin/products/{product}", admin::update_product);
        route.post("/admin/products/{product}/toggle", admin::toggle_product);
        route.post("/admin/products/{product}/delete", admin::destroy_product);

        route.get("/admin/orders", admin::orders);
        route.get("/admin/orders/{order}", admin::order);
        route.post("/admin/orders/{order}/collect", admin::collect_cod);
        route.post("/admin/orders/{order}/fulfill", admin::fulfill_order);
        route.post("/admin/orders/{order}/cancel", admin::cancel_order);

        // Stage 11 homepage CMS. One index page with three lists; slides,
        // nav items and sections follow the stage 07 route shapes.
        route.get("/admin/content", content::index);

        route.post("/admin/content/slides", content::store_slide);
        route.post("/admin/content/slides/{slide}", content::update_slide);
        route.post("/admin/content/slides/{slide}/toggle", content::toggle_slide);
        route.post("/admin/content/slides/{slide}/delete", content::destroy_slide);

        route.post("/admin/content/nav", content::store_nav);
        route.post("/admin/content/nav/{item}", content::update_nav);
        route.post("/admin/content/nav/{item}/toggle", content::toggle_nav);
        route.post("/admin/content/nav/{item}/delete", content::destroy_nav);

        route.post("/admin/content/sections", content::store_section);
        route.post("/admin/content/sections/{section}", content::update_section);
        route.post("/admin/content/sections/{section}/toggle", content::toggle_section);
        route.post("/admin/content/sections/{section}/delete", content::destroy_section);
    });

    route.fallback(async || laravel::abort(404));
}
