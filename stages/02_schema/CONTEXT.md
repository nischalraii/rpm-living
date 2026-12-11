# 02_schema — catalogue, orders, accounts

One job: turn `data-model.md` into migrations, typed models, factories and a seed built from the real catalogue.

## Inputs

- Working (this run): `../01_scaffold/output/report.md` (what the skeleton generated, and where)
- Reference (every run): `../../_shared/data-model.md` — the canonical schema; implement it, do not redesign it
- Reference (every run): `../../frontend/catalogue.json` — the 8 products, prices in paisa, categories, helmet sizes
- Reference (every run): `../../_shared/conventions.md` (paisa, transactions, snapshot columns)
- Reference (every run): `../../_shared/scope.md` (one variant dimension; no discount codes)

Do NOT load: `payments.md`, or the prototype HTML itself — the catalogue JSON is the extracted form.

## Process

1. Read the app's actual layout for migrations, models, factories and seeders. Follow its conventions.
2. Migrations in dependency order: products, product_variants, users (+`is_admin`, `phone`), addresses, payment_methods, wishlists, saved_vehicles, orders, order_items.
3. Models with compile-time-checked columns and relationships; the money helpers implied by the invariants. One total function on the server — line total, subtotal, shipping (standard with threshold, express rate from config), total — that later stages call. It is the only implementation.
4. Seeder reads `frontend/catalogue.json`: 8 products with slugs, categories, `price_paisa` (from `price_npr × 100`), local image copied into app storage, helmet sizes S/M/L/XL with stock, plus 2 inactive products. Seed one admin (credentials from `.env`, else a printed random password) and one demo customer with an address.
5. Factories for products, variants, orders and items; tests for the total function, the free-shipping threshold, express rate, and unique `(product_id, size)`.

## Outputs

- Migrations, models, factories, seeders and the total function inside `app/`.
- `output/report.md` — paths chosen, the total function signature, the seeded admin email, and confirmation that all 8 catalogue products exist with paisa prices.

## Check

```
cd app && cargo test
sqlite3 app/storage/app/database.sqlite 'select count(*) from products'
```

Require green tests, exactly 8 seeded catalogue products after `laravel migrate:fresh --seed`, every money column integer, and the helmet's four variants present. Write `check.md`: `pass` or `fail: <why>`.
