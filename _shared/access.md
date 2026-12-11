# Access — guest, customer, admin

Canonical behaviour for the two storefront user types. Stages 10–11
implement this file (stage 13 adds the two login doors and the logout
placements below); stage 08's routes already enforce the server side, so
much of stage 10 is UI gating plus proof, not new guards.

Three principals: **guest** (no session user), **customer** (signed-in,
`is_admin=false`), **admin** (signed-in, `is_admin=true` — sees `/admin/*`
and may browse the storefront read-only, but is **not** a shopper: every
customer buying surface below is refused for admins — stage 14, D15).

## The matrix

| Surface | Guest | Customer | Admin |
|---|---|---|---|
| Home, shop, product detail | full | full | full |
| Wishlist heart on product | "Sign in to save" link → `/login` | toggles favourite | **hidden — read-only browsing** |
| Cart view and writes | session cart | persistent account cart (see below) | **refused — page → `/admin`, writes bounce with message** |
| Checkout steps + submit | allowed, types the address | allowed, prefilled (below) | **refused — page → `/admin`, POSTs bounce; no order is created** |
| Order placed | `orders.user_id` null | linked to the account | **never created (checkout refused)** |
| Gateway returns (`/checkout/success|failure`) | allowed (signed params prove the order) | allowed | allowed (read-only receipt view; no new order) |
| `/login`, `/register` (customer door) | full | redirected to `/account` | redirected to `/admin` |
| `/admin/login` (admin door) | full | redirected to `/account` | redirected to `/admin` |
| `/account`, profile edit | → `/login` (intended preserved) | full | **→ `/admin`** |
| `/account/addresses` CRUD + default | → `/login` | own rows only | **→ `/admin`** |
| `/account/payments` (labels only) | → `/login` | own rows only | **→ `/admin`** |
| `/account/wishlist` + move to cart | → `/login` | own rows only | **→ `/admin`** |
| `/account/vehicles` (saved motorcycles) | → `/login` | own rows only | **→ `/admin`** |
| `/account/orders`, `/order/{number}` | → `/login` | own orders only; another user's number is `404` | **→ `/admin`** (staff use `/admin/orders`) |
| `/admin/*` | → `/admin/login` (intended preserved) | `403` | full |

Rules behind the table:

- **Member-only means member-only at the route, not just hidden in the UI.**
  Every `/account/*` and `/order/{number}` route sits behind `Authenticate`
  (already true since stage 08); a guest deep link redirects to `/login`
  with the intended URL stored, and `auth::login`'s `Redirect::intended`
  returns them there after signing in. Hiding links is presentation on top
  of that guard, never instead of it.
- **Guest checkout stays** (decision D2, reaffirmed D12). A guest order is
  `user_id` null; its proof is the success receipt page and the receipt
  email. `/order/{number}` is member-only, so a guest order does not become
  visible if the customer registers afterwards with the same email — a
  known v1 limitation, accepted here rather than silently changing.
- **The header is user-type aware.** Guests see Sign in / Register, no
  account dropdown, no wishlist count, and the person icon goes to
  `/login`. Customers see the account dropdown (overview, addresses, order
  history, payment methods, wishlist with count) and a logout entry.
  `auth_user` is already a shared Inertia prop (`handle_inertia_requests.rs`),
  so this is rendering logic, not new server data — except nav items
  (stage 11), which are shared filtered by audience.
- **Signed-in users do not see login/register pages.** Visiting either
  redirects to their landing page (`/account`, or `/admin` for admins).
- **Two login doors (stage 13, D14).** Customers sign in at `/login`;
  admins at `/admin/login`. The doors are screens, not separate
  accounts: one `users` table, one `is_admin` flag. Each door rejects
  the other principal's credentials with a message naming the right
  door and establishes no session. Guests deep-linking into `/admin/*`
  land on `/admin/login` and return to the intended admin page;
  `/account/*` guests still use `/login` and its intended return.
- **Admins are staff, not shoppers (stage 14, D15).** A signed-in admin
  may browse home/shop/product/search read-only. Everything personal or
  transactional is refused server-side: `/account/*` and `/order/{number}`
  redirect to `/admin` (`RequireCustomer` guard, mirroring
  `RequireAdmin`); cart and checkout page visits redirect to `/admin`
  and their POSTs bounce back with a message, so no admin order is ever
  created. Defence in depth: `Principal::from_request`/`count_for` treat
  an admin as having no member cart, checkout prefill returns nothing
  for an admin, and the shared `cart_count`/`wishlist_count` props are
  `0`. At admin login, pre-existing admin cart lines, wishlist rows,
  addresses, payment labels and vehicles are deleted (orders untouched).
  The chrome matches: admins see an Admin link instead of the Account
  dropdown, no Cart count, and no Add to Cart or wishlist heart.
- **Logout is visible, not hover-only.** Customers can log out from the
  account sidebar (always visible on every account page) and from the
  header dropdown, which opens on click/tap as well as hover. Admins
  log out from the admin header. `POST /logout` ends the session;
  the account cart is untouched (stage 10).

## Cart behaviour by principal

- **Guest:** the stage 04 session cart, unchanged. Survives within the
  browser session only.
- **Customer:** a persistent cart in the database (`carts` +
  `cart_lines`, see `data-model.md`) is authoritative; the session cart is
  not used while signed in.
- **Admin:** no member cart at all (stage 14). Cart pages and writes are
  refused, the header count is always `0`, and any cart a pre-stage-14
  admin had accumulated is deleted at the next admin login.
- **Login merge:** on successful login (and on registration, which creates
  the account fresh), the guest session lines merge into the account cart:
  same product + same variant sums quantities, capped at current stock;
  inactive or out-of-stock lines are dropped; a count of dropped/adjusted
  lines is flashed to the cart page. The session cart is then cleared.
- **Logout:** the account cart stays in the database untouched; the session
  starts again with an empty guest cart.
- **Checkout:** reads whichever cart the principal has; a placed order
  clears that cart (account cart for members, session cart for guests).
  Stock checks and totals stay server-side exactly as today.

## Checkout prefill for members

A signed-in customer opening `/checkout/delivery` gets their saved
addresses offered with the default preselected, and their profile
name/email/phone prefilled; every field stays editable, and submitting
writes the (possibly edited) values into the session delivery as today.
Guests see the plain form, unchanged.

## What this file does not cover

CMS content (stage 11's `audience` on nav items is the one overlap: an item
marked members-only renders only for signed-in users, guests-only only for
guests; the account dropdown itself is not CMS data).
