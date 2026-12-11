pass

`cd app && cargo test` → 56 passed, 0 failed (10 new account tests in
`tests/accounts.rs`; admin suite still green — admins land on `/admin`,
customers on `/account`).
`cargo fmt --check` clean; `npm run check` clean (43 files, no type/lint errors).

HTTP check (fresh `cargo run -- serve --port=8001`, cookie jar + XSRF token
flow, dev DB):
- `POST /register` (new user `stage08.check@example.com`) → lands on
  `/account` (`200`); account overview renders.
- `POST /account/addresses` ×2 → second created with `is_default=1`;
  `GET /account/addresses` → `200` listing both (“Home”, “Workshop”); the
  single-default invariant is asserted in the account tests across seeded +
  added rows.
- `POST /account/wishlist/5` (kevlar gloves, from the product page) →
  redirect back; `GET /account/wishlist` → `200` listing the gloves;
  `POST /account/wishlist/5/move` → `/cart`; `GET /cart` → `200` with the
  gloves line. (This pass initially exposed a `500` on the wishlist page —
  `Product::variants` read without eager loading — fixed, retested, and
  re-verified over HTTP with no `500`s.)
- `GET /order/RPM-2026-800004` as a different signed-in user → `404`;
  owner access and history scoping are covered by
  `another_customers_order_number_returns_404` and
  `a_customer_sees_only_their_own_order_history` in `tests/accounts.rs`.
- Guest `GET /account` → `302` to `/login`; `GET /account/orders` as the
  registered user → `200`.
