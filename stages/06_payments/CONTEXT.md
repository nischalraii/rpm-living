# 06_payments — confirm money, stock, receipt

One job: a gateway-verified payment turns a pending order into a paid one, exactly once.

This stage is the money path. Nothing real ships before it passes.

## Inputs

- Working (this run): `../05_checkout/output/report.md` (trait, `gateway_ref` set, env keys)
- Reference (every run): `../../_shared/payments.md` — the COD, eSewa and Khalti confirmation rules
- Reference (every run): `../../_shared/data-model.md` — invariants 3, 4, 5
- Reference (every run): `../../_shared/conventions.md` (idempotency, transactions, queued mail)

Do NOT load: the storefront, cart or checkout stages.

## Process

1. eSewa return handler: read the Base64 `data` parameter, decode, verify its signature, then call the transaction status API with product code, total amount and `transaction_uuid`. Only then treat it as paid.
2. Khalti return handler: take `pidx`, call the lookup API, require `status = Completed`. Ignore the callback's own `status` string for anything but routing.
3. On confirmed payment, in one transaction: `pending`/`awaiting_payment → paid`, set `paid_at` and `gateway_txn_id`, decrement stock per line (variant if set) with a guard that stock cannot go negative. An order already `paid` is left alone.
4. Amount check: gateway-reported amount must equal `orders.total_paisa`. Mismatch → log an alert, change nothing, show the customer a "contact us" page.
5. Idempotency: `gateway_ref` unique plus a status guard. A reloaded return URL is a no-op.
6. Entry point for COD: admin action (stage 07) reuses the same paid-transition function — one implementation, three callers.
7. Queue the receipt (order number, items with size labels, totals in NPR) and the admin notice. Mail failure must not roll back the paid order.
8. Tests: eSewa success with a valid signature + status API pays once; bad signature rejected; status API says not-paid → stays pending; Khalti lookup Completed pays once, Pending does not; wrong amount changes nothing; replay is a no-op; stock decrements exactly once; receipt queued.

## Outputs

- Return handlers, verification clients, the paid-transition function, mail classes and tests inside `app/`.
- `output/report.md` — verification method per gateway, idempotency key, amount-mismatch behaviour, and the manual test record (sandbox credentials used, transaction ids seen, what the database looked like before and after).

## Check

```
cd app && cargo test
```

Require payment tests green, then one manual sandbox run per enabled method: pay with an eSewa sandbox account (or Khalti test merchant), and confirm in the database that the order is `paid`, `paid_at` is set, stock dropped by the ordered quantity, and reloading the return URL changed nothing. Write `check.md`: `pass` or `fail: <why>`. No keys → `fail: no sandbox credentials`; do not pass on the automated half alone.
