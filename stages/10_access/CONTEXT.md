# 10_access — guest vs customer behaviour, enforced and visible

One job: the two storefront user types behave per `_shared/access.md` —
member-only areas are unreachable by guests (not merely unlinked), the
header stops offering account links to guests, members get a persistent
cart that absorbs the guest session cart at login, and checkout prefills
for members. Guest checkout stays guest-capable (D12).

## Inputs

- Working (this run): `../09_harden/output/report.md` (route inventory, throttle buckets that must keep working; several cart/checkout tests there `acting_as` a user and assume session-cart reads — they must be updated to the principal-aware cart and stay green)
- Working (this run): `../08_accounts/output/report.md` (routes, ownership rule as implemented)
- Reference (every run): `../../_shared/access.md` (the matrix — canonical; this stage implements it, does not restate it)
- Reference (every run): `../../_shared/data-model.md` (adds `carts`/`cart_lines` in this stage — update it here)
- Reference (every run): `../../_shared/scope.md` (accounts line; guest checkout)
- Reference (every run): `../../_shared/conventions.md` (ownership-scoped queries, no `unwrap()` in handlers)

Do NOT load: `payments.md` (checkout totals and gateway flow are unchanged), `cms.md` (stage 11), frontend prototype account screens beyond what stage 08 ported.

## Process

1. **Audit first.** Walk every route in `app/src/routes/web.rs` against the access.md matrix and list any mismatch in the report. Known state going in: `/account/*` and `/order/{number}` already sit behind `Authenticate` with `Authenticated<User>` extractors and `user_id`-scoped queries (stage 08); the visible leak is UI — `Header.tsx` renders the account dropdown and wishlist count for everyone. Verify, don't assume: a guest `GET` on each account route over HTTP must redirect to `/login`, never render.
2. **Header by principal.** Guests: Sign in / Register links, no account dropdown, no wishlist count, avatar → `/login`. Customers: dropdown with wishlist count and a logout entry. Everything reads the shared `auth_user` prop — no per-page props for auth state.
3. **Signed-in users off auth pages.** `GET /login` and `GET /register` redirect a signed-in user to their landing page (`/account`, `/admin` for admins). Guests deep-linked to an account page land back there after login via the framework's intended-URL (`Redirect::intended` is already wired in `auth::login`).
4. **Persistent member cart.** New tables `carts` (one per user) and `cart_lines` (`cart_id`, `product_id`, `variant_id` nullable, `quantity`) per data-model.md. While signed in, cart read/write goes to the DB; guests keep the session cart. One cart module exposes `read_for(principal)` / `write_for(principal)` so handlers don't branch. Today's handlers (`http/handlers/cart.rs`, `checkout.rs`'s `checkout_cart`, `account::move_wishlist`) all call `cart::read/write(&session)` — repoint them at the principal-aware API, keeping `resolve()` (DB re-pricing, stale-line dropping) as the single resolution path for both backends. Note: SQLite treats NULLs as distinct in a unique index, so `(cart_id, product_id, variant_id)` alone does not dedupe variant-less lines — enforce one line per product+variant in code inside the merge/write transaction (or a generated sentinel column); say which in the report.
5. **Login merge.** On login and register: read the session lines first, merge into the account cart (same product+variant sums, capped at stock, inactive/out-of-stock dropped), flash a summary ("2 items added to your cart" / adjusted-notice), clear the session cart. Merge runs inside the auth handlers after `auth.login(...)`, reading the session before anything invalidates it. Logout leaves the DB cart untouched.
6. **Checkout prefill.** Signed-in: `/checkout/delivery` offers saved addresses (default preselected) and prefills name/email/phone; all fields editable; submit writes the session delivery exactly as today, and a placed member order clears the account cart. Guests: unchanged form.
7. **Wishlist heart** already gates to a Sign-in link for guests (stage 08) — keep, and confirm the toggle POST as a guest redirects to `/login` rather than 403/500.
8. **Tests** (`tests/access.rs`): guest GET on every account route and `/order/{number}` → redirect to `/login`; guest deep link then login → lands on the intended page; signed-in GET `/login` → redirect to `/account`; header props for a guest contain no account user and `wishlist_count = 0`; login merge sums quantities, caps at stock, drops inactive; member cart survives logout+login in a fresh session; checkout prefill includes the default address; guest checkout still places an order with `user_id` null; member order clears the account cart. Cross-user order access stays 404 (existing stage 08 test must stay green).

## Outputs

- Route/header/cart/checkout changes and `tests/access.rs` inside `app/`.
- `output/report.md` — the audit table (route × principal × observed), the merge rules as implemented, and any matrix row that needed a route change vs UI-only.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require the full suite green (stage 09's 64 plus the new access tests), then over HTTP from a cold server: as a guest add an item, log in, confirm the cart count carried over and the header shows the account dropdown; log out, log back in, confirm the account cart persisted; deep-link `/account/addresses` as a guest and confirm login returns there. Write `check.md`: `pass` or `fail: <why>`.
