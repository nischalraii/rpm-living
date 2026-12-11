# Simple Ecommerce Store on Laravel Rust — Plan & Requirements Check

**Date:** 2026-12-10
**Stack:** Laravel Rust 0.1.x (crate `laravel-rust`), Axum + Tokio, Inertia + React + TypeScript + Tailwind, SQLite, Stripe Checkout
**Status:** Laravel Rust is in **beta** (announced 2026-12-01, latest v0.3.0 on 2026-12-08). Pre-1.0. Payments are **not** a framework feature — see §4.

An earlier CMS plan in this repo has been superseded by this document.

---

## 1. What the stack gives us

Laravel Rust is an official, separate framework implementation in Rust — not PHP with Rust extensions. Built on Axum + Tokio, compiles to a single binary.

Relevant to a store: typed models and migrations over PostgreSQL/MySQL/SQLite, model binding, validation on input structs, sessions (cart), session auth + policies (admin), file storage for product images, mail (order receipts), queues (order emails, stock), cache, rate limiting, pagination, model search, Inertia React admin, Jinja-style server views, and an HTTP client for calling Stripe.

**No PHP is involved.** The PHP toolchain in this workspace is irrelevant to this project.

---

## 2. Scope — "simple store"

One currency, one shipping rate, guest checkout, no accounts for customers.

### Data model
- `products`: id, name, slug (unique), description, **price_cents** (integer), stock, is_active, featured_image_path, timestamps.
- `orders`: id, number (human-readable), email, name, shipping address fields, subtotal_cents, shipping_cents, total_cents, currency, status (`pending` / `paid` / `fulfilled` / `cancelled`), stripe_session_id, paid_at, timestamps.
- `order_items`: order_id, product_id, product_name (snapshot), unit_price_cents (snapshot), quantity.
- `users`: existing table + `is_admin` for the single admin.

Money is **integer cents everywhere**, formatted for display only. No floats.

### Public storefront (server-rendered views — real HTML, good SEO)
- `GET /` — featured / newest active products.
- `GET /products` — paginated catalog with basic search.
- `GET /products/{slug}` — detail page, gallery image, stock state, add-to-cart.
- `GET /cart` — line items, quantity update/remove, totals.
- `GET /checkout` — email + shipping form, redirects to Stripe.
- `GET /checkout/success` and `/checkout/cancelled` — landings that read the order by session id.

### Cart
Session-backed cart (`product_id => qty`), re-resolved against the DB on every render so prices and stock are never trusted from the client. Guest-only; no merging logic.

### Checkout & payment (Stripe Checkout, hosted)
1. Server recomputes the cart total from DB prices.
2. Create a Stripe Checkout Session via the framework HTTP client, with line items, `customer_email`, metadata `order_id`, and success/cancel URLs.
3. Persist the `pending` order **before** redirecting.
4. `POST /stripe/webhook` verifies the signature, then on `checkout.session.completed` marks the order `paid`, decrements stock in a transaction, and queues the receipt email.
5. Webhook handling is **idempotent** — a replayed event must not double-decrement stock or double-send mail.

Hosted Checkout keeps card data entirely off our server, so there is no PCI scope.

### Admin (`/admin`, Inertia + React)
- Login/logout, `Authenticate` middleware, `is_admin` policy.
- Products: index, create, edit, delete, activate/deactivate, image upload, stock adjustment.
- Orders: list with status filter, detail view, mark fulfilled/cancelled.
- Dashboard: revenue and order counts (simple aggregates).

### Emails
Order confirmation to the customer on payment, optional new-order notification to the admin. Both via `Mail` + queued.

### Tests (parallel HTTP tests)
- Cart totals are recomputed server-side; a tampered client price is ignored.
- Checkout creates a pending order with a server-computed total.
- Webhook: valid signature marks paid and decrements stock **once**; replayed event is a no-op; invalid signature is rejected.
- Guests cannot reach `/admin`; inactive products are not purchasable.
- Validation errors on checkout (missing email/address).

### Explicitly out of scope for v1
Customer accounts, wishlists, reviews, variants/options, multi-currency, tax/VAT calculation, discount codes, real shipping-rate calculation, refunds UI (use the Stripe dashboard), PDF invoices, inventory reservations for abandoned carts, i18n, S3 (local disk first).

---

## 3. Environment requirements check

Re-verified on this machine; unchanged by the scope switch except the payment account.

| Requirement | Needed | Found | Status |
|---|---|---|---|
| Rust toolchain | **1.99+** (`rustc`, `cargo`) | not installed | ❌ **blocking** |
| Node.js | **^22.18.0 \|\| ^24.11.0 \|\| >=26** | v20.20.2 | ❌ **blocking** |
| npm | any current | 12.2.3 | ✅ |
| Laravel CLI | new `Laravel CLI` (`~/.laravel/bin`) | old `Laravel Installer 5.33.0` in `~/.local/bin` | ⚠️ PATH conflict |
| Git | any | 2.56.1 | ✅ |
| C toolchain / linker | `cc`, `ld`, `make`, `pkg-config`, Perl | all present | ✅ |
| OpenSSL headers | TLS for Stripe API calls | `/usr/include/openssl/ssl.h` | ✅ |
| Database | PostgreSQL (default) or SQLite/MySQL | no Postgres server; SQLite 3.54.1 | ⚠️ use SQLite |
| Disk | several GB for `target/` | 390 G free | ✅ |
| CPU / RAM | — | 2 cores / 3.7 GB | ⚠️ slow first build |
| Stripe account + test keys | `pk_test_…`, `sk_test_…` | none in project | ❌ **new requirement** |
| Public tunnel for webhooks | Stripe CLI `listen` or similar | not installed | ⚠️ needed for end-to-end payment testing |
| Browser | manual UI checks | Chrome not found | ⚠️ rely on HTTP tests |

