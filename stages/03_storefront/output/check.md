pass

`cd app && cargo test` → 15 passed, 0 failed (7 storefront).
`npm run check` → formatting, lint, types pass.

Visual comparison (1440×1600, headless Firefox, `frontend/shots/`):

- Home — `app-home.png` vs `proto-home.png`: matches (hero, gradient, category
  row, six tiles, typography, spacing). Differs: prototype header shows a broken
  logo image; cart badge 0 vs 3.
- Shop — `app-shop.png` (with `?category=parts`) vs `proto-shop.png`: matches
  (title, unit count, filter strip, card grid, price formatting). Differs: three
  products because the filter is applied, cart badge, and the prototype's mock
  data totals 8.
- Product Detail — `app-product.png` vs `proto-product.png`: matches (breadcrumb,
  image panel, buying column, price, S/M/L/XL selector, quantity, add-to-cart
  row, stock line). Differs: no three-thumbnail strip (one image per product);
  add-to-cart disabled until stage 04.
