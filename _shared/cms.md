# CMS — homepage content in the admin panel

Canonical model for stage 11. The homepage stops being hardcoded JSX and
becomes data the admin edits under `/admin/content`. Homepage only:
generalising to other pages is a later decision, not stage 11 work.

Everything content-shaped is **ordered, toggleable, and draft-by-default-off
(false = published)**: every row has `position` (integer, admin drags or
numbers it), `is_active` (published or not) and timestamps. The storefront
queries filter `is_active = true` and order by `position`.

## Tables

### `hero_slides` — the slider above the fold

| Column | Rules |
|---|---|
| id | pk |
| image_path | uploaded to local disk (`home/`), served under `/storage/...` |
| eyebrow | text, e.g. `RPM LIVING • MOTORCYCLE APPAREL & GEAR` |
| title | text, required |
| subtitle | text nullable — rendered under the title, may carry the `•` separators |
| cta_label, cta_url | nullable pair; button renders only when both are set. URL is a path (`/shop`, `/shop?category=helmets`) or absolute http(s) |
| position, is_active | ordering + publish toggle |
| created_at, updated_at | |

Seeded from today's single hardcoded hero (`/storage/home/hero.jpg`, the
current copy) so a fresh deploy looks exactly as it does now, with one
active slide.

### `nav_items` — the header menu

| Column | Rules |
|---|---|
| id | pk |
| label | text, required |
| url | path or absolute http(s), required |
| audience | `all` \| `guests` \| `members` — who the item renders for (see `access.md`) |
| position, is_active | |
| created_at, updated_at | |

Seeded from today's hardcoded three (Shop, Motorcycle Brands, Accessories),
all `all`. The account dropdown, search, cart and avatar icons are shell,
not CMS data — they stay in `Header.tsx` and remain user-type aware per
`access.md`.

### `home_sections` — the page body, in order

One table, a `kind` discriminator, kind-specific columns nullable:

| Column | Rules |
|---|---|
| id | pk |
| kind | `product_row` \| `category_row` \| `text_block` |
| title, eyebrow | section heading lines, e.g. `Featured Pieces` / `02 / Selected Works` |
| position, is_active | ordering + publish toggle |
| product_source (product_row) | `newest` \| `category` \| `manual` |
| category (product_row/category_row) | category the row draws from |
| product_ids (product_row, manual) | comma-separated ids in display order |
| limit (product_row) | how many tiles, default 4 |
| text (text_block) | body copy; plain text only, escaped on render |
| cta_label, cta_url | optional footer link (`Explore Full Archive` style) |
| created_at, updated_at | |

Seeded to reproduce today's homepage exactly: a `category_row` titled
Categories (the six current tiles), then a `product_row` "Featured Pieces"
with `product_source = newest`, limit 4 — which is precisely what
`storefront::home()` does today.

Rendering: `Home.tsx` becomes a loop over sections, each kind its own small
component reusing `ProductTile`. An empty published set renders an empty
page body — seeding guarantees that never happens on a fresh deploy, and
the admin form warns when the last active section is switched off.

## Admin UX (`/admin/content`)

One page, three lists (Slides, Navigation, Sections), each with the
stage 07 patterns: create/edit forms with validation on input structs,
image upload to local disk, position editing, active toggle, delete.
Routes follow stage 07's shape (`/admin/content/slides`, `.../{id}/edit`,
`.../{id}/toggle`, `.../{id}/delete`). No roles beyond the existing
`is_admin` gate; no preview mode in v1 (publish toggle is the workflow —
state that on the page).

## Storefront contract

`storefront::home()` returns `slides`, `nav_items` (already audience-filtered
server-side, or filtered in React from `auth_user` — stage 11 picks one and
tests it), and `sections` with their products resolved server-side. Nav
items must reach every page, so they ride the shared Inertia props from
`handle_inertia_requests.rs` rather than the home props only.

Inactive content never reaches the browser: filtering happens in Rust
queries, so a disabled slide's image URL is not in the page at all.

## What does not ship here

Other pages' CMS, a page builder with free-form blocks, rich text/HTML
editing (text blocks are escaped plain text), scheduling (publish-from /
publish-to dates), per-user personalisation of sections, image cropping.
Multiple product images per product stays out (scope.md).
