pass

All three gates green with real output in `report.md` §6:
`cargo test` 75 passed / 0 failed (64 prior + 11 new `tests/access.rs`),
`npm run check` clean (43 files), `npm run build` succeeded.

Contract HTTP walk performed from a cold dev server (report §7): guest
adds 2 helmets → deep-links `/account/addresses` → login returns there,
`cart_status` flash shows, header is the member variant → signed-in
`/login` redirects to `/account` → logout → fresh-session login still
sees the 2-helmet account cart (verified in SQLite) → checkout delivery
prefilled with the default saved address and account email.

Route matrix vs `_shared/access.md` is in report §1: account/order
routes were already route-gated (stage 08) and are now test-proven; the
stage-10 route changes were the guest wishlist-heart POST and
`GET /login|register` wrapping. One-line-per-product+variant in the
member cart is enforced in code inside the write/merge transactions
(SQLite treats NULL variants as distinct in a unique index) — stated in
report §3.

Stage 06's `fail: no sandbox credentials` is untouched by this stage, as
before.
