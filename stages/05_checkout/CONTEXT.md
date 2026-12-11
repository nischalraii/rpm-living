# 05_checkout — address, delivery, payment review

One job: the prototype's three checkout steps become a real flow that ends at a `pending` order and a gateway redirect.

## Inputs

- Working (this run): `../04_cart/output/report.md` (what checkout receives, in what shape)
- Reference (every run): `../../frontend/CONTEXT.md` (checkout screens' source lines)
- Reference (every run): `../../_shared/payments.md` — the COD, eSewa and Khalti initiation steps
- Reference (every run): `../../_shared/data-model.md` (order columns, addresses, statuses, paisa)
- Reference (every run): `../../_shared/decisions.md` — D1 (three methods), D2 (guest allowed), D4 (keys may be absent), D7 (paisa)

Do NOT load: the admin or account stages, or stage 06's contract — confirmation rules are already in `payments.md`.

## Process

1. Three steps, each its own route so back/refresh works: `/checkout/delivery` (address → `/checkout/delivery-method` or a delivery step), `/checkout/payment` (method + review), then the gateway.
2. Address form matches the prototype's fields: label, recipient, phone, address line, city, zone (Bagmati/Kathmandu Metro, Lalitpur Urban, Pokhara Valley…), postal code. Signed-in users can pick a saved address — read `addresses` if the table exists by then, otherwise keep the form manual and note it.
3. Delivery methods from the prototype: standard (free over threshold) and express (NPR 2,700). Rates from configuration, not hardcoded in the page.
4. On confirm: re-resolve the cart, recompute totals in paisa, write the order + item snapshots in one transaction, then hand off to the gateway trait.
   - `cod`: order stays `pending`, straight to the confirmation page.
   - `esewa`: build the signed field set, render the auto-submit form, store `gateway_ref = transaction_uuid` first.
   - `khalti`: initiate, store `pidx` as `gateway_ref`, redirect to `payment_url`.
5. Success/failure return URLs land on thin handler pages that hand off to stage 06's verification — they must not mark anything paid.
6. Gateway behind the trait: `cod`, `esewa`, `khalti` implementations plus a fake that records what it was asked to charge. Tests use the fake.
7. Tests: totals sent to the gateway equal `orders.total_paisa`; a tampered client value is ignored; pending order + snapshots written; empty cart blocked; COD skips the gateway; validation errors on phone/address; express delivery adds its rate.

## Outputs

- Gateway trait + three implementations + fake, checkout routes, three step pages, tests inside `app/`.
- `output/report.md` — trait signature, the exact eSewa field set and signature string produced (with the test product code), Khalti initiate body, and confirmation that no amount ever comes from the request body.

## Check

```
cd app && cargo test
```

Require checkout tests green with the fake gateway. If `ESEWA_SECRET_KEY` or `KHALTI_SECRET_KEY` exists, do one sandbox initiation of each and record the resulting URL in the report. Write `check.md`: `pass` or `fail: <why>`.
