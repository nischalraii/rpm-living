# Stage 05 — checkout

Status: done. Check: `check.md` says pass.

## Flow and routes

| Method | Path | Handler | Result |
|---|---|---|---|
| GET | `/checkout/delivery` | `checkout::delivery_form` | Address form (label, recipient, email, phone, street, city, zone, postal) |
| POST | `/checkout/delivery` | `checkout::store_delivery` | Validates, stores the address in the session, → `/checkout/delivery-method` |
| GET | `/checkout/delivery-method` | `checkout::delivery_method_form` | Standard vs express, with configured rates |
| POST | `/checkout/delivery-method` | `checkout::store_delivery_method` | Stores the choice, → `/checkout/payment` |
| GET | `/checkout/payment` | `checkout::payment_form` | Method choice and the server-computed review |
| POST | `/checkout/payment` | `checkout::confirm` | Re-resolves the cart, writes order + items, starts the gateway |
| GET | `/checkout/success` | `checkout::success` | Thin landing page; **never marks paid** |
| GET | `/checkout/failure` | `checkout::failure` | Thin landing page; **never marks paid** |

Each step is its own route, so refresh and back work. Later steps redirect to
`/checkout/delivery` when no address is stored, and to `/cart` when the cart is
empty.

## Server-side totals

`confirm` reads only `payment_method` from the request. It calls `cart::resolve`
(never the session directly for money), recomputes with
`orders::totals::totals(lines, delivery_method)`, and writes those integers.
A client-supplied `total_paisa`, `amount` or `shipping_paisa` is not part of the
input struct and is ignored; the test sends all three and the order still
totals 6,100,000 paisa.

`delivery.delivery_method` (session) decides standard vs express. Rates come
from `src/config/shipping.rs`, not the page:

- standard: free at/above `FREE_SHIPPING_THRESHOLD_PAISA` (NPR 50,000), else NPR 250
- express: `SHIPPING_EXPRESS_PAISA` (NPR 2,700), always charged

## Order write

One `laravel::db::transaction` writes the `orders` row and every `order_items`
snapshot (`product_name`, `variant_label` = `Size L`, `unit_price_paisa`,
`quantity`). `orders.number` is `RPM-YYYY-NNNNNN` from `orders::next_number`,
which checks the unique column before returning.

Status is `pending` for all three methods; this stage never writes `paid`.
`gateway_ref` is set before initiation for eSewa (`transaction_uuid` = order
number) and after initiation for Khalti (`pidx`). COD leaves it null.

`user_id` is null: guest checkout, as D2 allows. Saved-address selection is
deferred because authentication arrives in stage 08; the form is manual and an
email field was added so the receipt has an address (the prototype form omits
it but `orders.email` is required).

The cart and checkout session keys are cleared after a successful hand-off.

## Gateway trait

```rust
pub trait PaymentGateway: Send + Sync {
    fn initiate<'a>(
        &'a self,
        order: &'a Order,
        returns: &'a ReturnUrls,
    ) -> BoxFuture<'a, PaymentInitiation>;
}

pub enum PaymentInitiation {
    Cod,
    Form { action: String, fields: Vec<(String, String)> },
    Redirect { url: String, reference: Option<String> },
}
```

Implementations: `CodGateway`, `EsewaGateway`, `KhaltiGateway`, `FakeGateway`.
`gateway_for(kind)` returns COD always, the fake while `PAYMENTS_FAKE=true`
(the default), and a real wallet otherwise. The fake records each charge in
`fake_charges()` for assertions.

`Redirect.reference` carries Khalti's `pidx`; `confirm` stores it as
`gateway_ref` only for Khalti, so it does not overwrite eSewa's
`transaction_uuid`.

## eSewa field set

`EsewaGateway` posts to `{ESEWA_BASE_URL}/api/epay/main/v2/form`. Rupees with
two decimals (`paisa / 100`, remainder padded). Fields, in this order:

```
amount=61000.00
tax_amount=0
product_service_charge=0
product_delivery_charge=0
total_amount=61000.00
transaction_uuid=RPM-2026-000001
product_code=EPAYTEST
success_url=<APP_URL>/checkout/success
failure_url=<APP_URL>/checkout/failure
signed_field_names=total_amount,transaction_uuid,product_code
signature=Base64(HMAC-SHA256(secret,
  "total_amount=61000.00,transaction_uuid=RPM-2026-000001,product_code=EPAYTEST"))
```

The exact signature bytes depend on the merchant secret, which is not in this
workspace (`ESEWA_SECRET_KEY` absent). `esewa_signature()` produces the message
string above and Base64-encodes the HMAC; the numbers shown are the test cart
(helmet L + gloves, free standard shipping).

## Khalti initiate body

`POST {KHALTI_BASE_URL}/api/v2/epayment/initiate/` with
`Authorization: Key <KHALTI_SECRET_KEY>`:

```json
{
  "return_url": "<APP_URL>/checkout/success",
  "website_url": "<APP_URL>",
  "amount": 6100000,
  "purchase_order_id": "RPM-2026-000001",
  "purchase_order_name": "RPM LIVING order RPM-2026-000001",
  "customer_info": {
    "name": "Siddhartha Thapa",
    "email": "siddhartha@example.com",
    "phone": "+977 9800000000"
  }
}
```

`pidx` becomes `orders.gateway_ref`; `payment_url` is the browser redirect.
Amount is paisa, straight from `orders.total_paisa`.

## Return pages

`/checkout/success` and `/checkout/failure` only read the order by number and
render a page. They make no writes, so a forged return parameter cannot mark
anything paid; stage 06 adds the status/lookup verification.

## Tests (`tests/checkout.rs`, 9)

1. COD writes a `pending` order with both item snapshots and correct totals
2. COD never starts a gateway charge
3. the gateway receives `orders.total_paisa`; tampered `total_paisa`/`amount` are ignored; eSewa's `gateway_ref` is the order number
4. an empty cart cannot check out and writes no order
5. invalid address fields redirect back with `checkout_error`
6. a valid address stores the delivery and moves to the method step
7. express adds NPR 2,700 and total = subtotal + shipping
8. the review page recomputes express totals (6,370,000)
9. later steps require an address

## Other changes found while building this stage

- `payments/mod.rs` did not compile: `Config::section` returns `&T`, so the
  `From<Payments>` impls became `From<&Payments>` (fields cloned).
- `orders/totals.rs` already bound `config` before `section`, which is why its
  version compiled.
- The stage 02 `order_items` migration inferred the foreign table `variants`
  from `variant_id` (`constrained()` pluralises the column). It now references
  `product_variants` explicitly. The checkout tests insert order items, which is
  how the bad key was found.

## Verification

`cargo test`: 32 passed, 0 failed — api 1, cart 8, checkout 9, schema 6,
storefront 7, welcome 1.
`cargo fmt --check`: clean. `npm run check`: all 28 files formatted, no type or
lint errors.

Sandbox initiation was **not** run: neither `ESEWA_SECRET_KEY` nor
`KHALTI_SECRET_KEY` exists in the workspace, so `PAYMENTS_FAKE` stays true
(D4). When the keys are supplied, set `PAYMENTS_FAKE=false` and repeat one
initiation per wallet for stage 06.

The checkout pages were type-checked but not viewed in a browser; the populated
flow was exercised through the HTTP tests only.
