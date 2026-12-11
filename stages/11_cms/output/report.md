# Stage 11 — Homepage CMS: report

The homepage hero, navigation and sections are now database content an admin manages under `/admin/content` — multiple hero slides in a slider, editable nav items with per-principal audiences, and ordered sections (product rows, category rows, text blocks) — seeded so a fresh deploy renders today's homepage exactly. Publishing is the whole lifecycle: an `is_active` toggle plus `position`, no draft/preview/scheduling (D13).

## 1. Before / after homepage equivalence

Before: `Home.tsx` hardcoded the hero (`/storage/home/hero.jpg`, "PARTS. GEAR. EVERYTHING FOR THE RIDE.", Shop Now → `/shop`), three header links, the six category tiles, and "Featured Pieces" (newest 4 active products hardcoded in `storefront::home()`).

After: `home()` resolves active slides and sections server-side; the seeder (`seed_homepage()` in `database/seeders/mod.rs`, `first_or_create`-keyed so re-seeding is a no-op and admin edits survive) writes:

- 1 active hero slide — `home/hero.jpg`, eyebrow `RPM LIVING • MOTORCYCLE APPAREL & GEAR`, title `RPM LIVING`, subtitle `PARTS. GEAR. EVERYTHING FOR THE RIDE.`, CTA `Shop Now` → `/shop`
- 3 active nav items, all `all`: Shop `/shop`, Motorcycle Brands `/shop?category=parts`, Accessories `/shop?category=accessories`
- `category_row` "Categories" (eyebrow `01 / Curated Collections`, the six `category_tiles()`, CTA `Explore Full Archive` → `/shop`) at position 0
- `product_row` "Featured Pieces" (eyebrow `02 / Selected Works`, `newest`, limit 4) at position 1

Evidence: `the_seed_reproduces_todays_homepage` (tests/cms.rs) asserts the slide copy, the three nav labels in order, the Categories/Featured sections, and that Featured's product ids equal the four newest active products — all against a fresh `app.seed(database)`. The cold-server walk (§6) confirmed the same props over HTTP.

One legacy test changed honestly: `tests/storefront.rs::the_home_page_features_four_active_products` referenced the removed `featured`/`categories` props; it now asserts `slides` ×1, `sections` ×2, `category_tiles` ×6, `products` ×4 under the CMS shape.

## 2. Schema

Migrations `2026_12_11_1200{00,01,02}_create_{hero_slides,nav_items,home_sections}_table.rs`; models with factories in `src/models/{hero_slide,nav_item,home_section}.rs`; enums `NavAudience {All, Guests, Members}`, `HomeSectionKind {ProductRow, CategoryRow, TextBlock}`, `ProductSource {Newest, Category, Manual}` in `values.rs` (`snake_case` serde + `as_str()`/`parse()`). Columns per `_shared/cms.md`, also summarised in `_shared/data-model.md` (stage 11 tables now filled in).

Slide images reuse stage 07's local-disk store: `image.store("home").disk("public")`, falling back to the existing path on edit (or `home/hero.jpg` on create with no upload, matching the seeded file).

## 3. Admin content (`/admin/content`)

One Inertia page (`AdminContent.tsx`) with three lists, served by `src/http/handlers/content.rs` inside the existing `Authenticate` + `RequireAdmin` group — guests redirect to `/login`, signed-in non-admins get 403 (asserted in tests).

| Resource | Routes |
|---|---|
| Hero slides | `POST /admin/content/slides`, `POST .../slides/{slide}` (edit), `.../toggle`, `.../delete` |
| Nav items | `POST /admin/content/nav`, `.../nav/{item}`, `.../toggle`, `.../delete` |
| Home sections | `POST /admin/content/sections`, `.../sections/{section}`, `.../toggle`, `.../delete` |

Stage 07 shapes throughout: `admin_status`/`admin_error` flashes, "1"/"0" publish selects, inline list + expandable add/edit forms, delete confirmations. `AdminLayout` gained a Content entry. The page states the toggle-plus-position publishing model plainly.

Kind-driven section validation (`section_columns()`): text blocks require body text; `product_row` requires a source (`newest` default, `category` requires a category, `manual` requires ≥1 parseable product id, stored as a normalized comma list); category rows take an optional single-category filter; `limit` clamps 1–48. All CTA/nav URLs go through `valid_link()`: internal path (`/` but not `//`) or `http(s)://` — `javascript:` and friends never become rows (tested).

Deactivating the last published slide and/or section still works, but `toggle_slide`/`toggle_section` flash an `admin_error` warning naming what's now empty on the homepage.

## 4. Storefront rendering

`storefront::home()` returns `slides` (active, position order) and `sections` (active, position order) with products resolved server-side: `newest`/`category` filter `is_active` in the query; `manual` keeps the admin's id order, drops missing/inactive/duplicated ids, applies `limit`. There is no hardcode left — empty tables render an empty hero/body by design.

`Home.tsx` renders a slider (6s auto-advance, arrows + bars when >1 slide, cross-fading background layers) and loops sections by kind, reusing the existing category-tile markup, `ProductTile`, and the section heading pattern. Text blocks render as React text children (`whitespace-pre-line`) — never `dangerouslySetInnerHTML` — so `<script>` in a text block is inert data (tested both as a prop and against the raw page body).

## 5. Nav audience filtering — server-side

Choice: **server-side**, in `handle_inertia_requests.rs`. The shared `nav_items` prop is built per request from the principal: guests get active `all` + `guests` items, signed-in users get active `all` + `members`, ordered by `position` then `id`. Inactive rows and other-audience rows never reach the browser at all — no disabled link's URL is in the page (asserted in `nav_items_filter_by_principal` for both directions). `Header.tsx` simply renders the prop; the principal-aware account block from stage 10 is untouched.

## 6. Gates and HTTP walk

Gates (from `store/app`): `cargo fmt --check` clean; `cargo test` **84 passed / 0 failed** (9 new CMS tests + updated storefront home test; all prior stages green); `npm run check` clean (44 files); `npm run build` succeeded.

Cold-server walk (port 8001, cookie jars + XSRF header, 16 checks): guest homepage shows the seeded slide/nav/sections with 4 featured products; guest `/admin/content` → 302 `/login`; admin login → `/admin/content` lists 1 slide / 3 nav / 2 sections; admin adds a text section and a second slide → both appear on `/` in order; toggling the new slide off removes it from the page and its props. (Two checks initially "failed" on a lowercase `location` header read in the walk script only — the adds landed and were confirmed on the homepage and in SQLite.) Walk rows were deleted from the dev DB afterward; the seeded CMS rows remain.
