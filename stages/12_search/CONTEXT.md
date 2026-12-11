# 12_search — real catalogue search on the shop

One job: the header "Search" link and the shop page gain working search —
the catalogue (`scope.md` already promises it) can be queried by keyword
over name, description, colourway and category label, composed with the
existing category/price/sort filters, with every filtered view linkable
in the query string as today.

## Inputs

- Working (this run): `../11_cms/output/report.md` (current `Shop.tsx` / `storefront::shop()` shape; header now renders CMS nav props)
- Reference (every run): `../../_shared/scope.md` (catalogue line already lists search — this stage makes it true; no scope change needed)
- Reference (every run): `../../_shared/conventions.md` (validation on input structs, no `unwrap()` in handlers, filters as query params)
- Reference (every run): `../../_shared/access.md` (search is public browsing — guests and members alike; no gating change)

Do NOT load: `payments.md`, `cms.md` (homepage content is untouched except the header Search entry), account/cart contracts.

## Process

1. **Audit first.** Confirm today's state in the report: `Header.tsx` Search links to `/shop` bare; `storefront::shop()` accepts only `category`/`price`/`sort`; there is no `q` anywhere. Keep this step honest — if search already exists somewhere, say so and shrink the stage.
2. **Server-side query.** `ShopQuery` gains `q: Option<String>` (trimmed, capped length via validation); `shop()` filters active products whose `name`, `description`, `colorway` or category label contains the term (case-insensitive `LIKE`), composed with the existing category, price and sort logic in one query chain. `ShopFilters` echoes `q` back so the form stays filled. Sort and pagination behaviour unchanged.
3. **Shop page search box.** A search input in the filter strip (same GET form as today — no JS fetch, no new endpoint), prefilled from `filters.q`, submitting with the other filters so views stay linkable (`/shop?q=helmet&category=helmets&sort=price-asc`). The empty-state copy distinguishes "no matches for q" from "no pieces match these filters" when a query is active.
4. **Header entry.** "Search" in the header navigates to `/shop` with the search field focused-and-ready (or an inline expanding input that submits to `/shop?q=…` — pick the simpler that survives the existing header layout; state the choice in the report). It must work for guests and members identically; it is public browsing, not an account feature.
5. **Tests** (`tests/search.rs`): `q` matches by name (substring, case-insensitive); matches by description keyword; matches by colourway; combines with `category` (both must hold); composes with `sort=price-asc`; inactive products never match; blank/whitespace `q` behaves as no filter (full results, `filters.q` echoes trimmed or null per implementation — assert what you ship); no-match `q` returns an empty list with the query echoed. Existing storefront tests stay green (default view unchanged when `q` absent).
6. **HTTP walk from a cold server:** `/shop?q=carbon` shows only matches; header Search reaches the box; clearing returns the full catalogue.

## Outputs

- `q` support in `storefront::shop()` + `ShopFilters`, search box in `Shop.tsx`, header entry, `tests/search.rs` inside `app/`.
- `output/report.md` — the audit (§1), the query semantics shipped (fields matched, casing, composition), the header choice, and gates/walk evidence.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require the full suite green (stage 11's 84 plus the new search tests), then the HTTP walk above. Write `check.md`: `pass` or `fail: <why>`.
