# Stage 03 — storefront port

Status: done. Check: `check.md` says pass.

## Where each page came from

| Page | Prototype lines | App files |
|---|---|---|
| Shell: header | 203–263 | `resources/js/components/Header.tsx`, `StoreLayout.tsx` |
| Shell: footer | 265–283 | `resources/js/components/Footer.tsx` |
| App wrapper (pt-16, flex column) | 1717–1745 | `StoreLayout.tsx` |
| Home | 385–499 | `resources/js/pages/Home.tsx` |
| Shop | 617–741 | `resources/js/pages/Shop.tsx` |
| Product Detail | 1193–1312 | `resources/js/pages/ProductDetail.tsx` |
| Shared card | Home/Shop `map` blocks | `resources/js/components/ProductTile.tsx` |

Server: `src/http/handlers/storefront.rs` (`home`, `shop`, `product`), routed in
`src/routes/web.rs` as `/`, `/shop`, `/product/{slug}`.

## Design system

Tailwind v4 `@theme` tokens in `resources/css/app.css`, transcribed from the
prototype's Tailwind config: `surface` `#faf9f5`, `on-surface` `#1b1c1a`,
`secondary` `#a1401c`, plus every `surface-container-*`, `on-surface-variant`
and outline token the markup uses. Fonts: Inter (body), Space Grotesk as
`font-space` and `font-mono`, Material Symbols Outlined. Loaded from Google
Fonts in `resources/views/app.html`; no Tailwind CDN.

## Data

- Home `featured` = 4 newest active products (`order_by(created_at.desc())`),
  not the prototype's hardcoded list.
- Shop reads `products` where `is_active`, with category and price filters and
  sort applied in SQL. Filters and sort are query-string parameters
  (`/shop?category=parts&price=under-15k&sort=price-asc`), submitted by a GET
  form, so every filtered view is linkable.
- Product Detail loads the product with its variants; variants are ordered
  S, M, L, XL rather than alphabetically. An inactive or unknown slug 404s.
- Images: product images from `storage/app/public/products/` (copied by the
  stage 02 seeder), home hero and category images copied to
  `storage/app/public/home/`. Served by the framework at `/storage/...`.

## Visual changes and why

1. **Header logo image omitted.** The prototype's logo is a hotlinked URL that
   renders as a broken-image alt ("RPM LIVING Logo") in its own capture. The
   wordmark is kept; a local logo does not exist in `frontend/assets`.
2. **Cart and wishlist counts are 0** (prototype shows 3 and 4 from mock data).
   Cart arrives in stage 04, wishlist in stage 08.
3. **Product gallery is one image**, not a main image plus three thumbnails:
   the catalogue has one image per product, and three fake thumbnails would be
   invented content.
4. **Add to Cart and Save to Wishlist are disabled** with a title naming the
   stage that enables them, rather than faking a cart write.
5. **"Motorcycle Brands" points at `/shop?category=parts`**; the prototype links
   to `category=brands`, which has no rows. **"Apparel" points at `/shop`**
   because the model's categories have no apparel.
6. **Shop filter changes submit a GET form** instead of local React state, so
   the URL carries the filter.
7. **Empty state** added for a filter combination with no matches; the
   prototype has no empty state.
8. **Footer contact is a `mailto:`** with the phone as its title, replacing the
   prototype's `alert()`. Shipping & Returns and Privacy Policy are plain text,
   because no such pages exist yet.
9. **Detail copy differs from the prototype's marketing paragraph**: it uses the
   catalogue `description` added in stage 02. The edition strip reads
   "Kathmandu Studio / `<category>`" because there is no series field.

## Routes left as TODOs

`/cart` (stage 04), `/checkout/delivery`, `/checkout/payment` (stage 05),
`/account`, `/account/addresses`, `/account/orders`, `/account/payments`,
`/account/wishlist` (stages 07–08). Links point at them and carry a `title`
naming the stage; the fallback route renders a 404 until then.

## Verification

- `cargo test`: 15 passed (7 new in `tests/storefront.rs`, 6 schema, 2 scaffold).
  New tests cover: home features 4 active; shop lists only active; category and
  price filters narrow; ascending and descending sort; unknown and inactive
  slugs 404; helmet has 4 ordered sizes and gloves none.
- `npm run check`: formatting, lint and type checks pass (22 files formatted,
  15 files linted).
- `cargo fmt -- --check`: clean.
- Screenshots: `frontend/shots/{app,proto}-{home,shop,product}.png` with
  downscaled `-small.jpg` copies, taken at 1440×1600 with headless Firefox.
