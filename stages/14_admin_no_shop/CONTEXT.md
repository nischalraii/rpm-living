# 14_admin_no_shop — admins are staff, not shoppers

One job: make a signed-in admin unable to use the customer buying surfaces (account pages, cart, wishlist, checkout) and remove those affordances from the storefront chrome, per the user's 2026-12-11 choices: admins keep **read-only browsing** (home/shop/product/search to preview the storefront), blocked **pages redirect to `/admin`** and blocked **writes bounce back with a message**, and any pre-existing admin shopping data (cart lines, wishlist rows, addresses, payment labels, vehicles) is **cleaned up**. Planned first (this file + `_shared/access.md` matrix + D15), then built exactly to the contract.

## Inputs

- Working (this run): `../13_auth_split/output/report.md` (101 tests green; two login doors, `RequireAdmin`-first guest routing, `url.intended` key)
- Reference (every run): `../../_shared/access.md` (canonical principal matrix — stage 14 amends the admin column), `../../_shared/scope.md`, `../../_shared/decisions.md` (D15 lands here), `../../_shared/conventions.md`
- From the code (audit, already done):
  - `app/src/http/handlers/account.rs` — every handler takes `Authenticated<User>`; `is_admin` is never checked, so an admin gets a full customer account (profile edit, addresses, payment labels, vehicles, wishlist toggle/remove/move, order history, `/order/{number}`).
  - `app/src/http/handlers/cart.rs` + `app/src/cart/mod.rs` — `Principal::from_request` maps any signed-in user to `Member(user.id)`; `count_for`/`read_for`/`write_for` give admins a persistent DB cart. No admin branch anywhere.
  - `app/src/http/handlers/checkout.rs` — `delivery_form` prefills from `saved_addresses(principal.user_id())` + profile for **any** member, so an admin can check out with linked orders (`confirm` sets `user_id` via `principal.user_id()`).
  - `app/src/http/handlers/auth.rs` — customer `login` calls `absorb_guest_cart` unconditionally (harmless today only because admins are rejected at that door in stage 13).
  - `app/src/http/middleware/handle_inertia_requests.rs` — shares `cart_count` (DB cart for any member, including admin), `wishlist_count` (any member), and `auth_user.is_admin` (already present — the frontend can branch on it without new props).
  - `app/resources/js/components/Header.tsx` — `authUser` branch renders the full Account dropdown (Overview/Addresses/Order History/Payment Methods/Wishlist (n)) and `Cart (n)` for admins too; person icon → `/account`.
  - `app/resources/js/pages/ProductDetail.tsx` — `signedIn = Boolean(auth_user)` shows the wishlist heart + Add to Cart to admins.
  - `app/resources/js/pages/Cart.tsx` — "View Saved Wishlist" link; checkout entry points.
  - `app/resources/js/components/Footer.tsx` — unconditional Saved Addresses link (dead-ends to `/login` for guests; must not point admins at a blocked page).
  - CMS nav audience: `nav_links(signed_in)` in `handle_inertia_requests.rs` treats admin as "signed-in" → members audience items render for admins (intended: browsing stays, but see Process §5 note).

Do NOT load: payments gateway contracts (stage 06 sandbox fail stays out of scope); account CRUD internals beyond the guard points named below.

## Process

