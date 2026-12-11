# Decisions

Each decision records the default this workspace proceeds on and what changes if you pick otherwise.

## D1 — Payments: COD + eSewa ePay v2 + Khalti KPG-2

Replaces the earlier Stripe default. The storefront is Nepali (NPR, Kathmandu), and the prototype's payment step offers exactly these three. Stripe is not a realistic acquirer for a Nepal-registered merchant, so it is out.
Consequence: money confirmation is **redirect + verify** (form POST to eSewa, JSON initiate + redirect for Khalti), not a Stripe webhook. See `payments.md`.
If not: a Nepali aggregator (Fonepay/ConnectIPS style) would be a new stage, not a tweak.

## D2 — Accounts: in

Replaces "guest only". The prototype ships profile, saved addresses, saved payment methods, wishlist, saved motorcycles and order history, so the account is part of the product.
Guest checkout stays: an order can exist with no user id.

## D3 — Database: SQLite

No Postgres server here; the store is small. Schema stays portable.
If not: install Postgres and swap the Cargo feature before stage 02.

## D4 — Gateway keys: owner supplies, code builds against a trait

Stages 05–06 run against a fake gateway until `ESEWA_SECRET_KEY` / `KHALTI_SECRET_KEY` exist. eSewa's public sandbox (`EPAYTEST`) covers the form flow; Khalti needs a test merchant account.
If keys exist earlier: drop the fake at stage 05 and test against both sandboxes.

## D5 — Product variants: helmet sizes only

Replaces "no variants". The prototype offers S/M/L/XL for the helmet and a colourway label. Model one variant dimension (size) with per-variant stock; colour is a product attribute, not a variant, because only one colourway exists.
If colour variants arrive: add a second dimension to the variant table — a schema change, cheap now, painful after orders exist.

## D6 — Frontend: Inertia + React everywhere

Replaces "server-rendered storefront + Inertia admin". The supplied frontend is a React SPA; porting it to server-rendered views would throw the design away. SEO is accepted as weaker; if that becomes unacceptable, the catalogue pages get pre-rendering later.
Tailwind v4 replaces the prototype's CDN config; its palette becomes theme tokens.

## D7 — Currency: NPR, stored as integer paisa

`price_paisa`, `subtotal_paisa`, and so on. eSewa wants rupees with two decimals, Khalti wants paisa — both derive from the same stored integer.

## D8 — Images: local, checked in

The prototype's 27 images lived on ephemeral Google URLs; they are downloaded to `frontend/assets/images/` with `manifest.json` mapping original URL → file. The app serves copies from its own storage; no hotlinking.

## D9 — Store identity: RPM Living, Kathmandu

Name, `concierge@rpmliving.com.np`, `+977 1 4410000`, "Kathmandu • Nepal (NPR)", Instagram link — all taken from the prototype. If any of these is placeholder, correct it here and every page inherits it.

## D10 — Workspace layout: this ICM at `store/`, app at `store/app/`, design source at `store/frontend/`

`frontend/` is the design source of truth (prototype + assets + generated catalogue); `app/` is the Rust app built from it.

## D11 — Delivery charges: express NPR 2,700, standard free from NPR 50,000

The prototype contradicts itself (cart adds NPR 2,700; the delivery step shows express as FREE).
Proceeding on: express courier is a flat NPR 2,700 and is always charged, while free shipping applies to **standard** delivery from NPR 50,000; standard below the threshold is NPR 250.
All three live in `SHIPPING_STANDARD_PAISA`, `SHIPPING_EXPRESS_PAISA`, `FREE_SHIPPING_THRESHOLD_PAISA` (`app/src/config/shipping.rs`), so changing them is a config change, not a code change.
If the real policy differs (e.g. free express over a high threshold), change those keys and the one totals function follows.

## D12 — Two user types: guest checkout stays, member data is member-only

The storefront has guest and signed-in principals (admin is a signed-in user with `is_admin`). Guests browse, hold a session cart, and check out with `user_id` null — D2 reaffirmed, most visibly because COD-first Nepal retail punishes forced registration. Everything personal (addresses, payment labels, wishlist, vehicles, order history) is behind `Authenticate` and ownership-scoped; the header reflects the principal instead of offering account links to guests.
Consequence: members get a persistent database cart that absorbs the guest session cart at login (stage 10). A guest order is not retro-linked if the customer later registers with the same email — accepted in v1 (`access.md` records it).
If not: account-required checkout would make every order linked and history universal, at the cost of the prototype's flow and real conversion friction.

## D13 — CMS: homepage only, publish toggle is the workflow

Hero slider, nav items and homepage sections become admin-editable database content (stage 11, `cms.md`), seeded to reproduce today's homepage. Not a general page CMS: there is no second page to justify one, and a page builder is a different product.
Consequence: no draft/preview/scheduling in v1 — `is_active` plus `position` is the whole lifecycle, and an inactive row never reaches the browser.
If not: generalising later means adding a page dimension to the same tables; the shape survives that move.

## D14 — Two login doors: `/login` customers, `/admin/login` admins

Requested after customers could not find logout and kept landing on an
admin-worded login screen. One account table and one `is_admin` flag;
the split is screens and guest routing, not separate credentials.
Each door rejects the other principal (`POST /login` refuses admins,
`POST /admin/login` refuses non-admins) with a message naming the
right door, and establishes no session on rejection.
Consequence: guest redirects are door-aware — `/admin/*` guests go to
`/admin/login`, account guests to `/login` — and customer logout is a
first-class affordance (account sidebar + click-openable header
dropdown), not a hover-only menu item. Stage 13 owns it.
If not: a single door stays simpler, but the admin screen keeps
misleading customers and the hover menu keeps hiding logout on touch.

## D15 — Admins are staff, not shoppers: read-only browsing, customer surfaces refused

Requested after stage 13: an admin could open the full customer account,
fill a persistent cart, wishlist items and check out as a linked member
order — staff shopping data sitting in customer tables, ready to
conflict later (merge behaviour, prefill, order-history ownership).
Proceeding on: admins keep browsing home/shop/product/search (including
CMS preview) but every customer buying surface is refused — `/account/*`
and `/order/{number}` redirect to `/admin`, cart/checkout page visits
redirect to `/admin`, and cart/checkout writes bounce back with a
message. The refusal is enforced server-side (`RequireCustomer` guard +
cart/checkout write blocks + principal hardening), not just by hiding
links. At admin login, any pre-existing admin cart lines, wishlist rows,
addresses, payment labels and vehicles are deleted (orders untouched —
staff manage them at `/admin/orders`).
Consequence: the header shows admins an Admin link instead of the
Account dropdown and no cart count; product pages show admins no Add to
Cart or wishlist heart. Guests and customers are unchanged.
If not: staff could keep a personal shopping account under the admin
identity, at the cost of exactly the conflicts this stage removes.

## Still genuinely open

- Is "RPM LIVING" the real trading name, and are the phone/email real? Placeholders would otherwise ship.
- Confirm the real delivery rates: the defaults above are the prototype's numbers, not a merchant-confirmed price list.
- Does the business have eSewa/Khalti merchant accounts today, or do we launch COD-only and enable wallets later? COD-only is a smaller stage 06.
