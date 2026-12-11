# Stage 08 — accounts

Status: done. Check: `check.md` says pass.

## Routes

All account pages sit in one `Authenticate` group in `src/routes/web.rs`; guests
are redirected to `/login` (the route registered by
`#[laravel::auth::page(login)]`). Registration, login and logout stay on the
storefront shell (session guard, not tokens), as the contract requires.

| Method | Path | Handler | Purpose |
|---|---|---|---|
| GET | `/register` | `auth::show_register` | Registration page |
| POST | `/register` | `auth::register` | Validate, create user, sign in, go to `/account` |
| POST | `/login` | `auth::login` | Admins land on `/admin`, customers on `/account` |
| POST | `/logout` | `auth::logout` | Ends the session |
| GET | `/account` | `account::overview` | Profile block, saved motorcycles, recent orders, wishlist count |
| POST | `/account/profile` | `account::update_profile` | Name + phone (email is the login identity, not editable) |
| GET | `/account/addresses` | `account::addresses` | List saved addresses |
| POST | `/account/addresses` | `account::store_address` | Add; first address forced default |
| POST | `/account/addresses/{address}` | `account::update_address` | Edit; setting default clears others |
| POST | `/account/addresses/{address}/delete` | `account::delete_address` | Delete; default promotes the oldest remaining |
| POST | `/account/addresses/{address}/default` | `account::default_address` | Set default |
| GET | `/account/payments` | `account::payments` | Saved method labels |
| POST | `/account/payments` | `account::store_payment` | Add label (see “Payment labels” below) |
| POST | `/account/payments/{payment}/delete` | `account::delete_payment` | Remove label |
| POST | `/account/payments/{payment}/default` | `account::default_payment` | Set default |
| GET | `/account/wishlist` | `account::wishlist` | Saved products with availability |
| POST | `/account/wishlist/{product}` | `account::toggle_wishlist` | Heart on the product page: add/remove |
| POST | `/account/wishlist/{product}/remove` | `account::remove_wishlist` | Remove from list |
| POST | `/account/wishlist/{product}/move` | `account::move_wishlist` | Add to cart, remove wishlist row |
| POST | `/account/vehicles` | `account::store_vehicle` | Add motorcycle |
| POST | `/account/vehicles/{vehicle}` | `account::update_vehicle` | Edit motorcycle |
| POST | `/account/vehicles/{vehicle}/delete` | `account::delete_vehicle` | Remove motorcycle |
| GET | `/account/orders` | `account::orders` | Own orders, optional `?status=` filter |
| GET | `/order/{number}` | `account::order` | Own order detail by number |

Shared Inertia props gained `wishlist_count`, `account_status` and
`account_error`. Pages: `Register`, `AccountOverview`, `AccountAddresses`,
`AccountPayments`, `AccountWishlist`, `AccountOrders`, `AccountOrderDetail`,
all under `AccountLayout` (storefront shell + account sidebar mirroring the
prototype). The header wishlist count and the product-page heart are live;
guests see “Sign in to Save” linking to `/login`.

## The ownership rule as implemented

Every account handler takes `Authenticated<User>` and every query filters by
`user_id = <signed-in user>`:

- Addresses, payment methods, wishlist rows and saved vehicles are only ever
  read, updated or deleted through a `(id, user_id)` lookup that aborts `404`
  when the row belongs to someone else (`OrAbort::or_abort(404)`). Vehicle
  deletion follows the same rule — a silently-scoped delete that redirected
  for a non-owner was caught by the tests and fixed.
- Order history filters `orders.user_id`; order detail looks up by
  `(number, user_id)`, so another customer’s order number is a `404`, not a
  `403` — the order’s existence is not disclosed. (Guest checkout orders have
  `user_id = NULL` and are therefore never visible in account history.)
- Wishlist move-to-cart reuses the cart session helpers and the same stock
  rule as the shop: a sized product is added in the first size with stock
  (M preferred, because the wishlist stores no size), the row is removed only
  after a successful add, and out-of-stock flashes `account_error` and keeps
  the row.

## Payment labels

`payment_methods.kind` is `esewa | khalti | card` (new `PaymentMethodKind`
enum; distinct from checkout’s `PaymentKind`). Rows store a label and a
masked reference only:

- For `card`, the form asks for the last four digits; digits are extracted and
  stored as `•••• {last4}`. Anything that does not yield exactly four digits
  is rejected with `account_error`. **No card number is ever accepted or
  stored.**
- The payments page says plainly: “These are labels only. RPM LIVING stores no
  card numbers. Card payment is not offered at checkout in v1 — orders are
  paid with eSewa, Khalti or cash on delivery.”

## Address defaults

One default per user is enforced in transactions: creating/editing with
“default” (or the first-ever address) first clears the existing default;
deleting the default promotes the oldest remaining address. The frontend
sends `is_default` as `"1"`/`"0"` strings, matching the framework’s form
handling (same convention as the admin product form’s `is_active`).

## What the prototype showed that we deliberately did not build

- **Customer record number / “Verified Fleet Rider” status / phone on the
  sidebar card** — prototype decoration with no schema behind it. The sidebar
  shows the real signed-in name and email only.
- **Static order totals and “Estimated VAT (13%)”** in the prototype cart —
  not account concerns; account totals come from the stored order snapshots.
- **“3 Active” orders badge, live courier/telemetry copy** on the history and
  tracking blocks — tracking here is status-derived from the prototype’s
  steps (Placed → Awaiting Payment → Paid → Fulfilled, or Cancelled), not
  invented courier data, per the contract.
- **Prototype checkout address preselection (`addr_1`/`addr_2`)** — stage 05’s
  checkout keeps its own delivery form; saved addresses are managed here but
  are not (yet) wired into checkout preselection. That was out of this stage’s
  contract.
- **Fake prototype people/catalogue prices** — everything reads the seeded
  database, as in earlier stages.

## Verification

- `tests/accounts.rs`: 10 tests — guest redirect; registration (+ duplicate
  email rejected, signed in after register); login/logout with customer
  landing on `/account`; address CRUD with exactly one default across seeded
  + added rows (including promotion on delete); wishlist toggle renders and
  move-to-cart empties the wishlist and fills the cart; history shows only
  the signed-in user’s orders; another user’s order number → `404` while the
  owner gets `200`; card labels store only `•••• {last4}` and reject
  non-digits; vehicles scoped to owner (edit/delete by non-owner → `404`).
- One real bug was caught over HTTP and fixed during this stage: the wishlist
  handler read `product.variants` without eager-loading it, panicking with a
  `500` in production code while tests (which seed a variant-less product)
  still passed. Availability now comes from a separate variant-stock lookup,
  and the wishlist test asserts the page renders for a sized product too.
- Full suite: 56 passed (10 accounts + 46 prior). `cargo fmt --check` clean.
  `npm run check` clean (43 files).
