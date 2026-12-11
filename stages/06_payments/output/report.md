# Stage 06 — payments

Status: automated work done; **check fails**. No sandbox credentials exist in
the workspace, so the required manual payment run could not be performed. See
`check.md`.

## Verification method per gateway

### eSewa ePay v2

1. `GET /checkout/success?data=<base64>` — `payments/returns.rs` Base64-decodes
   the bundle into `EsewaCallback` and finds the order by `transaction_uuid`.
2. The callback's `signature` is checked before any provider call: fields named
   by `signed_field_names` become `name=value` pairs joined by commas, HMAC-SHA256
   with `ESEWA_SECRET_KEY`, Base64, compared with `Mac::verify_slice`. A missing
   or wrong signature, a different `product_code`, or a `transaction_uuid` that
   does not name the order is `Invalid`; nothing changes.
3. Only then: `GET {ESEWA_BASE_URL}/api/epay/transaction/status/` with
   `product_code`, `total_amount` (expected rupees) and `transaction_uuid`.
4. Paid only when the status API says `status = COMPLETE` **and** its
   `total_amount` equals `orders.total_paisa`. The API's `transaction_code`
   becomes `gateway_txn_id`.

### Khalti KPG-2

1. `GET /checkout/success?pidx=…&status=…` — the order is found by
   `orders.gateway_ref = pidx`; the callback's `status` string is never trusted.
2. `POST {KHALTI_BASE_URL}/api/v2/epayment/lookup/` with
   `Authorization: Key <KHALTI_SECRET_KEY>` and `{ "pidx": … }`.
3. Paid only when the lookup says `status = Completed` **and** its
   `total_amount` (paisa) equals `orders.total_paisa`. `transaction_id` becomes
   `gateway_txn_id`.

### COD

`/checkout/success?order=…` renders the confirmation for a pending order; no
gateway call and no status change. Stage 07 will call the same paid transition
when the courier collects the cash.

Provider/network failures (unreachable, non-2xx, unreadable body) return
`NotPaid` and leave the order pending; they are logged with the order number.

## The paid transition (`payments/paid.rs`)

`mark_paid(order_id, gateway_txn_id)` is the only function that moves an order
to paid. In one `db::transaction`:

1. Load the order. `paid`/`fulfilled` → return `already_paid = true`, touch
   nothing. `cancelled` → error.
2. Load the item snapshots.
3. For each item, decrement the variant's stock when a variant is set, else the
   product's stock, guarded by `stock >= quantity`; `affected == 0` aborts the
   transaction. A deleted product has no row to decrement and is skipped.
4. Set `status = paid`, `paid_at = now`, `gateway_txn_id`.

Only after the commit, queue `OrderReceipt` to the customer and
`AdminOrderNotice` to `ADMIN_EMAIL`. A mail error is logged and does not undo
the paid order.

## Idempotency key

`orders.gateway_ref` is now unique (migration
`2026_12_11_100900_add_unique_gateway_ref_to_orders_table`; SQLite permits
repeated NULLs). The status guard makes a replayed return URL a no-op: the
handler returns the confirmation before calling the provider again, so stock is
decremented and mail queued exactly once. Verified by the first test, which
requests the same success URL twice and checks stock and receipt count.

## Amount-mismatch behaviour

Log `error!` with order number, expected and reported paisa; change nothing;
render `CheckoutReturn` with `outcome = "mismatch"` and a "contact us" block
(`concierge@rpmliving.com.np`, `+977 1 4410000`, no re-payment prompt).
Tested for both gateways.

## Endpoints and files

| Piece | File |
|---|---|
| Callback decoding / signature | `src/payments/returns.rs` |
| Status + lookup verification | `src/payments/verify.rs` |
| Paid transition, stock, mail queue | `src/payments/paid.rs` |
| Receipt and admin mailables | `src/mail.rs` |
| Return handlers | `src/http/handlers/checkout.rs` (`success`, `failure`) |
| Return page | `resources/js/pages/CheckoutReturn.tsx` (success / failure / mismatch) |

`testing.rs` sets a known `ESEWA_SECRET_KEY` / `KHALTI_SECRET_KEY` for tests
only. Tests fake the provider HTTP with `laravel::http::client::fake()` and mail
with `laravel::mail::fake()`; no request leaves the process.

## Tests (`tests/payments.rs`, 7)

1. valid eSewa signature + `COMPLETE` status pays once, sets `paid_at` and
   `gateway_txn_id`, decrements stock 5→3, queues both mails; replay leaves
   status, stock and receipt count unchanged
2. bad eSewa signature rejected; order pending, stock unchanged, no mail
3. status API `NOT_COMPLETE` changes nothing
4. eSewa amount mismatch changes nothing and shows the contact page
5. Khalti lookup `Completed` pays once and decrements stock
6. Khalti lookup `Pending` changes nothing
7. Khalti amount mismatch changes nothing

Full suite: **39 passed, 0 failed** (api 1, cart 8, checkout 9, payments 7,
schema 6, storefront 7, welcome 1). `cargo fmt --check` clean; `npm run check`
clean (28 files, no type/lint errors).

## Manual sandbox record — not performed

- Credentials used: none. `ESEWA_SECRET_KEY` and `KHALTI_SECRET_KEY` are empty
  in `.env`; `PAYMENTS_FAKE` therefore remains true and neither wallet is
  enabled.
- Transactions seen: none.
- Database before/after: not recorded — no real payment was attempted.

To finish the stage: set both secrets and `PAYMENTS_FAKE=false`, pay once with
an eSewa sandbox account (`EPAYTEST`) and once with a Khalti test merchant,
then record order status, `paid_at`, `gateway_txn_id`, stock before/after, and
the reloaded return URL for each in this section.

## Note on the fake gateway in development

While `PAYMENTS_FAKE=true`, the fake still redirects a wallet order to
`/checkout/success?order=…&fake=1`. Stage 06's handler cannot verify that
against a provider, so following the fake redirect shows the failure page while
the order stays `pending`. Nothing is ever marked paid without verification.
