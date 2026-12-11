# RPM Living — production notes

Release hardening from stage 09. For the deployment checklist, not marketing.

## Build (single binary)

```sh
cd app
npm ci            # or npm install, once, at deploy time
npm run build     # Vite assets into public/build
cargo build --release
```

The server is one binary: `target/release/app`. There is no separate PHP or
Node runtime in production; Node is only needed to build the frontend.

## Run

```sh
cp .env.example .env   # then fill every secret (below)
./target/release/app migrate        # apply migrations (check `app --help` for the exact command)
./target/release/app db:seed       # first deploy only: admin + catalogue
./target/release/app serve --port 8000
```

Put the binary behind a TLS-terminating reverse proxy. `APP_URL` must be the
public `https://` URL: the session cookie is `Secure` exactly when `APP_URL`
is https, and the gateway return URLs are built from it.

## Environment (`.env`)

- `APP_ENV=production`, `APP_DEBUG=false` — mandatory. Debug pages show stack
  traces; production error responses stay generic (`Server Error`), and the
  styled 404/500 pages in `resources/views/errors/` render instead.
- `APP_KEY` — generate per environment; never reuse the dev key.
- `ADMIN_PASSWORD` — required for the seeded admin; unset prints a random
  password once at seed time.
- `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=lax` are explicit in
  `.env.example`; `SESSION_SECURE_COOKIE` stays unset so it follows
  `APP_URL`.
- Payments: set `PAYMENTS_FAKE=false` only with both `ESEWA_SECRET_KEY` and
  `KHALTI_SECRET_KEY` set. While the fake is on, wallet orders redirect to the
  success page but are never marked paid — verification is server-to-server.
- Commit `Cargo.lock` with the source. `.env` is gitignored; never commit it.

## SQLite: location and backup

- Database file: `storage/app/database.sqlite` (`DATABASE_URL` in `.env`).
- Backup rule: checkpoint the WAL first, then copy the single file.

```sh
sqlite3 storage/app/database.sqlite "PRAGMA wal_checkpoint(TRUNCATE);"
cp storage/app/database.sqlite /backups/rpmliving-$(date +%F).sqlite
```

Copying only `database.sqlite` while `-wal` holds uncheckpointed rows loses
them, which is why the checkpoint comes first. Test restores before relying
on a backup.

## Images directory persistence

- Product uploads land in `storage/app/public/products/`; the storefront
  serves them under `/storage/...`.
- Persist the whole `storage/app/public/` tree with the database backup —
  images are not in SQLite. When moving hosts, copy `storage/app/public/`
  across and keep the same layout.

## Gateway dashboards: return URLs to register

Register both URLs in the eSewa merchant dashboard and the Khalti merchant
dashboard (production domain substituted):

- Success: `https://YOUR-DOMAIN/checkout/success`
- Failure: `https://YOUR-DOMAIN/checkout/failure`

eSewa posts its signed result bundle to the success URL; Khalti redirects the
browser to the success URL with `pidx`. Neither redirect is trusted on its
own: both are confirmed server-to-server before an order can become paid
(stage 06). Both endpoints are rate limited (30/minute).

## Rate limits (stage 09, `Throttle` middleware, cache-backed)

Counts are per signed-in user, or per IP for guests, in the default cache
store (`CACHE_STORE`).

| Route | Limit | Bucket |
|---|---|---|
| `POST /login` | 10/min and 50/hour | `login` |
| `POST /register` | 5/min and 20/hour | `register` |
| `POST /cart/items`, `PATCH`/`DELETE` lines | 30/min | `cart-writes` |
| `POST /checkout/delivery`, `/checkout/delivery-method` | 30/min | `checkout-steps` |
| `POST /checkout/payment` (order submit) | 5/min | `checkout-submit` |
| `GET /checkout/success`, `/checkout/failure` | 30/min | `gateway-returns` |

Over the limit: HTTP 429 with `Retry-After` and `X-RateLimit-*` headers.

## Security notes

- CSRF: the framework web group (`StartSession` + `PreventRequestForgery`)
  covers every state-changing route; there are no CSRF exemptions.
- Session cookie: HttpOnly, SameSite=Lax, Secure under https `APP_URL`.
- No card data anywhere: saved payment methods are labels (`•••• last4`)
  only, cards are not offered for payment in v1, and card-shaped form fields
  are registered `dont_flash` so they are never stored as old input.
- Gateway signatures verified on every entry point: eSewa's callback
  signature is checked before the status API call, Khalti's amount is
  checked against the server-to-server lookup (stage 06).
- Secrets are never logged: no handler logs passwords, keys, or tokens, and
  `dont_flash` covers password fields by default.
- Error pages: styled 404/500/4xx views; no stack traces outside debug mode.