### Before scaffolding
1. **Install Rust 1.99+** — `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` (adds `~/.cargo/bin`, currently absent).
2. **Upgrade Node to 22 LTS or 24** — the `vite-plus` toolchain will not run on Node 20.
3. **Install the Laravel CLI** — `curl -fsSL https://laravel.com/install.sh | sh`; `laravel --version` must print `Laravel CLI`, not `Laravel Installer`.
4. **Switch to SQLite** — replace the `database-postgres` Cargo feature with `database-sqlite`; set `DB_CONNECTION=sqlite` and `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`.
5. **Stripe test keys + webhook tunnel** — create a test-mode account, put keys in `.env`, and install the Stripe CLI (or equivalent tunnel) so `checkout.session.completed` can be exercised locally against `127.0.0.1:8000`.
6. **Budget for the small machine** — expect a multi-minute first build; use `CARGO_BUILD_JOBS=1` or `lld` if the linker runs out of memory.

**Verdict:** not all requirements are met. Two hard blockers (Rust, Node), one config trap (CLI shadowing), one account requirement (Stripe test keys), plus a local tunnel for webhook testing. All fixable without root, none architectural.

---

## 4. Framework capability check for a store

| Store need | Available in Laravel Rust 0.1 | Notes |
|---|---|---|
| Product/order models, migrations | ✅ typed models, compile-time checked columns | |
| Relationships, pagination, search | ✅ | product listing + admin |
| Session cart | ✅ session API | |
| Admin auth + authorization | ✅ session guard, `Authenticate`, policies | login routes are hand-written |
| Product images | ✅ filesystem: local disk + S3-compatible | |
| Stripe API calls | ✅ via the built-in HTTP client | **no payments/billing module** — no Cashier equivalent |
| Webhook signature verification | ⚠️ not provided | add `hmac` + `sha2` (verify at implementation) |
| DB transactions for stock | ⚠️ confirm transaction API in the database guide | required for correct stock decrement |
| Receipt / notification mail | ✅ Mail, Notifications, queues | |
| Rate limiting on checkout/webhook | ✅ | |
| Public SEO pages | ✅ views with layouts and head metadata | no SSR needed for the storefront |
| Money / decimal types | ➖ not a framework concern | integers in cents |
| Tax, discounts, shipping-rate engines | ➖ none | flat shipping only in v1 |
| Deployment | ✅ single binary; Laravel Cloud detects `laravel-rust` in `Cargo.toml` | |

**The honest gap:** ecommerce has no first-class framework story here. Payments, webhook verification, and tax logic are all application code. That is fine for a small store, but it means payment correctness rests entirely on our own code and tests — hence the webhook idempotency and server-side-total tests in scope, and staging against Stripe test mode before anything real.

**Beta risks:** API churn between 0.x releases; thin package ecosystem; hand-built admin. Mitigation: keep dependencies few and pin `Cargo.lock`.

---

## 5. Milestones

| # | Milestone | Output | Depends on |
|---|---|---|---|
| 0 | Toolchain + accounts | Rust 1.99+, Node 22/24, Laravel CLI first on PATH, Stripe test keys, webhook tunnel | — |
| 1 | Scaffold | `laravel new store --rust`, SQLite feature + `.env`, `laravel migrate`, welcome page served | M0 |
| 2 | Schema | products / orders / order_items migrations, models, factories, admin seed | M1 |
| 3 | Storefront | product list + search + pagination, product detail, server views, head metadata | M2 |
| 4 | Cart | session cart, add/update/remove, server-recomputed totals | M3 |
| 5 | Checkout + Stripe | checkout form, pending order, Checkout Session, success/cancel pages | M4 |
| 6 | Webhook | signature verification, paid transition, stock decrement in a transaction, idempotency, receipt mail | M5 |
| 7 | Admin | login, product CRUD + image upload, order list/detail, fulfil/cancel | M2, M5 |
| 8 | Tests + check | the test list in §2, `cargo test`, `npm run check` | M6, M7 |

Order note: M7 can start after M2 in parallel with the storefront if you want the admin to seed products by hand before the public pages exist. M6 must come before any real traffic.

**Definition of done:** a guest can browse products, add to cart, check out with a Stripe test card, land on a success page, and receive a receipt; the order flips to `paid` and stock decrements exactly once per payment; the admin can manage products and see orders; guests cannot reach `/admin`; tests and `npm run check` pass.

---

## 6. Decisions to confirm before building

1. **Stripe Checkout (recommended)** — hosted page, minimal code, no PCI. Alternatives: PayPal, or Stripe Payment Element embedded in the site (more UI work, more control). Any gateway preference?
2. **Guest checkout only (recommended)** or customer accounts with order history?
3. **SQLite (recommended here)** or install PostgreSQL for production parity?
4. **Do you have Stripe test keys**, or should I plan the code to read them from `.env` and stub the flow until you add them?
5. **Storefront as server-rendered views (recommended)** or Inertia like the admin?
6. **Product variants** (size/colour) — the single biggest scope multiplier. Recommendation: none in v1.
7. **Directory name** — `store/` alongside the existing projects?
