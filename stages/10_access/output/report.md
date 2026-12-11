# Stage 10 — guest vs customer behaviour, enforced and visible

Status: done. Check: `check.md` says pass. Gates are green (75 tests =
64 prior + 11 new; see §6) and the contract HTTP walk passed from a cold
server (§7).

## 1. Route audit (`_shared/access.md` matrix × observed)

Every route in `src/routes/web.rs` was walked against the matrix. The
guest matrix in `tests/access.rs` asserts the redirects below
in-process; the HTTP walk (§7) re-proves the deep-link, header, and merge
rows over the wire.

| Route | Guest | Customer | Admin | Change needed? |
|---|---|---|---|---|
| `GET /`, `/shop`, `/product/{slug}` | full | full | full | none |
| `POST /wishlist/{product}` (product-page heart) | **→ `/login`** | toggles | toggles | **new route** (§2) |
| `GET /cart`, `POST`/`PATCH`/`DELETE` lines | session cart | **account cart** | **account cart** | **principal-aware cart** (§3) |
| `GET`/`POST /checkout/delivery`, `delivery-method`, `payment` | allowed, plain form | **prefilled** | **prefilled** | **prefill** (§4) |
| `POST /checkout/payment` (order) | `user_id` null | linked; **account cart cleared** | linked; account cart cleared | cart clear via `write_for` |
| `GET /checkout/success`, `/checkout/failure` | allowed | allowed | allowed | none |
| `GET /login`, `/register` | full | **→ `/account`** | **→ `/admin`** | **new middleware** (§2) |
| `POST /login`, `/register` | attempt/register + **merge** | — | — | **merge** (§3) |
| `POST /logout` | — | session ends; account cart untouched | same | none (merge design guarantees it, §3) |
| `GET /account`, `POST /account/profile` | → `/login` (intended kept) | full, own rows | full, own rows | none — already `Authenticate` + `Authenticated<User>` + scoped queries (stage 08) |
| `GET`/`POST /account/addresses*` | → `/login` | own rows only | own rows only | none |
| `GET`/`POST /account/payments*` | → `/login` | own rows only (labels) | own rows only | none |
| `GET /account/wishlist`, `POST .../remove`, `.../move` | → `/login` | own rows; move writes **account cart** | own rows | move repointed (§3) |
| `POST /account/vehicles*` | → `/login` | own rows only | own rows only | none |
| `GET /account/orders`, `/order/{number}` | → `/login` | own only; another user's number is 404 | own only | none (stage 08 test stays green) |
| `GET`/`POST /admin/*` | → `/login` | 403 (`RequireAdmin`) | full | none |

Findings, in one line each:

- **The server side was already correct.** Account and order pages were
  only ever reachable signed-in (stage 08); this stage proves it with a
  full-matrix test instead of adding guards.
- **The leak was UI.** `Header.tsx` rendered the account dropdown, the
  wishlist count, and an avatar linking to `/account` for *everyone*.
  Fixed by rendering from the shared `auth_user` prop (§2). `wishlist_count`
  was already 0 for guests server-side, so the prop was truthful — it was
  the rendering that lied.
- **Signed-in users could still open `/login` and `/register`.** Fixed
  once, server-side, so other client code gets the same behaviour (§2).
- **The cart ignored the principal.** Everyone used the session cart, so
  a member's cart evaporated at logout and guest items never merged.
  Fixed by the principal-aware cart (§3).
- **Checkout never prefilled.** Fixed for members only; the guest form
  is unchanged (§4).

## 2. Header and auth pages

- `Header.tsx` reads the shared `auth_user` prop (no per-page props):
  guests see **Sign in / Register**, no account dropdown, no wishlist
  count, and the person icon links to `/login`; customers see the
  dropdown (overview, addresses, orders, payments, wishlist with count)
  plus a **Log out** entry, and the icon links to `/account`. The
  dropdown is hover-revealed as before; logout posts `/logout` via the
  Inertia router.
- `RedirectIfAuthenticated` middleware
  (`src/http/middleware/redirect_if_authenticated.rs`) wraps
  `GET /login` and `GET /register`: a signed-in customer goes to
  `/account`, an admin to `/admin`, a guest passes through. POSTs are not
  wrapped — submitting while signed in just re-attempts (and the merge in
  §3 makes re-login harmless).
