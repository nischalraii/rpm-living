pass

All three gates green with real output in `report.md` §6:
`cargo test` 64 passed / 0 failed (56 prior + 8 new `tests/harden.rs`),
`npm run check` clean (43 files), `npm run build` ✓ 12.41s.
`cargo fmt --check` clean.

Contract walk performed from a cold dev server (report §7): browse →
helmet size L to cart → COD checkout → admin marks collected → order in
the customer's history. Two walk-exposed bugs fixed: COD orders now link
`signed-in user_id`, and a corrective migration repairs the stale
`order_items.variant_id` FK in pre-existing databases (HTTP sized checkout
500'd with `no such table: main.variants` before the fix).

Gateway sandbox repeat skipped: no sandbox keys exist in the workspace, so
the contract's "if keys exist" condition does not apply. Stage 06's check
remains `fail: no sandbox credentials` until `ESEWA_SECRET_KEY` /
`KHALTI_SECRET_KEY` are supplied.
