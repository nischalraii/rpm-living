# 03_storefront — port the prototype's catalogue screens

One job: Home, Shop and Product Detail exist as Inertia pages that look like `frontend/prototype.html` and read from the database.

## Inputs

- Working (this run): `../02_schema/output/report.md` (model paths, total function, seeded catalogue)
- Reference (every run): `../../frontend/CONTEXT.md` (what the design source is and how assets/catalogue are regenerated)
- Reference (every run): `../../frontend/catalogue.json` (slugs, categories, prices in paisa, variants)
- Reference (every run): `../../_shared/data-model.md` (`is_active`, categories, variants)
- Reference (every run): `../../_shared/decisions.md` — D6 (Inertia/React), D8 (local images), D9 (store identity), D7 (paisa)

Do NOT load: the whole prototype file into context at once (it is ~1,750 lines). Read the one screen you are porting, plus `frontend/CONTEXT.md` for the shared shell.

## Process

1. Port the design system first, once: palette from the prototype's Tailwind config as Tailwind v4 `@theme` tokens (`surface`, `on-surface`, `secondary` = `#a1401c`, `surface-variant`, etc.), fonts Inter + Space Grotesk, Material Symbols, and the `font-space`/`font-mono` utilities the markup relies on. No CDN Tailwind.
2. Shared shell: header (announcement bar "Kathmandu • Nepal (NPR)", nav, search, account dropdown, cart badge) and footer — from the prototype, split into components, identity strings from D9.
3. Port three screens as Inertia pages: Home (hero, categories, featured pieces, brand strip), Shop (category + price-bracket filters, sort, grid), Product Detail (gallery, size selector for variants, colourway, quantity, add to cart, wishlist button, spec block).
4. Data comes from models, not arrays: catalogue from `products` (+ variants), categories from the seeded set, images served from app storage via the framework's filesystem.
5. Home "featured" = 4 newest active products; the prototype's hardcoded featured list is a placeholder, not a rule.
6. Filters/sort/search live in the query string so a filtered shop page is linkable.
7. Leave the cart, checkout, account and wishlist links wired to routes that stage 04+ adds; mark them clearly rather than faking behaviour. The account dropdown can show guest state until stage 08.
8. Tests: shop grid renders active products only; category and price filters narrow correctly; sort orders by price; product page 404s for unknown slug; variant sizes render for the helmet and not for gloves.

## Outputs

- Theme tokens, layout components, three Inertia pages, route definitions and tests inside `app/`.
- `output/report.md` — which prototype line ranges each page came from, every visual change made and why, the tokens defined, and the routes left as TODOs for later stages.

## Check

```
cd app && cargo test && npm run check
```

Require both green, then load Home, Shop (with a filter applied) and the helmet page from the dev server and compare against `frontend/prototype.html`. Capture both sides — `_tools/shot_prototype.sh <route>` for the prototype, `_tools/shot.sh <url>` for the app (both headless Firefox) — and read the images: the comparison is visual, not just markup. Put the screenshots and one line per page (matches / differs and why) in `output/check.md`.