1. **Server guard — new `RequireCustomer` middleware** (`app/src/http/middleware/require_customer.rs`, exported from `mod.rs`), the mirror of `RequireAdmin`: guest → pass through is *not* allowed here (see §2 ordering); signed-in `is_admin` → redirect `/admin`; signed-in customer → `next`. Register it on the `Authenticate` account group **before** `Authenticate` (same ordering trick as `RequireAdmin`, stage 13 §4): guest → `/login` with `url.intended` stored on GET (copy `RequireAdmin`'s guest branch), admin → `/admin`, customer → next → `Authenticate` passes trivially.
2. **Route placement.** Apply `RequireCustomer` to: the whole `/account/*` + `/order/{number}` group (covers profile, addresses, payments, wishlist pages/writes, vehicles, order history). Cart reads/writes (`GET /cart`, `POST|PATCH|DELETE /cart/items*`) and checkout steps (`/checkout/delivery`, `/checkout/delivery-method`, `/checkout/payment` GET+POST) are guest-allowed routes, so the guard there is a **write-aware variant**: guest/customer pass; admin GET page → `/admin`; admin write (`add`/`update`/`remove`, checkout POSTs) → redirect back with flash `cart_error`/`checkout_error` (reuse the existing shared props so the message renders in `StoreLayout`). Implementation choice at build time: one middleware with a method-aware branch, or a `RequireCustomer` for pages plus explicit `is_admin` checks at the top of `cart::add/update/remove` and checkout POST handlers — prefer the middleware if it can express both without disturbing guest flow; either way the rule is: **no admin cart write, no admin checkout step, no admin order created**.
3. **Principal hardening (defence in depth).** `cart::Principal::from_request` and `count_for` must treat an admin as *no member cart*: `count_for(admin)` → `0`, and checkout prefill (`saved_addresses` + `AccountPrefill` in `checkout::delivery_form`) must return empty/`None` for an admin even if called. This closes the paths a middleware-after-`Authenticate` could miss and stops the header showing `Cart (n>0)` for a stale admin cart before cleanup runs.
4. **Cleanup of existing admin shopping data (user choice 3).** On the **admin login success path** (`auth::admin_login` in `app/src/http/handlers/auth.rs`, after `auth.login`), delete the admin's `carts`+`cart_lines`, `wishlists`, `addresses`, `payment_methods`, `saved_vehicles` rows (orders untouched — staff keep managing them at `/admin/orders`). One transaction; reuse the model query patterns from `account.rs`/`cart/mod.rs`. Also skip `absorb_guest_cart` for admins (already true via stage 13 door rejection — keep it that way and assert it in tests). Cleanup is idempotent: repeated admin logins delete nothing new.
5. **Frontend chrome.**
   - `Header.tsx`: when `auth_user.is_admin`, replace the Account dropdown with an **"Admin"** link → `/admin` (keep click/hover toggle pattern, or a plain link — no dropdown needed); hide `Cart (n)`; person icon → `/admin`. Guests/customers unchanged.
   - `ProductDetail.tsx`: for admins, hide the wishlist heart and Add to Cart button (browsing only); keep price/stock display. `signedIn` becomes `isCustomer = auth_user && !auth_user.is_admin`; admin sees neither heart nor cart button (no "Sign in to Save" either).
   - `Cart.tsx`: unreachable for admins server-side; remove/guard the "View Saved Wishlist" link so it never renders to an admin (defence in depth — the route guard already redirects).
   - `Footer.tsx`: hide the "Saved Addresses" link for admins (and guests? No — guest behaviour is out of scope for this stage; only suppress for `is_admin`).
   - `handle_inertia_requests.rs`: `cart_count`/`wishlist_count` → `0` for admins (server-side, so no count leaks through a stale prop); CMS `nav_links`: admins keep seeing shop browsing items, but an item whose URL points at a blocked customer surface (`/account*`, `/cart`, `/checkout*`) must not render for admins — filter in `nav_links` by principal (admins get `all` + `guests` audiences plus any member/all items whose URL is a browsing URL; simplest correct rule: for `is_admin`, drop items with those prefixes).
6. **Tests.**
   - New `tests/admin_no_shop.rs`: admin GET `/account`, `/account/addresses`, `/account/wishlist`, `/cart`, `/checkout/delivery` → `/admin`; admin POST `/cart/items`, PATCH, DELETE → back with `cart_error` and DB cart empty; admin POST `/account/wishlist/{id}` → `/admin` (page-group guard); admin POST checkout delivery → bounce, no order; admin `GET /` `/shop` `/product/{slug}` still 200; admin login cleans pre-seeded cart/wishlist/address/payment/vehicle rows and leaves orders; customer flows unchanged (cart add, wishlist toggle, checkout prefill, account pages all still work — existing suites `access.rs`/`accounts.rs`/`cart`/`checkout` must stay green untouched).
   - Update any existing test that signs in as admin and touches customer surfaces (grep `acting_as` admin legs in `tests/access.rs`, `tests/accounts.rs`, `tests/admin.rs`, `tests/cms.rs` guard legs) — customers stay customers; admin legs move to `/admin/*` assertions.
7. Gates: `cargo fmt`, `cargo test` (expect 101 prior + new, all green; stage 06 sandbox fail remains a check-file fact, not a test), `npm run check`, `npm run build`.

## Outputs

- `RequireCustomer` guard + cart/checkout write blocks + principal hardening + admin-login cleanup in `app/`; header/product/cart/footer chrome updates; `handle_inertia_requests` count/nav filtering.
- `output/report.md` — surface-by-surface table (what an admin can/can't do now vs before), the guard mechanism, cleanup scope, gates + walk results.
- Amendments landed in the same change: `_shared/access.md` (admin column rewritten: account/cart/wishlist/checkout rows → blocked; browsing row stays full; cleanup rule added), `_shared/scope.md` (accounts line gains "admins browse read-only; customer surfaces are refused"), `_shared/decisions.md` (D15), `CONTEXT.md` pipeline row.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require all tests green (101 prior + new), then over HTTP from a cold server: sign in as admin (`/admin/login`) → `/account`, `/cart`, `/checkout/delivery` all land on `/admin`; POST add-to-cart bounces back with a message and no cart line; `/` and `/shop` render with Admin header (no Cart count, no Account dropdown); product page shows no Add to Cart / wishlist heart; seeded admin shopping rows are gone after the admin login. Write `check.md`: `pass` or `fail: <why>`.
