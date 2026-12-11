pass

`cd app && cargo test` → 32 passed, 0 failed (9 new checkout tests against the
fake gateway).
`cargo fmt --check` → clean. `npm run check` → 28 files formatted, no type or
lint errors.

Gateway checks: the fake recorded the exact `orders.total_paisa` for eSewa, and
COD started no charge. Request-supplied amounts were ignored. No sandbox
initiation was attempted: `ESEWA_SECRET_KEY` and `KHALTI_SECRET_KEY` are absent,
so `PAYMENTS_FAKE` remains true per D4.
