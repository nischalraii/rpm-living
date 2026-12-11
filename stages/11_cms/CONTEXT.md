# 11_cms — homepage content managed from the admin panel

One job: the homepage hero, navigation and sections are database content an
admin manages under `/admin/content` — multiple hero slides in a slider,
editable nav items, and as many homepage sections as wanted — seeded so a
fresh deploy renders today's homepage exactly.

## Inputs

- Working (this run): `../10_access/output/report.md` (principal-aware header; nav audience filtering hooks in here)
- Working (this run): `../03_storefront/output/report.md` (how Home was ported; today's hardcoded hero/categories/featured)
- Working (this run): `../07_admin/output/report.md` (admin patterns: `Authenticate` + `RequireAdmin`, image upload to local disk, form/flash conventions)
- Reference (every run): `../../_shared/cms.md` (canonical tables, seeding and rendering contract — implement it, don't restate it)
- Reference (every run): `../../_shared/access.md` (nav `audience`: all/guests/members)
- Reference (every run): `../../_shared/data-model.md` (add the three CMS tables here)
- Reference (every run): `../../_shared/scope.md` (admin line grows to include content; multiple product images stays out)
- Reference (every run): `../../frontend/CONTEXT.md` (the current homepage's sections are the seed source)

Do NOT load: `payments.md`, checkout/cart contracts, stage 10's cart-merge detail (only its header outcome matters).

## Process

1. **Migrations + models.** `hero_slides`, `nav_items`, `home_sections` per cms.md, with factories. Validation on input structs; image upload reuses stage 07's local-disk store (`home/` prefix).
2. **Seed the current homepage.** One active hero slide with today's copy (`/storage/home/hero.jpg` stays the file), the three current nav items (`all`), a categories `category_row` and a "Featured Pieces" `product_row` (`newest`, limit 4) — byte-for-byte the page `storefront::home()` renders today. Seeder is `first_or_create`-style idempotent like the catalogue seed.
3. **Admin content pages.** `/admin/content` index with three lists; slides (image, eyebrow, title, subtitle, CTA pair, position, active toggle), nav items (label, url, audience, position, toggle), sections (kind-driven form: product source/category/manual ids/limit, or text block, title/eyebrow/CTA, position, toggle). Stage 07 route shapes and flash conventions; `AdminLayout` gains a Content nav entry. Publish toggle is the workflow — no preview mode in v1, and the page says so.
4. **Storefront rendering.** `home()` returns active slides, sections (products resolved server-side: newest/category/manual, inactive products excluded), and nav items. `Home.tsx` renders a slider (auto-advance + dots/arrows, paused off-screen is over-engineering — keep it simple) and loops sections by kind, reusing `ProductTile` and the existing category tiles. Nav items move into shared props via `handle_inertia_requests.rs` so every page's header renders them; pick server-side audience filtering or React filtering on `auth_user`, and test the choice.
5. **Safety.** Inactive rows never reach the browser (filtered in Rust, asserted in tests). Text blocks render escaped plain text — no HTML input. CTA/URLs validated as path or http(s). Deactivating the last active section or slide is allowed but the admin form flashes a warning.
6. **Tests** (`tests/cms.rs`): seeded homepage renders the same hero title, three nav labels and Featured products as before; admin creates a second slide and both appear in order; inactive slide excluded from props; nav item with `audience = members` absent for guests, present for customers (and inverse for `guests`); admin adds a text-block section and a manual product row, both render in position order; guest/non-admin cannot reach `/admin/content` (redirect/403); text block containing `<script>` renders escaped.

## Outputs

- Migrations, models, admin content pages, storefront rendering and `tests/cms.rs` inside `app/`; `data-model.md` and `scope.md` updated per cms.md.
- `output/report.md` — the before/after homepage equivalence evidence, admin routes, and the nav-filtering choice made.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require the full suite green (all prior stages plus cms tests), then over HTTP from a cold server: home shows the seeded slider/nav/sections; as admin add a slide and a text section, confirm both on `/`; deactivate the slide, confirm it's gone from the page and its props. Write `check.md`: `pass` or `fail: <why>`.
