# 09_harden — limits, errors, release

One job: the store survives ordinary abuse and can be deployed.

## Inputs

- Working (this run): `../06_payments/output/report.md` and `../07_admin/output/report.md`
- Reference (every run): `../../_shared/payments.md` (gateway return URLs, env keys)
- Reference (every run): `../../_shared/environment.md` (deployment notes, machine limits)
- Reference (every run): `../../_shared/scope.md` — do not "harden" by adding scope

Do NOT load: storefront, cart or account contracts.

## Process

1. Rate limits: checkout submit, cart writes, login and registration, eSewa/Khalti return handlers. Tested.
2. Error pages: `404` and `500` in the store's own styling; no stack traces in production responses.
3. Security pass: CSRF on every state-changing route, session cookie flags, no card data anywhere, `.env` not committed, `.env.example` complete, secrets out of logs, no `unwrap()` left in handlers, gateway signatures verified on every entry point.
4. Production notes: build command, single binary, SQLite file location and backup rule (checkpoint WAL, then copy), gateway dashboard return URLs to register, `Cargo.lock` committed, images directory persistence.
5. Final gates, run for real, output pasted into the report.

## Outputs

- Rate-limit config, error pages, `.env.example`, release notes in `app/` and `output/report.md`.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require all three green with their real output pasted in the report. Then the walk: from a cold dev server, browse → add to cart (helmet, size L) → checkout with COD → see the order in admin → mark collected → see it in the customer's order history. Repeat once with a gateway sandbox payment if keys exist. Write `check.md`: `pass` or `fail: <why>`.
