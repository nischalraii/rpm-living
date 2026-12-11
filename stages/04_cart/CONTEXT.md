# 04_cart — session cart, server totals

One job: a cart a guest can fill, edit and trust, with size variants and totals computed on the server.

## Inputs

- Working (this run): `../03_storefront/output/report.md` (the TODOs left for this stage, page paths)
- Reference (every run): `../../frontend/CONTEXT.md` (cart screen's source lines, shared shell)
- Reference (every run): `../../_shared/data-model.md` (products, variants, paisa, stock)
- Reference (every run): `../../_shared/conventions.md` — "a price from the client is a claim, not a fact"
- Reference (every run): `../../_shared/decisions.md` — D5 (size variants), D7 (paisa)

Do NOT load: `payments.md`, the admin or account stages.

## Process

1. Cart state is `(product_id, variant_id, quantity)` in the session, nothing else. Guests and signed-in users share the shape; no merge logic in v1.
2. Re-resolve on every render: current price, name, active flag, and stock from the **variant** when one is set, else the product. Drop lines that vanished or went inactive, and say why.
3. Routes: `POST /cart/items`, `PATCH /cart/items/{line}`, `DELETE /cart/items/{line}`, `GET /cart`. Header badge shows item count.
4. Quantity: ≥1, ≤ available stock; exceeding stock is rejected with a message, never silently clamped. The same product in two sizes is two lines.
5. Port the prototype's cart screen: line items, quantity steppers, remove, "Order Summary" with subtotal, delivery line, total, and the promo-code field — that field is **inert** in v1 (scope excludes discounts); render it disabled with a note rather than pretending.
6. Totals come from stage 02's function. No arithmetic in React.
7. Tests: add/update/remove; two sizes of the helmet are distinct lines; a price change in the database shows up in the cart; inactive product dropped; quantity beyond stock rejected; empty-cart screen; totals match the function; free-shipping threshold applies.

## Outputs

- Cart service, routes, the cart screen and tests inside `app/`.
- `output/report.md` — routes, session keys, the stock-limit rule as implemented, the shipping-threshold logic, and exactly what checkout receives.

## Check

```
cd app && cargo test
```

Require cart tests green, then in the dev server add the helmet (size L) and the gloves, change a quantity, remove one, and confirm the displayed total equals the summed server prices in paisa converted once for display. Write `check.md`: `pass` or `fail: <why>`.
