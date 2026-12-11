# Stage 13 — Two login doors, visible logout: report

Customers and admins no longer share a login screen, and a customer can always find Log out. Planned first (`stages/13_auth_split/CONTEXT.md`, D14 in `_shared/decisions.md`, `_shared/access.md` amended in the same change), then built exactly to the contract.

## 1. Diagnosis (why this stage exists)

- **No visible customer logout.** `POST /logout` existed and worked (stage 08/10), but the only customer affordance was a Log out button inside a `group-hover:flex` header dropdown — hover-only, unreachable on touch, and it vanished the moment the pointer slipped. The admin header already had a proper always-visible Log Out button (the counterexample); the customer side had nothing like it.
- **One screen for both principals.** `Login.tsx` was written in stage 07 as the admin page ("Admin Login — sign in to manage products, orders and cash collection") and reused for everyone. Its copy was switched to customer wording after stage 12, but the door itself was still shared: an admin signing in at `/login` landed on `/admin`, a customer hitting `/admin/*` was bounced to a customer-worded form.

## 2. The two doors as shipped

- **Customer door — unchanged URLs.** `GET/POST /login` and `GET/POST /register` on the storefront shell. `Login.tsx` stays purely customer ("Sign In", register link). Signed-in users are still redirected off (`RedirectIfAuthenticated`: customer → `/account`, admin → `/admin`).
- **Admin door — `/admin/login`.** `GET/POST /admin/login` registered **outside** the `Authenticate`+`RequireAdmin` group (so a signed-out guest can reach it) with `RedirectIfAuthenticated` on the GET, rendering the new `AdminLogin` page: RPM LIVING Admin chrome, the original stage-07 ops copy ("Sign in to manage products, orders and cash collection"), a customer-sign-in link at the foot, no Register link. POST carries the same throttle shape as `/login` under its own bucket (`admin-login`).
- **One account table.** Both doors authenticate against the same `users` rows via the same `Login` input struct; the split is screens, guest routing, and which principal each door accepts — not separate credentials (D14).

## 3. Wrong-door rejection (user choice 2)

Both handlers now check credentials with `auth.validate()` **before** establishing any session, then enforce the door:

- `POST /login` with admin credentials → rejected, no session, message beside the email: *"This is an admin account. Please sign in at the admin login."*
- `POST /admin/login` with customer credentials → rejected, no session: *"Admin only. Customers sign in at the store login."*
- Wrong password on either door → the original *"These credentials do not match our records."*

Because validation precedes `auth.login()`, a rejected attempt merges no guest cart and leaves no authenticated session behind (proved in tests and in the walk: immediately after a rejection, `/account` still bounces to `/login` and `/admin` to `/admin/login`). The customer door keeps the stage-10 guest-cart merge for accepted logins; the admin door never merges a guest cart (an admin is staff, not a shopper with a session basket).

## 4. Guest routing — how `Authenticate` was pointed at the admin door

The framework registers **exactly one** login page (`#[laravel::auth::page(login)]`); a second mark conflicts at startup, so the admin handler carries no mark and the customer page stays the registered one. That means `Authenticate` can only ever send guests to `/login`. The mechanism chosen:

- **`RequireAdmin` now runs before `Authenticate`** on the `/admin/*` group. For a guest it remembers a GET's full URL under the framework's intended key (`url.intended`, the same key `Redirect::intended` pulls) and redirects to `/admin/login`. A signed-in non-admin still gets `403`; an admin passes through to `Authenticate` and on in.
- **`/account/*` is untouched**: guests still go to `/login` and return via the intended URL after a customer login (stage 10 behaviour, re-proved).
- Intended returns work for both doors because both handlers finish with `Redirect::intended(...)` (customer → `account::overview`, admin → `admin::dashboard`).

## 5. Customer logout placements (user choice 3)

- **Account sidebar (new):** a Log out button at the foot of the `AccountLayout` nav — always visible on every account page, touch-friendly, posts `/logout`.
- **Header dropdown (kept, fixed):** "Account" is now a button that toggles the menu on click/tap as well as hover (`group-hover:flex` retained for desktop hover), closes on navigation, and carries `aria-haspopup`/`aria-expanded`. Log out inside it is unchanged.
- Admin keeps `AdminLayout`'s Log Out. `POST /logout` itself is untouched: session ends, account cart stays in the database (stage 10 semantics intact).

## 6. Tests and gates

`tests/auth_split.rs` (8 new tests): both doors render for guests; customer door rejects admin credentials with no session (account and admin both still bounce); admin door rejects customer credentials likewise; bad password is still a bad password on both doors; guest `/admin/products` deep-link returns after admin login; guest `/account/addresses` still returns via the customer door; signed-in users are sent home from both doors; a guest POST to an admin write lands on `/admin/login` (and a signed-in customer still 403s). Existing suites updated: `tests/admin.rs` now signs the seeded admin in through `/admin/login` and asserts the guest redirect exactly; `tests/cms.rs` guest leg likewise. The throttle leg (`tests/harden.rs`) is untouched — it posts customer credentials to the customer door.

Gates (from `store/app`): `cargo fmt --check` clean; `cargo test` **101 passed / 0 failed** (93 prior + 8 new); `npm run check` clean (45 files); `npm run build` succeeded. No `unwrap()`/`expect()` in the new handler/middleware code.

## 7. HTTP walk (cold server, port 8001)

Guest: `/admin/products` → 302 `/admin/login`; the admin login returns to the intended `/admin/products` and renders `AdminProducts`. Wrong doors: customer credentials at `/admin/login` bounce back with "Admin only…" beside the email and no session (`/account` still → `/login`); admin credentials at `/login` bounce with "This is an admin account…" and `/admin` still → `/admin/login`. Customer: login at `/login` (with a guest cart line added first) → `/account`, account page renders, the sidebar logout POST → `/`, and `/account` bounces to `/login` afterwards. Sidebar/header affordances confirmed in the built bundles (`Log out` in `AccountLayout`, click-toggle in `StoreLayout`).

Stage 06's `fail: no sandbox credentials` is untouched by this stage, as before.
