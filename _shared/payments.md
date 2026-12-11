# Payments — Nepal

Three methods, all from the prototype: **cash on delivery**, **eSewa ePay v2**, **Khalti KPG-2**. No card acquiring, no Stripe.

Laravel Rust has no payments module. This is application code: the framework HTTP client, `hmac`/`sha2`/`base64` for eSewa, a small JSON client for Khalti.

## COD

Order is written `pending`, paid at the door. Admin marks `paid` + `fulfilled` on collection. No gateway, no verification — the risk is operational, not technical.

## eSewa ePay v2 — signed form POST, then status API

- Endpoint (test): `https://rc-epay.esewa.com.np/api/epay/main/v2/form`, product code `EPAYTEST`.
- Endpoint (live): `https://epay.esewa.com.np/api/epay/main/v2/form`.
- Fields, all required: `amount`, `tax_amount`, `product_service_charge`, `product_delivery_charge`, `total_amount` (= their sum), `transaction_uuid`, `product_code`, `success_url`, `failure_url`, `signed_field_names`, `signature`. Unused charges go as `0`.
- Amounts in **rupees with two decimals** — convert from stored paisa at the boundary.
- Signature: string `total_amount=<v>,transaction_uuid=<v>,product_code=<v>` in exactly the order given by `signed_field_names`, HMAC-SHA256 with the merchant secret, **Base64** encoded.
- The customer is redirected back to `success_url` with a Base64 `data` parameter containing the result and its own signature. Decode it, verify, then **confirm with the status API** (`/api/epay/transaction/status/` with product code, total amount, transaction uuid) before marking paid.
- No response within ~5 minutes: poll the status API.

## Khalti KPG-2 — JSON initiate, redirect, lookup

- Initiate: `POST https://khalti.com/api/v2/epayment/initiate/`, header `Authorization: Key <secret>`.
- Body: `return_url`, `website_url`, `amount` (**paisa**), `purchase_order_id`, `purchase_order_name`, `customer_info`.
- Response: `pidx` and `payment_url` → redirect the customer.
- Return: `GET return_url?pidx=…&status=…` — the callback is a **signal, not proof**.
- Lookup: `POST https://khalti.com/api/v2/epayment/lookup/` with `pidx` → require `status = Completed` and the amount to match the order.

## Rules that are not negotiable

- **A redirect is not a payment.** Both gateways require a server-to-server status/lookup call before `paid`.
- **Amount check**: the gateway-reported amount must equal `orders.total_paisa`; mismatch is an alert, never a silent pass.
- **Idempotent**: `gateway_ref` unique; a replayed callback or a double-clicked retry is a no-op.
- **Server prices only**: totals come from the database, never from the request.
- **One transaction**: status change and stock decrement together.
- **Keep the secret server-side**; only the signed field set goes to the browser.
- Receipt mail is queued after commit; mail failure must not roll back a paid order.

## Environment

| Key | Where from |
|---|---|
| `ESEWA_PRODUCT_CODE` | `EPAYTEST` in sandbox; merchant code live |
| `ESEWA_SECRET_KEY` | eSewa merchant dashboard |
| `ESEWA_BASE_URL` | `https://rc-epay.esewa.com.np` (test) |
| `KHALTI_SECRET_KEY` | `test_…` / `live_…` from admin.khalti.com |
| `KHALTI_BASE_URL` | `https://khalti.com` |
| `SHIPPING_STANDARD_PAISA` / `SHIPPING_EXPRESS_PAISA` | from the prototype: free standard over threshold, express NPR 2,700 |

## Gateway boundary

One trait (`initiate`, `verify`) with three implementations (cod, esewa, khalti) and a fake. Stages 05–06 test against the fake; one manual sandbox run each is required before stage 06 passes.
