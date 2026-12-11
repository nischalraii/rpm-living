# Stage 09 — limits, errors, release

Status: done. Check: `check.md` says pass. One real bug found and fixed on
the way (existing databases' `order_items.variant_id` foreign key), plus a
COD/account linkage fix the contract walk exposed.

## 1. Rate limits (`Throttle` middleware, cache-backed)

Framework `Throttle` counts per signed-in user or per guest IP in the
default cache store; over the limit the route returns 429 with
`Retry-After`/`X-RateLimit-*`. Separate buckets so actions don't share
counts. All wiring is in `src/routes/web.rs`.

| Route | Limit | Bucket |
|---|---|---|
| `POST /login` | 10/min and 50/hour | `login` |
| `POST /register` | 5/min and 20/hour | `register` |
| `POST /cart/items`, `PATCH`/`DELETE` lines | 30/min | `cart-writes` |
| `POST /checkout/delivery`, `/checkout/delivery-method` | 30/min | `checkout-steps` |
| `POST /checkout/payment` (order submit) | 5/min | `checkout-submit` |
| `GET /checkout/success`, `/checkout/failure` | 30/min | `gateway-returns` |

Tested in `tests/harden.rs` (login, register, cart, checkout submit,
gateway returns each trip at limit+1) and over HTTP (31st cart write → 429;
a 16-thread bad-login burst → five 429s, 302 otherwise; note a *sequential*
bad-login loop never trips 10/min because bcrypt takes ~3s per attempt,
slower than the refill — correct GCRA semantics, and the burst is the abuse
case that matters).

## 2. Error pages

- Inertia errors render the `Error` component (`resources/js/pages/Error.tsx`),
  now styled in the store layout/palette with per-status headings
  (403/404/419/429/500) and shop/home actions. Server-error detail is
  hidden: a 5xx shows only the generic heading, never the framework message.
- Non-Inertia (HTML) errors use standalone views in
  `resources/views/errors/` (404, 500, 4xx fallback) with the palette inlined
  as CSS, no external dependency beyond the same webfonts the app uses.
- No stack traces in production: outside `APP_DEBUG` the framework already
  renders failures as "Server Error" and this stage's pages show no detail.
  The 500 view test asserts no `panicked`/`backtrace` text. Production note
  in `PRODUCTION.md`: `APP_DEBUG=false` is mandatory.

## 3. Security pass

- **CSRF**: the framework web group (`StartSession` +
  `PreventRequestForgery`) covers every state-changing route; no exemptions
  were added. Verified over HTTP: `POST /cart/items` without a token → 403.
- **Session cookie**: framework defaults are HttpOnly, SameSite=Lax, and
  Secure exactly when `APP_URL` is https. `.env.example` now spells out
  `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=lax`, and leaves
  `SESSION_SECURE_COOKIE` unset with a comment explaining why (auto from
  `APP_URL`; hard-setting it would break plain-http dev).
- **No card data**: unchanged from stage 08 (labels only, `•••• last4`).
  Added belt-and-braces `dont_flash(["card_number", "card_cvc", "cvv",
  "cvc", "expiry"])` in `app.rs` so such fields can never be stored as old
  input.
- **`.env` not committed**: `.env` is gitignored in `app/.gitignore`.
  There is no git repository in this workspace yet (`store/` is not a repo),
  so there is nothing to commit it to — recorded here so the first commit
  keeps it out. `Cargo.lock` exists and should be committed with the source.
- **`.env.example` completed**: added `PAYMENTS_FAKE` (with the rule for
  turning it off), the session-cookie keys above, and an `APP_DEBUG`
  production warning. Gateway/shipping/admin keys were already present.
- **Secrets out of logs**: audited `src/` — no log line interpolates
  passwords, keys, or tokens; mail/provider failures log order numbers and
  reasons only.
- **No `unwrap()`/`expect()` in handlers**: grep of `src/http/handlers/`
  is clean. The one remaining `expect()` in the codebase (eSewa HMAC key
  length, `src/payments/mod.rs` — not a handler) was replaced with a
  graceful empty-signature fallback.
- **Gateway signatures**: unchanged and verified at every entry point
  (stage 06): eSewa callback signature before the status API, Khalti amount
  against the server-to-server lookup, amount equality with `total_paisa`.
- **Security headers**: framework global `SecurityHeaders` verified live —
  `x-frame-options: SAMEORIGIN`, `x-content-type-options: nosniff` on `/`.

## 4. Bugs found by the walk (fixed)

1. **COD orders dropped the customer.** `checkout::confirm` wrote
   `user_id: None` unconditionally, so a signed-in customer's COD order
   could never appear in `/account/orders` — the exact step the stage-09
   walk requires. `confirm` now takes `request.user::<User>()` and stores
   the id when signed in (guests stay `NULL`, as before). Covered by the
   walk test and the HTTP walk.
2. **Stale FK in existing databases.** The first dev database was built
   before the `order_items` migration was corrected to reference
   `product_variants`; its `variant_id` FK still points at a nonexistent
   `variants` table, so *any* HTTP checkout with a sized item failed with
   `no such table: main.variants` (500). Tests never saw it (fresh DBs).
   New migration `2026_12_11_101000_fix_order_items_variant_foreign_key`
   drops and re-adds the constraint correctly; it ran cleanly on the dev
   database and sized COD checkout then succeeded over HTTP. Fresh
   installs get the right key from the original migration and this one is
   a no-op there.

## 5. Production notes

`app/PRODUCTION.md`: build (`npm run build` then `cargo build --release`,
single binary `target/release/app`), run (`migrate`, `db:seed`, `serve`),
env rules, SQLite backup (WAL checkpoint then copy the single file),
`storage/app/public/` persistence (uploads are served under `/storage/...`
and are not in SQLite), and the gateway dashboard return URLs to register
(`/checkout/success` and `/checkout/failure` on the production domain, in
both dashboards). `.env.example` is the matching env template.

## 6. Final gates (real output)

```text
$ cargo fmt --check && echo FMT_OK
FMT_OK
$ cargo test
test result: ok. 10 passed; 0 failed            (accounts)
test result: ok. 7 passed; 0 failed             (admin)
test result: ok. 1 passed; 0 failed             (api)
test result: ok. 8 passed; 0 failed             (cart)
test result: ok. 9 passed; 0 failed             (checkout)
test result: ok. 8 passed; 0 failed             (harden, new)
test result: ok. 7 passed; 0 failed             (payments)
test result: ok. 6 passed; 0 failed             (schema)
test result: ok. 7 passed; 0 failed             (storefront)
test result: ok. 1 passed; 0 failed             (welcome)
64 passed; 0 failed                              (cargo_exit=0)

$ npm run check
pass: All 43 files are correctly formatted (1663ms, 2 threads)
pass: Found no warnings, lint errors, or type errors in 36 files (4.7s, 2 threads)

$ npm run build
✓ built in 12.41s
```

Total test count is now **64** (was 56; +8 harden).

## 7. The walk (cold dev server, port 8001, cookie jars + XSRF)

1. Browse `/`, `/shop`, `/product/apex-carbon` → all 200; product image
   under `/storage/...` → 200.
2. `POST /cart/items` with no CSRF token → **403**.
3. Login as the demo customer → 302 `/account`.
4. Add helmet, size L (variant from product props) → 302; cart shows 1.
5. Delivery → delivery-method → payment (`cod`) → 302
   `/checkout/success?order=RPM-2026-000002`; DB row:
   `(2, 'pending', 'cod', user_id=2)`.
6. Admin login → `/admin/orders/2` → `POST .../collect` → 302; DB row now
   `paid` with `paid_at` stamped.
7. Customer `/account/orders` and `/order/RPM-2026-000002` both render the
   order.
8. `/definitely-not-a-page` → 404 styled Error component, no trace text.
9. Bad-login parallel burst → 429s (see §1); `/` carries
   `x-frame-options: SAMEORIGIN` and `x-content-type-options: nosniff`
   (verified with curl).

The automated walk (`cod_walk_customer_order_admin_collect_then_history`)
covers steps 4–7 in-process, including the `user_id` linkage assertion.

Gateway sandbox repeat: not performed — still no `ESEWA_SECRET_KEY` /
`KHALTI_SECRET_KEY` in the workspace (stage 06's `check.md` remains
`fail: no sandbox credentials`, unchanged). The contract repeats the sandbox
walk only "if keys exist", so it does not block this stage; supplying keys
and setting `PAYMENTS_FAKE=false` remains the open item from stage 06.
