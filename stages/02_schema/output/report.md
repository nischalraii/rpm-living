# Stage 02 — schema, models, totals, seed

Status: done. Check: `check.md` says pass.

## What exists now

### Migrations (`app/database/migrations/`)

| File | Table |
|---|---|
| `2026_12_11_100000_create_products_table.rs` | `products` — slug unique, category, `price_paisa`, `stock`, `colorway`, `is_active`, image path |
| `2026_12_11_100100_create_product_variants_table.rs` | `product_variants` — cascade FK, unique `(product_id, size)` |
| `2026_12_11_100200_add_account_fields_to_users_table.rs` | `users.is_admin` (default false), `users.phone` (nullable) |
| `2026_12_11_100300_create_addresses_table.rs` | `addresses` — one default flag, cascade on user delete |
| `2026_12_11_100400_create_payment_methods_table.rs` | `payment_methods` — display-only kind/label/masked ref |
| `2026_12_11_100500_create_wishlists_table.rs` | `wishlists` — unique `(user_id, product_id)` |
| `2026_12_11_100600_create_saved_vehicles_table.rs` | `saved_vehicles` |
| `2026_12_11_100700_create_orders_table.rs` | `orders` — guest `user_id` nullable, number unique, three paisa totals, gateway refs, status |
| `2026_12_11_100800_create_order_items_table.rs` | `order_items` — snapshotted name/label/price, nullable product and variant |

Money columns are `INTEGER` in SQLite: `products.price_paisa`, `orders.subtotal_paisa`,
`orders.shipping_paisa`, `orders.total_paisa`, `order_items.unit_price_paisa`.

### Models and factories (`app/src/models/`)

`Product`, `ProductVariant`, `Order`, `OrderItem`, `Address`, `PaymentMethod`,
`Wishlist`, `SavedVehicle`, and `User` (extended). Shared column values live in
`values.rs`: `Category`, `Size`, `DeliveryMethod`, `PaymentKind`, `OrderStatus`.
Every model has a factory; `ProductFactory` has `inactive()` and `priced_at()`,
`UserFactory` has `admin()` and `unverified()`.

`User.id` changed from `u64` to `i64`. Every key in the schema is a 64-bit
integer column, and the relationships rejected a `u64` user key against `i64`
foreign keys. Authenticatable's `Id` is an associated type, so the change is
contained.

### The one money implementation (`app/src/orders/totals.rs`)

```rust
pub struct OrderLine { pub unit_price_paisa: i64, pub quantity: i64 }
pub struct Totals { pub subtotal_paisa: i64, pub shipping_paisa: i64, pub total_paisa: i64 }

pub fn line_total_paisa(unit_price_paisa: i64, quantity: i64) -> i64
pub fn subtotal_paisa(lines: &[OrderLine]) -> i64
pub fn shipping_paisa(subtotal_paisa: i64, method: DeliveryMethod) -> i64
pub fn totals(lines: &[OrderLine], method: DeliveryMethod) -> Totals
```

Re-exported from `app::orders`. Stages 04–06 call these; no other code computes
money.

Rates come from `app/src/config/shipping.rs`, so they are env-controlled:

| Key | Default | Means |
|---|---|---|
| `SHIPPING_STANDARD_PAISA` | `25000` | NPR 250 standard delivery below the threshold |
| `SHIPPING_EXPRESS_PAISA` | `270000` | NPR 2,700 express courier, always charged |
| `FREE_SHIPPING_THRESHOLD_PAISA` | `5000000` | standard delivery free from NPR 50,000 |

The prototype contradicts itself: the cart adds NPR 2,700, while the delivery
step shows express as FREE. Proceeding on: express is always NPR 2,700 and the
free-shipping threshold applies to standard only. Recorded in `_shared/decisions.md` (D11).

### Seed (`app/database/seeders/mod.rs`)

Reads `frontend/catalogue.json` embedded at compile time (`include_str!`), so a
deployed binary seeds without the workspace checkout. Images are copied from
`frontend/assets/images/` into `app/storage/app/public/products/<slug>.jpg`;
`featured_image_path` stores `products/<slug>.jpg`.

- 8 active catalogue products, all in paisa, verified below.
- 2 inactive products (`rpm-track-day-leathers`, `carbon-lever-guard`).
- Admin: `admin@rpmliving.com.np`. Password comes from `ADMIN_PASSWORD`; when it
  is empty the seeder prints a random one once. The local `.env` sets
  `ADMIN_PASSWORD=admin-password`; `.env.example` leaves it empty.
- Demo customer `demo@rpmliving.com.np` (password `password`) with a default
  Kathmandu home address.

Products seeded:

| slug | category | price_paisa |
|---|---|---|
| apex-carbon | helmets | 4,850,000 |
| heritage-waxed-riding-jacket | gear | 3,600,000 |
| akrapovic-slip-on-exhaust-ktm-390 | parts | 8,400,000 |
| brembo-cnc-master-cylinder | parts | 3,250,000 |
| kevlar-moto-riding-gloves | gear | 1,250,000 |
| ohlins-rear-monoshock-re-650 | parts | 11,500,000 |
| biltwell-moto-2-0-goggles | accessories | 980,000 |
| motul-300v-factory-line-15w50-4l | maintenance | 1,420,000 |

Helmet variants seeded: S 4, M 7, L 5, XL 2.

### Catalogue change

`products.description` is required but `catalogue.json` had no descriptions.
Added a `description` per product to `frontend/catalogue.json` (one short
factual sentence each, drawn from the prototype's product data). Slug, prices
and images are untouched.

## Tests (`app/tests/schema.rs`)

- line total in paisa
- total = subtotal + shipping
- standard delivery is free only at the threshold
- express keeps its rate above the threshold
- unique `(product_id, size)` rejects a duplicate
- seeded catalogue has 8 active products, helmet has 4 variants, 2 inactive,
  and `apex-carbon.price_paisa = 4_850_000`

`cargo test`: 8 passed, 0 failed (6 new + the 2 scaffold tests). Seed run:
`laravel migrate:fresh --seed` — 12 migrations, seeded in 9.95 s.

## Deviations

- `User.id` is now `i64` (see above) — the only change to scaffold code beyond
  the users migration.
- Two inactive products are not in the catalogue JSON; they are written in the
  seeder so the admin stage has an inactive state to show.
- The seeder is re-runnable (`first_or_create` on slug/email/address) rather
  than assuming a fresh database.
