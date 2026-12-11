# Stage 14 — admins are staff, not shoppers (D15)

Complete. An admin (`is_admin`) can no longer shop: account pages,
cart and checkout are refused server-side, buying writes bounce back
with a message and write nothing, checkout prefill and header counts
treat admins as having no cart/wishlist, CMS nav never offers an
admin a customer surface, and an admin login deletes any pre-existing
admin shopping data (cart, wishlist, addresses, payment labels,
vehicles) while leaving orders untouched. Read-only browsing
(home/shop/product/search) is kept, per the approved plan. Enforced
in the routes, not by hiding links.

## What changed

- **New `RequireCustomer` guard** (`middleware/require_customer.rs`,
  mirror of `RequireAdmin`): guest → `/login` (intended URL remembered
  on GET), admin → `/admin`, customer → next. The account group
  (including `/order/{number}`) now runs `RequireCustomer` before
  `Authenticate`, so the customer door owns guest redirects and an
  admin never reaches the account handlers.
- **New write-aware `RejectAdminBuyer`** (`middleware/reject_admin_buyer.rs`)
  on the guest-allowed cart and checkout routes: guests and customers
  pass; an admin's GET page visit redirects to `/admin`, and an
  admin's cart/checkout POST/PATCH/DELETE bounces back with a flashed
  `cart_error`/`checkout_error` ("Admin accounts cannot shop…").
  Gateway returns (`/checkout/success|failure`) are GETs the framework
  verifies server-to-server and are deliberately unguarded — an admin
  landing on a receipt view writes nothing.
- **Wishlist heart** (`account.rs::toggle_wishlist_guest_entry`):
  an admin's toggle bounces back with an `account_error` flash and no
  row written; the member-route `/account/wishlist/*` writes redirect
  to `/admin` via the guard above.
- **Principal hardening** (`cart/mod.rs`): `Principal::from_request`
  never resolves an admin to a member cart (defence in depth behind
  the route guard), and `count_for(admin)` is 0.
- **Checkout prefill** (`checkout.rs::delivery_form`): saved addresses
  and account prefill are empty/`None` for an admin even if reached.
- **Shared props** (`handle_inertia_requests.rs`): wishlist count is 0
  for admins, and CMS `nav_items` additionally drops items pointing at
  `/account*`, `/order/…`, `/cart`, `/checkout*` for admin principals
  (customers and guests unchanged).
- **Admin login cleanup** (`auth.rs::admin_login`): after the session
  is established, one transaction deletes the admin's carts + cart
  lines, wishlist rows, addresses, payment-method labels and saved
  vehicles. Orders are untouched (staff business). Idempotent.
- **Frontend chrome**: `Header.tsx` shows admins an "Admin" link to
  `/admin`, no `Cart (n)`, and the person icon points to `/admin`;
  `ProductDetail.tsx` hides quantity/Add-to-Cart and the wishlist
  heart from admins (shows an "Admin view — read-only" note);
  `Cart.tsx`'s wishlist link and `Footer.tsx`'s Saved Addresses link
  are suppressed for admins. Nothing here is load-bearing — the
  server refuses every refused write regardless.

## Verification

- `tests/admin_no_shop.rs` — 8 new tests: admin redirects from every
  account page (incl. `/order/{number}` and account writes); admin
  redirected from cart/checkout pages; admin cart PATCH/DELETE and
  wishlist-heart writes bounce with messages and write no rows;
  admin checkout delivery/payment POSTs bounce with no order created;
  admin read-only browsing (home/shop/product) still 200s with zero
  shared counts; CMS nav hides `/account` and `/cart` items from
  admins but not customers; admin login deletes pre-seeded cart/
  wishlist/address/payment-label/vehicle rows while preserving an
  order, and is idempotent; customer buying flow unchanged.
- Three pre-existing ownership legs in `tests/accounts.rs` used the
  admin as the "other customer"; they now use a factory-made second
  customer, since an admin is (correctly) redirected before any
  ownership check runs. No assertions weakened.
- `cargo test`: **109 passed, 0 failed** (101 prior + 8 new).
- `cargo fmt --check` clean; `npm run check` (`vp check`) clean;
  `npm run build` clean.
- Cold-server walk (port 8001, python urllib + cookie jar): 19/19 —
  admin login cleaned seeded stale rows in the dev DB; admin GETs of
  `/account`, `/account/wishlist`, `/cart`, `/checkout/delivery` all
  302 to `/admin`; admin `POST /cart/items` and wishlist heart bounced
  back to the product page with "Admin accounts cannot shop…"
  flashed and no DB rows written; admin home counts 0/0 with browsing
  intact; customer login/add-to-cart/cart/account unaffected. Walk DB
  rows cleaned; server stopped (curl 000).

Stage 06's sandbox-credentials fail is unchanged and still open; not
touched by this stage.
