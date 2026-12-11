# Stage 07 — admin

Status: done. Check: `check.md` says pass.

## Routes

| Method | Path | Handler | Purpose |
|---|---|---|---|
| GET | `/login` | `auth::show_login` | Admin login page, registered with `#[laravel::auth::page(login)]` |
| POST | `/login` | `auth::login` | Validated email/password sign-in |
| POST | `/logout` | `auth::logout` | Ends the session |
| GET | `/admin` | `admin::dashboard` | Counts, revenue, unpaid COD, recent orders |
| GET | `/admin/products` | `admin::products` | Search, category and active filters |
| GET | `/admin/products/create` | `admin::create_product` | New product form |
| POST | `/admin/products` | `admin::store_product` | Create, upload image, create size variants |
| GET | `/admin/products/{product}/edit` | `admin::edit_product` | Edit form |
| POST | `/admin/products/{product}` | `admin::update_product` | Save fields, image and variant stock |
| POST | `/admin/products/{product}/toggle` | `admin::toggle_product` | Activate / deactivate |
| POST | `/admin/products/{product}/delete` | `admin::destroy_product` | Delete (order snapshots survive) |
| GET | `/admin/orders` | `admin::orders` | Status, payment and text filters |
| GET | `/admin/orders/{order}` | `admin::order` | Items, address, phone, payment detail |
| POST | `/admin/orders/{order}/collect` | `admin::collect_cod` | COD cash collected |
| POST | `/admin/orders/{order}/fulfill` | `admin::fulfill_order` | Paid → fulfilled |
| POST | `/admin/orders/{order}/cancel` | `admin::cancel_order` | Pending/awaiting → cancelled |

## Authorization as implemented

The `/admin/*` routes sit in one group with two middleware:

1. `Authenticate` — a guest is redirected to `/login` (the route registered by
   `#[laravel::auth::page(login)]`), preserving the intended URL.
2. `RequireAdmin` (`src/http/middleware/require_admin.rs`) — loads the session
   user and returns `403` unless `users.is_admin` is true.

There are no roles. One seeded admin (`ADMIN_EMAIL`, password from
`ADMIN_PASSWORD`) is the whole model, as `scope.md` requires. Login validation is
on the `Login` input struct (`required`, `email`, `Password`); sessions use the
framework's session guard already configured in `app.rs`.

The Inertia share now exposes `auth_user` (id, name, email, `is_admin`), plus
`admin_status` / `admin_error` flash messages for the admin layout.

## Products and images

- Uploads use `UploadedFile::store("products").disk("public")`, so files land in
  `storage/app/public/products/<random>.<ext>` and `featured_image_path` stores
  the relative path. The storefront keeps serving `/storage/...`; nothing is
  hotlinked. A missing upload falls back to the existing path (edit) or
  `products/placeholder.jpg` (create).
- The helmet category shows S/M/L/XL stock inputs; each saved value is created
  or updated in `product_variants`. Non-helmet products edit `products.stock`.
- Price is entered in whole rupees and stored as `price_paisa = NPR × 100`.
- Slug is generated from the name when blank and checked for uniqueness before
  insert/update.
- Deleting a product removes its variants; `order_items` keep their name and
  price snapshots (`product_id` becomes null).

## Orders and transitions

| Action | Allowed from | Result |
|---|---|---|
| Collect COD | Any COD order not already paid/fulfilled/cancelled | Calls `payments::paid::mark_paid(order.id, None)` — the stage 06 function, no copy |
| Fulfill | `paid` only | `fulfilled` |
| Cancel | `pending` / `awaiting_payment` only | `cancelled`; **does not restock** in v1 |

Any other action flashes `admin_error` and leaves the row unchanged. COD
collection on an already-paid order reports "already paid" and changes nothing;
the paid transition's status guard, stock decrement and receipt queue are reused
exactly as the storefront uses them. Cancel does not restock, and the order page
says so.

## Dashboard

Total order count, revenue summed over `paid` + `fulfilled`, unpaid COD count,
and the six most recent orders. Revenue is summed in Rust from integer paisa;
no float.

## Tests (`tests/admin.rs`, 7)

1. guest is redirected to `/login`
2. signed-in non-admin gets `403`
3. seeded admin can log in and reach `/admin/orders` (200)
4. admin creates a helmet with an uploaded image and four size stocks; the
   stored path is a real `products/…` file and the price is 1,234,500 paisa
5. editing size L stock to 9 persists on the variant
6. COD collection sets `paid`, sets `paid_at`, drops stock 5→4; a second click
   keeps `paid_at` and stock unchanged
7. fulfilling a pending order is rejected, and cancelling a paid order is
   rejected (status unchanged)

Full suite: **46 passed, 0 failed** (admin 7, api 1, cart 8, checkout 9,
payments 7, schema 6, storefront 7, welcome 1).
`cargo fmt --check` clean; `npm run check` clean (35 files formatted, no type or
lint errors).

## Manual HTTP check (dev server on 127.0.0.1:8000)

- anonymous `GET /admin/orders` → `302` to `/login`
- `GET /login` → `200`
- `POST /login` with the seeded admin (`admin@rpmliving.com.np` /
  `ADMIN_PASSWORD`) → `302` to `/admin/orders`
- authenticated `GET /admin/orders` → `200`; `GET /admin/products` → `200`
- login as the demo customer → `302`; `GET /admin/orders` → `403`;
  `GET /shop` → `200`

The login form carried the `XSRF-TOKEN` cookie as `X-XSRF-TOKEN`, so the CSRF
middleware was exercised too.

## Notes

- `testing.rs` now sets `ADMIN_PASSWORD` so the seeder creates a known test
  admin; production still reads it from `.env`.
- Steps and products were exercised through HTTP tests; the admin screens were
  type-checked but not viewed in a browser.
