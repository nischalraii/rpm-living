# Stage 04 — session cart

Status: done. Check: `check.md` says pass.

## Routes

| Method | Path | Handler | Result |
|---|---|---|---|
| GET | `/cart` | `cart::show` | Cart page (empty state included) |
| POST | `/cart/items` | `cart::add` | Adds one line or raises an existing line's quantity, then redirects back |
| PATCH | `/cart/items/{line}` | `cart::update` | Sets a line's quantity, redirects to `/cart` |
| DELETE | `/cart/items/{line}` | `cart::remove` | Removes the line, redirects to `/cart` |

`{line}` is the line's position in the **resolved** cart (the order the page
rendered), mapped back to its `(product_id, variant_id)` pair inside the handler.

## Session keys

- `cart` — `Vec<CartLine>` where
  `CartLine { product_id: i64, variant_id: Option<i64>, quantity: i64 }`.
  That is the only cart state stored. No prices, names or stock are persisted.
- `cart_error` — flashed for one request when an add/update is refused.
- Shared with every Inertia page: `cart_count` (sum of quantities, powers the
  header badge) and `cart_error` (rendered as a banner above the page).

The service lives in `src/cart/mod.rs`; handlers in
`src/http/handlers/cart.rs`; the page is `resources/js/pages/Cart.tsx`,
ported from prototype lines 1313–1400.

## Re-resolution

Every render re-reads `products` and `product_variants` for the stored ids and
drops lines whose product vanished, went inactive, or whose variant no longer
belongs to the product. Each drop appends a plain-language notice, which the
page shows above the lines. Prices, names, images and stock always come from
the database.

## Stock-limit rule as implemented

- Quantity is at least 1. A missing quantity means 1.
- Available stock is the **variant's** stock when a size is stored, otherwise
  `products.stock`.
- `add` sums the requested quantity with the existing line for the same
  `(product, variant)` pair. If the sum exceeds available stock the whole add is
  refused: `cart_error` is flashed and the cart is left untouched.
- `update` refuses a quantity above available stock the same way. It is never
  silently clamped.
- A line whose stored quantity already exceeds stock (stock changed after it was
  added) is kept and flagged in `notices` — "Only N of X left" — and the
  quantity stepper stops at the limit.
- If a line's stock is zero, the cart keeps showing it; checkout (stage 05) must
  re-check before writing an order.

## Shipping-threshold logic

The cart is a pre-checkout estimate, so it calls the stage 02 function with
`DeliveryMethod::Standard`:

- subtotal ≥ `FREE_SHIPPING_THRESHOLD_PAISA` (NPR 50,000) → shipping 0, shown FREE
- otherwise `SHIPPING_STANDARD_PAISA` (NPR 250)
- `total = subtotal + shipping`, all in integer paisa

Express (NPR 2,700) is a checkout choice and is not shown in the cart.

## What checkout receives

Checkout should call the same `cart::resolve` (not the session directly) and
receive: the resolved lines (product id, variant id, current unit price, size,
quantity, stock), `subtotal_paisa`, `shipping_paisa`, `total_paisa` and
`item_count`, all integers. Nothing money-related arrives from the client;
stage 05 recomputes with the customer's chosen delivery method before writing
`orders`.

## Cart screen changes from the prototype

- The prototype's "Estimated VAT (13%) — NPR 2,700" line is **not** reproduced:
  the store has no VAT and that figure was the hardcoded express fee in disguise.
  The delivery line now shows the real shipping charge or FREE.
- A disabled promo-code field with a note replaces nothing (the prototype cart has
  no promo field); discounts are out of scope and the field is inert, as required.
- Added the notices block, plus disabled state on the quantity buttons at the
  stock limits.
- "Proceed to Checkout" points at `/checkout/delivery` (stage 05) and carries a
  title saying so.
- Header cart badge is now live from `cart_count`.

## Tests (`tests/cart.rs`)

1. adding the helmet in L puts one line with quantity 2 in the cart
2. two sizes of the helmet are two distinct lines
3. a database price change shows up in the cart (4,850,000 → 5,000,000)
4. an inactive product is dropped, with one notice
5. adding beyond stock is rejected with `cart_error`, and the quantity stays
6. empty cart renders its own screen with 0 items
7. totals and the free-shipping threshold: 6,100,000 → free; 1,250,000 → +25,000
8. a line can be patched to quantity 3 and then deleted

`cargo test`: 23 passed, 0 failed (8 cart, 7 storefront, 6 schema, 2 scaffold).
`npm run check` and `cargo fmt --check`: clean.

## Manual dev-server check

With a cookie jar against the running dev server (CSRF token from the
`XSRF-TOKEN` cookie):

- added the helmet size L, then the gloves → badge 2, subtotal 6,100,000,
  shipping 0, total 6,100,000
- patched line 0 to quantity 2, deleted line 1 → badge 2, one line
  (helmet L ×2, 9,700,000 paisa), shipping 0, total 9,700,000 → displayed
  **NPR 97,000**
- line sums equalled the subtotal, and `subtotal + shipping == total`

The rendered page props were inspected directly. The populated cart was **not**
captured as a screenshot: the headless browser starts a new session, and the
curl session cookie cannot be handed to it. The visual follows the stage 03
shell and the prototype's cart markup, but it has not been seen in a browser.
