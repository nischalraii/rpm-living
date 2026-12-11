# 07_admin — products and orders backend

One job: one admin can manage products, variants and orders, behind auth.

## Inputs

- Working (this run): `../02_schema/output/report.md` (model paths, seeded admin email)
- Working (this run): `../06_payments/output/report.md` (statuses in practice, COD transition)
- Reference (every run): `../../_shared/data-model.md` (product, variant, order columns)
- Reference (every run): `../../_shared/scope.md` (one admin flag; no roles, no discount engine)
- Reference (every run): `../../_shared/conventions.md` (validation on input structs, secrets in the environment file only)

Do NOT load: cart or storefront contracts. `payments.md` only if the COD path is unclear — stage 06 already implemented it.

## Process

1. Read the framework's auth and authorization guides. Login/logout routes and pages are hand-written.
2. `Authenticate` on `/admin/*` plus an `is_admin` check. Guest → login, non-admin → `403`.
3. Products: index (search, category filter, active filter), create, edit, delete, toggle active, image upload to local disk into `featured_image_path`, per-size stock editing for the helmet.
4. Orders: list with status and payment-method filters, totals; detail with items, size labels, address, phone; actions: mark COD cash collected (calls stage 06's paid transition, never its own copy), mark fulfilled, cancel. Cancel does not restock in v1 — say so on the page.
5. Dashboard: order count, revenue across `paid` + `fulfilled`, unpaid COD count, recent orders.
6. Inertia/React for these pages, sharing the storefront's theme tokens.
7. Tests: guest redirected; non-admin forbidden; admin creates a product with an image; variant stock edits persist; COD collection sets `paid` once and a second click is a no-op; invalid status transitions rejected.

## Outputs

- Auth routes/views, policies, admin pages and tests inside `app/`.
- `output/report.md` — routes, the authorization rule as implemented, how images are stored, and confirmation that COD collection calls the shared paid-transition function.

## Check

```
cd app && cargo test
```

Require admin tests green, then over HTTP log in as the seeded admin and confirm `/admin/orders` returns `200` while an anonymous request redirects and a non-admin gets `403`. Write `check.md`: `pass` or `fail: <why>`.
