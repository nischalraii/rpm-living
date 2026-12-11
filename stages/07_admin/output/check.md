pass

`cd app && cargo test` → 46 passed, 0 failed (7 new admin tests).
`cargo fmt --check` clean; `npm run check` clean (35 files, no type/lint errors).

HTTP check against the running dev server:
- anonymous `GET /admin/orders` → `302` to `/login`
- seeded admin login → `302` to `/admin/orders`; then `GET /admin/orders` →
  `200` and `GET /admin/products` → `200`
- signed-in non-admin (demo customer) `GET /admin/orders` → `403`;
  `GET /shop` → `200`