- **Wishlist heart as a guest.** Stage 08's product page already showed
  guests a "Sign in to Save" link instead of a button, but the toggle
  POST itself (`/account/wishlist/{product}`) fell into `Authenticate`
  and bounced to login with a 302 the fetch-based heart would have
  treated as success. There is now one public entry point,
  `POST /wishlist/{product}` → `toggle_wishlist_guest_entry`: a guest is
  redirected to `/login` (the POST is not remembered as an intended GET,
  so after signing in they land on `/account` — the heart's link is the
  better affordance); a member runs the existing toggle. The old
  member-only route is kept for the account-area buttons.
- **Intended URL** already worked (`Redirect::intended` in `auth::login`,
  stage 08); §7 proves a guest deep-link to `/account/addresses` returns
  there after login. The test carries the guest cookies from the
  deep-link GET, because the intended URL lives in that session — a
  cookieless login POST correctly lands on `/account`.

## 3. Persistent member cart and the login merge

Schema (migrations `..._110000_create_carts_table`,
`..._110100_create_cart_lines_table`; also recorded in
`_shared/data-model.md`):

- `carts`: `id`, `user_id` FK cascade + unique (one cart per user),
  timestamps.
- `cart_lines`: `id`, `cart_id` FK cascade, `product_id` FK,
  `variant_id` FK nullable, `quantity`, timestamps. **No unique index on
  `(cart_id, product_id, variant_id)`** — dedupe choice below.

`src/cart/mod.rs` now exposes the principal-aware API; handlers never
branch on who's signed in:

- `Principal::{Guest, Member(user_id)}`, derived from `request.user()`.
- `read_for(&principal, &session)` — session for a guest, `cart_lines`
  (insertion order) for a member.
- `write_for(&principal, &session, &lines)` — session put for a guest;
  for a member, one `laravel::db::transaction`: delete the cart's lines
  and re-insert the (deduped, quantity ≥ 1) list.
- `count_for(user, session)` — the shared `cart_count` header prop: the
  member's database total when signed in, the session total for a guest.
  (One extra indexed query per Inertia response for members; fine at this
  scale, and it is the only correct answer — a member's session cart is
  stale by design.)
- `resolve()` is untouched and remains the single pricing/stale-line
  path for both backends. Cart index routes (`/cart/items/{line}`) keep
  addressing lines by resolved index; member lines are returned in
  insertion order, matching session semantics.

Repointed callers: `handlers/cart.rs` (show/add/update/remove),
`handlers/checkout.rs` (`checkout_cart`, `confirm` clear),
`handlers/account.rs::move_wishlist`, and the Inertia shared props.

**Dedupe choice — in code, not in a unique index.** SQLite treats NULLs
as distinct in a unique index, so `(cart_id, product_id, variant_id)`
would happily store two variant-less lines for the same product. The
"one line per product+variant" invariant is therefore enforced inside
the write/merge transactions: incoming lines are summed by
`(product_id, variant_id)` (first-seen order kept) before any row is
written, and the merge below keys existing rows by the same pair. No
sentinel column — behavior matches the contract's "enforce in code …
say which in the report" option. Covered by the merge tests (summing,
capping) and `write_for` dedupe on every member cart write.

**Merge rules** (`merge_guest_cart`, called from `auth::login` and
`auth::register` via `absorb_guest_cart`):

1. The guest session lines are read **before** `auth.attempt`/`login`
   runs, so a session regeneration on sign-in cannot lose them. (Today's
   framework regenerates the session ID but keeps attributes; capturing
   first makes the code independent of that detail.)
2. In one transaction: the account cart is found-or-created; guest lines
   are deduped; each line's availability comes from the existing
   `available_stock()` (missing/inactive/wrong-variant → `None`).
   - `None` or stock 0 → **dropped** (counted).
   - otherwise requested = existing + guest, applied = min(requested,
     stock); applied < requested → **adjusted** (counted). The row is
     updated or created; units actually added are counted.
