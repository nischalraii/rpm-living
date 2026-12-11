fail: no sandbox credentials

Automated half is green: `cd app && cargo test` → 39 passed, 0 failed (7 new
payment tests), `cargo fmt --check` clean, `npm run check` clean. eSewa and
Khalti verification, idempotent replay, stock decrement and receipt queuing are
covered against faked provider HTTP and mail.

The stage contract requires one manual sandbox payment per enabled method and a
before/after database record. `ESEWA_SECRET_KEY` and `KHALTI_SECRET_KEY` are
absent from `.env`, so `PAYMENTS_FAKE` stays true and no real payment ran. This
stage cannot pass until those keys exist and a sandbox payment has been made;
record the order status, `paid_at`, `gateway_txn_id`, stock change and reloaded
return URL in `report.md`.
