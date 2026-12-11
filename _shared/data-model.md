# Data model

Canonical schema. Migrations implement this table; nothing else defines it.

All money is `INTEGER` **paisa** (NPR × 100). No floats.

Stage 10 adds `carts`/`cart_lines`; stage 11 adds `hero_slides`, `nav_items`, `home_sections`. Their columns live in `access.md` (cart) and `cms.md` (CMS) — the canonical homes for those shapes — and are summarised here so the whole schema stays readable in one place.

## carts / cart_lines (stage 10)

One cart per user. The session cart remains the guest cart; while signed in the database cart is authoritative and the session cart is cleared at login after merging.

| Table | Columns |
|---|---|
| carts | id, user_id fk unique, timestamps |
| cart_lines | id, cart_id fk cascade, product_id fk, variant_id fk nullable, quantity > 0, timestamps; one line per (cart_id, product_id, variant_id), enforced in code (SQLite treats NULL variants as distinct in a unique index) |

## hero_slides / nav_items / home_sections (stage 11)

Homepage CMS. Every row: `position` integer, `is_active` boolean (the publish toggle — hidden rows never leave the server), timestamps. Full shapes in `cms.md`.

| Table | Columns |
|---|---|
| hero_slides | id, image_path (local `home/`), eyebrow nullable, title, subtitle nullable, cta_label nullable, cta_url nullable (path or http(s)), position, is_active |
| nav_items | id, label, url (path or http(s)), audience `all` \| `guests` \| `members`, position, is_active |
| home_sections | id, kind `product_row` \| `category_row` \| `text_block`, title nullable, eyebrow nullable, position, is_active, product_source nullable (`newest` \| `category` \| `manual`), category nullable, product_ids nullable (comma list, manual rows), limit nullable, text nullable (plain text only), cta_label nullable, cta_url nullable |

## products

| Column | Type | Rules |
|---|---|---|
| id | integer pk | |
| name | text | required, ≤ 120 |
| slug | text unique | from `frontend/catalogue.json` |
| category | text | `helmets` \| `gear` \| `parts` \| `accessories` \| `maintenance` |
| description | text | required |
| price_paisa | integer | required, > 0 |
| colorway | text nullable | e.g. `Matte Carbon / Tan Leather` |
| is_active | boolean | default true |
| featured_image_path | text | local path, seeded from `frontend/assets/images/` |
| created_at / updated_at | timestamps | |

## product_variants

Only the helmet has rows here. Colour is not a variant dimension (one colourway).

| Column | Type | Rules |
|---|---|---|
| id | integer pk | |
| product_id | integer fk → products | cascade |
| size | text | `S` \| `M` \| `L` \| `XL` |
| stock | integer | ≥ 0 |
| unique | (product_id, size) | |

A product with no variant rows sells against `products.stock`… which means products needs a `stock` column after all: **`products.stock` integer ≥ 0** for simple products; ignored when variants exist. Cart and checkout resolve stock from the variant when one is chosen.

## orders

| Column | Type | Rules |
|---|---|---|
| id | integer pk | |
| user_id | integer fk → users nullable | null for guest checkout |
| number | text unique | `RPM-2026-000123` |
| email | text | required |
| name | text | required |
| phone | text | required — delivery in Nepal runs on phone calls |
| address_line, city, zone, postal_code | text | from the saved-address shape |
| delivery_method | text | `standard` \| `express` |
| subtotal_paisa, shipping_paisa, total_paisa | integer | server-computed |
| currency | text | always `NPR` in v1 |
| payment_method | text | `cod` \| `esewa` \| `khalti` |
| status | text | `pending` \| `awaiting_payment` \| `paid` \| `fulfilled` \| `cancelled` |
| gateway_ref | text nullable, indexed | eSewa `transaction_uuid` / Khalti `pidx` |
| gateway_txn_id | text nullable | eSewa transaction code / Khalti transaction id |
| paid_at | timestamp nullable | set once |
| created_at / updated_at | timestamps | |

## order_items

| Column | Type | Rules |
|---|---|---|
| id | integer pk | |
| order_id | integer fk → orders | cascade |
| product_id | integer fk → products | nullable if product deleted |
| variant_id | integer fk → product_variants nullable | size chosen, if any |
| product_name | text | snapshot |
| variant_label | text nullable | snapshot, e.g. `Size M` |
| unit_price_paisa | integer | snapshot |
| quantity | integer | > 0 |

## addresses

| Column | Type | Rules |
|---|---|---|
| id, user_id fk | | owned by a user |
| label | text | `Home`, `Workshop`… |
| recipient, phone | text | required |
| address_line, city, zone, postal_code | text | required except postal_code |
| is_default | boolean | one per user |

## payment_methods

Display only — **never card numbers**. The prototype lists eSewa, Khalti and a Nabil Visa debit as saved items.

| Column | Type | Rules |
|---|---|---|
| id, user_id fk | | |
| kind | text | `esewa` \| `khalti` \| `card` |
| label | text | e.g. `Nabil Bank Visa Platinum` |
| masked_ref | text nullable | `•••• 4821` for a card label, wallet id otherwise |
| is_default | boolean | |

## wishlists

`(user_id, product_id)` unique, `created_at`. The prototype's "move to cart" is delete + add to cart.

## saved_vehicles

| Column | Type | Rules |
|---|---|---|
| id, user_id fk | | |
| make_model | text | e.g. `RE Continental GT 650` |
| year | integer nullable | |
| notes | text nullable | |

A list only — no fitment logic in v1.

## users

Existing table plus `is_admin` (boolean, default false), `phone` (nullable). One seeded admin.

## Invariants

1. `total_paisa = subtotal_paisa + shipping_paisa`.
2. Line total is `unit_price_paisa × quantity`; subtotal is their sum.
3. `paid`/`fulfilled` never returns to `pending` or `awaiting_payment`.
4. Stock (variant or product) never goes negative.
5. Money only moves to `paid` after a server-side gateway verification, never from a redirect parameter alone.