3. The session cart is cleared, and a one-sentence summary is flashed as
   `cart_status` ("2 items from your cart were added to your account
   cart." / "1 line was adjusted down to the available stock." / "1 line
   was unavailable and removed."), rendered by `StoreLayout` above the
   existing `cart_error` banner. Flashes live for exactly one request,
   so the summary appears on the first page after login — verified over
   HTTP (§7); the landing page itself is that first page.

**Logout** does not touch the database cart: nothing is read or deleted
there, and the fresh session starts with an empty guest cart. A placed
member order clears the account cart (`write_for(&[])` in `confirm`),
exactly as a guest order clears the session cart.

Rules as implemented, restated: same product+variant **sums**; merged
quantity **capped at current stock**; inactive/missing/out-of-stock
lines **dropped**; session cart **cleared** after merge; account cart
**unchanged by logout**.

## 4. Checkout prefill (`/checkout/delivery`, members only)

`delivery_form` now also sends, for a signed-in customer:

- `saved_addresses`: their `addresses` rows, **default first**. The page
  renders them as selectable cards above the form; picking one fills the
  fields (all still editable).
- `account`: `{name, email, phone}` from the profile.

Form initial values, in order: the in-progress session delivery if any
(resume semantics, unchanged), else the default saved address, else the
account profile for name/email/phone; city/zone fall back as before.
Guests get `saved_addresses: []` and `account: null` and the plain form.
Submitting writes the session delivery exactly as stage 05 did — placed
orders snapshot the edited values, and per §3 a member order clears the
account cart. Types added: `SavedAddress`, `AccountPrefill` in
`lib/types.ts`.

## 5. Test updates (stages 08/09, required by the contract)

Two tests assumed a signed-in user reads the *session* cart and had to
move to the account cart, keeping their original intent:

- `harden.rs::cod_walk_customer_order_admin_collect_then_history` now
  seeds the helmet into the customer's `carts`/`cart_lines` and carries
  only the checkout delivery in the session. The rest of the walk —
  linkage, admin collect, history — is untouched.
- `accounts.rs::a_wishlist_item_moves_to_the_cart_and_leaves_the_wishlist`
  now asserts the moved row in `cart_lines` and reads `/cart` as the
  member.

Guest-session tests (`cart.rs`, `checkout.rs` suites) are unchanged and
still pass, which is the point: the guest path did not move.

## 6. Final gates (real output)

```text
$ cargo test
test result: ok. 11 passed; 0 failed      (access, new)
test result: ok. 10 passed; 0 failed      (accounts)
test result: ok. 7 passed; 0 failed       (admin)
test result: ok. 1 passed; 0 failed       (api)
test result: ok. 8 passed; 0 failed       (cart)
test result: ok. 9 passed; 0 failed       (checkout)
test result: ok. 8 passed; 0 failed       (harden)
test result: ok. 7 passed; 0 failed       (payments)
test result: ok. 6 passed; 0 failed       (schema)
test result: ok. 7 passed; 0 failed       (storefront)
test result: ok. 1 passed; 0 failed       (welcome)
75 passed; 0 failed

$ npm run check
pass: All 43 files are correctly formatted
pass: Found no warnings, lint errors, or type errors in 36 files

$ npm run build
✓ built
```

`cargo fmt` was applied to the edited Rust sources. New coverage is
`tests/access.rs` (11 tests): the full guest matrix (6 account/order
GETs + a gated POST write), deep-link intended return, signed-in
redirects off both auth pages (customer → `/account`, admin →
`/admin`), guest header props (`auth_user` null, `wishlist_count` 0),
login merge (sum 1+2=3 helmets, gloves capped at seed stock, flash
present and session cart cleared via the count assertions), registration
merge dropping an inactive line, member cart surviving logout + a fresh
cookieless login, checkout prefill (1 saved address, default first,
account email), guest COD order with `user_id` null, member order
clearing the account cart, and the guest wishlist-heart POST →
`/login`.

## 7. The walk (cold dev server, port 8001, cookie jars + XSRF)

A throwaway Python client (no redirects, cookie jar, XSRF token from the
cookie) against a cold `cargo run -- serve --port=8001`. All 18 checks
passed; the dev database's demo cart rows were deleted afterwards.

1. Guest: `POST /cart/items` (helmet L ×2) → 302 back; `/cart` shows
   `item_count` 2; shared props `auth_user` null, `wishlist_count` 0,
   `cart_count` 2.
2. Guest `GET /account/addresses` → 302 `/login` (intended stored).
3. `POST /login` → 302 **`/account/addresses`** (intended return). First
   page carries `cart_status`: "2 items from your cart were added to your
   account cart."
4. Member header: `auth_user` set, `cart_count` 2; `/cart` shows the
   merged lines. `GET /login` while signed in → `/account`.
5. `POST /logout` → `/`. New client (new session, no cookies):
   `POST /login` → `/account`; `/cart` still shows item_count 2 — the
   account cart persisted through logout because it lives in
   `carts`/`cart_lines` (confirmed in SQLite:
   `user_id=2, product_id=1, variant_id=3, quantity=2`).
6. `GET /checkout/delivery` as the member: `saved_addresses` non-empty
   (seeded default "Home") and `account.email` =
   `demo@rpmliving.com.np`.

Left as known v1 limitations (accepted in `_shared/access.md`):
a guest order stays `user_id` null forever — registering later with the
same email does not retro-link it; the account cart is keyed to the user
row, so deleting a user cascades their cart away with the account.
