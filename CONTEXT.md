# Store on Laravel Rust — the pipeline

The flow in one line: scaffold, model the catalogue, port the design, sell it, take Nepali money, confirm it, administer it, add accounts, harden, gate by user type, make the homepage editable, make the catalogue searchable, split the login doors, keep admins out of the shop.

| Stage | Job |
|---|---|
| `01_scaffold` | toolchain in, app running |
| `02_schema` | products, variants, orders, accounts tables |
| `03_storefront` | port Home, Shop, Detail |
| `04_cart` | session cart, sizes, server totals |
| `05_checkout` | address, delivery, payment review |
| `06_payments` | verify eSewa/Khalti/COD, stock, receipt |
| `07_admin` | products and orders backend |
| `08_accounts` | profile, addresses, wishlist, orders |
| `09_harden` | limits, errors, release |
| `10_access` | guest vs customer behaviour, persistent member cart |
| `11_cms` | homepage CMS: hero slider, nav, sections |
| `12_search` | catalogue search: `q` on `/shop`, header entry |
| `13_auth_split` | separate admin/customer login doors, visible customer logout |
| `14_admin_no_shop` | admins browse read-only; account/cart/wishlist/checkout refused, stale admin data cleaned |

Each stage's own `CONTEXT.md` holds its inputs, outputs and check.

Factory (stable): `_shared/scope.md`, `data-model.md`, `conventions.md`, `payments.md`, `environment.md`, `decisions.md`, `access.md`, `cms.md`
Design source (stable, not served): `frontend/` — prototype, images, generated `catalogue.json`
Product (new each run): each stage's `output/`, and the code those stages write into `app/`

Status is whatever exists: a stage is complete when its `output/` holds a report and any `check.md` beside it says pass.

Superseded: `_archive/laravel-rust-store-plan.md` (the earlier prose plan; kept for history, never read as current).
