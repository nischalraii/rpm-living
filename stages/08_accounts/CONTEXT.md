# 08_accounts — profile, addresses, wishlist, orders

One job: the prototype's account screens become real pages for a signed-in customer.

## Inputs

- Working (this run): `../07_admin/output/report.md` (users table in use, seeded admin)
- Working (this run): `../02_schema/output/report.md` (addresses, payment_methods, wishlists, saved_vehicles models)
- Reference (every run): `../../frontend/CONTEXT.md` (account screens' source lines, shared shell)
- Reference (every run): `../../_shared/scope.md` (no card storage; wallet labels only)
- Reference (every run): `../../_shared/data-model.md` (address, payment_method, wishlist, saved_vehicle shapes)

Do NOT load: `payments.md` (accounts never touch money), the cart or checkout contracts.

## Process

1. Registration, login, logout on the storefront shell (the skeleton's auth pattern; sessions, not tokens). Guest pages stay reachable.
2. `/account` overview: profile block (name, email, phone), saved motorcycles, recent orders — mirroring the prototype's account screen.
3. `/account/addresses`: list, add (the prototype's modal fields), edit, delete, set default. Enforce one default per user.
4. `/account/payments`: saved methods are **labels only** — kind, label, masked reference. Adding a card stores no number. Say plainly on the page that cards are not stored and card payment is not offered in v1.
5. `/account/wishlist`: list, remove, move to cart (adds the line, removes the wishlist row). Product page's wishlist heart writes here for signed-in users; guests are sent to login.
6. `/account/orders` and `/order/{number}`: history with status filter, detail with items, totals, delivery address, payment method, and the prototype's tracking block — status-derived, not invented courier data.
7. Saved motorcycles: add/edit/delete in the overview. A list only.
8. Tests: guest redirected from account pages; register/login/logout; address CRUD with single default; wishlist move-to-cart; order history shows only the signed-in user's orders; one user cannot open another's order number.

## Outputs

- Auth controllers/pages, account pages, policies and tests inside `app/`.
- `output/report.md` — routes, the ownership rule as implemented, and what the prototype's screens showed that we deliberately did not build.

## Check

```
cd app && cargo test
```

Require account tests green, then over HTTP register a user, add two addresses (one default), add a wishlist item and move it to the cart, and confirm another user's order number returns `403`/`404`. Write `check.md`: `pass` or `fail: <why>`.
