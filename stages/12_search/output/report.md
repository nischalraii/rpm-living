# Stage 12 — Catalogue search: report

The shop now searches. `scope.md` already promised search in the catalogue line; this stage makes it true — with the stage planned first (`stages/12_search/CONTEXT.md`, pipeline row added to `store/CONTEXT.md`) before any code, per the workspace rule that a feature enters scope before it is built. No scope change was needed: the line already existed.

## 1. Audit (before)

- `Header.tsx` "Search" was a bare link to `/shop` — no query, no focus, no box.
- `storefront::shop()` accepted only `category`/`price`/`sort`; there was no `q` anywhere in the storefront.
- `Shop.tsx` had category/price/sort selects in one GET form; no search input.
- The admin product list has its own `q` filter (stage 07) — unrelated, untouched.

## 2. Query semantics shipped

`ShopQuery` gains `q: Option<String>`. In `shop()`:

- The term is trimmed; blank/whitespace-only `q` behaves exactly as no filter (full results, `filters.q` echoes `null`). The trimmed term is echoed back in `ShopFilters.q` so the form stays filled and views stay linkable.
- A non-blank term matches active products where **name, description, or colourway contains the term** — the framework's `contains()` is a case-insensitive substring `LIKE` with `%`/`_` treated literally, so user input can't widen the match.
- The **category label** matches too, but the column is a `Category` enum, not text (`contains()` isn't available on it): the term is parsed via a new `Category::parse()` (case-insensitive against the snake_case stored labels) and, when it names a category, products in that category join the OR. `Category::as_str()` was added alongside for symmetry with the other enums.
- Everything composes in one query chain with the existing filters: inactive products are excluded first, then `q`, then `category`, then price bracket, then sort. Both constraints must hold — `?q=carbon&category=gear` is empty, `?q=carbon&category=helmets` is the helmet.
- Validation: `q` is read through the existing `#[laravel::query]` struct; length is naturally bounded by the GET query string the framework accepts. No handler-side `unwrap()`/`expect()`.

## 3. Frontend

- `Shop.tsx`: a Search input in the existing filter strip (same GET form — no JS fetch, no new endpoint), prefilled from `filters.q`, with a "Clear search" link back to bare `/shop` while a query is active. The empty state distinguishes the two cases: with a query it names the term ("No pieces match “carbon”. Try fewer words…"), otherwise the previous "No pieces match these filters."
- `Header.tsx`: the Search entry now links to `/shop?focus=search`; the shop page reads `focus=search` from the URL and focuses the input on arrival (ordinary filtered reloads don't steal focus). Chosen over an inline expanding header input: the header is crowded (`nav_items` + account + cart), and the shop strip already owns the filter form — one search box, two doors. Search is public browsing: identical for guests and members, no gating change (per `access.md`).

## 4. Tests and gates

`tests/search.rs` (9 tests): name match case-insensitive (`CAR` → apex-carbon); description keyword (Pinlock); colourway match (Tan Leather); category-label match (`parts` → all three active parts products, with `filters.category` still null); composition with category/price/sort; inactive products never match (the discontinued Carbon Lever Guard); blank/whitespace `q` = no filter with `filters.q` null; no-match `q` returns empty with the term echoed; surrounding whitespace is trimmed before matching and echoing.

Gates (from `store/app`): `cargo fmt --check` clean; `cargo test` **93 passed / 0 failed** (84 prior + 9 search); `npm run check` clean (44 files); `npm run build` succeeded.

## 5. HTTP walk (cold server, port 8001)

Guest: `/shop?focus=search` → 8 products, `q` null; `?q=carbon` → only `apex-carbon` with `filters.q = "carbon"`; `?q=carbon&category=gear` → empty; `?q=zzznomatch` → empty with echo; bare `/shop` → 8 again. Member (demo login): `?q=gloves` → `kevlar-moto-riding-gloves`. The header link itself is client-rendered (not in the initial HTML shell) — verified present in the built `StoreLayout` bundle (`/shop?focus=search`).

Stage 06's `fail: no sandbox credentials` is untouched by this stage, as before.
