# 13_auth_split — two login doors, visible logout

One job: separate the admin and customer login screens and make customer logout unmissable, per the user's 2026-12-11 choices: admin door at `/admin/login`, wrong-door attempts rejected with a clear message, customer Log out in both the account sidebar and the header dropdown.

## Inputs

- Working (this run): `../12_search/output/report.md` (current gates: 93 tests, all green)
- Reference (every run): `../../_shared/access.md` (canonical principal matrix — stage 13 amends its login/admin rows and logout rules)
- Reference (every run): `../../_shared/scope.md` (login/register already ship; accounts line gains the split wording)
- Reference (every run): `../../_shared/conventions.md` (routes, validation on input structs, no `unwrap()` in handlers)
- From the code (audit, already done): `app/src/http/handlers/auth.rs` (`login`, `show_login`, `#[laravel::auth::page(login)]`), `app/src/http/middleware/require_admin.rs` (guest → `/login`), `redirect_if_authenticated.rs` (customer → `/account`, admin → `/admin`), `app/src/routes/web.rs` (the `/admin/*` `Authenticate`+`RequireAdmin` group, POST `/login` throttle), `app/resources/js/pages/Login.tsx` (customer copy, patched), `components/AccountLayout.tsx` (no logout), `components/Header.tsx` (hover-only dropdown, `group-hover:flex`, Log out inside), `components/AdminLayout.tsx` (correct "Log Out" button — the counterexample).

Do NOT load: payments or cart contracts except where test suites cross them; stage 06's sandbox fail is out of scope and stays.

## Process

1. **Two doors, one auth handler shape.** Keep `POST /login` for customers. Add `GET/POST /admin/login` rendering Inertia `AdminLogin` (admin chrome: RPM LIVING Admin, "Sign in to manage the store", no remember-me ambiguity, no Register link). Register `#[laravel::auth::page(admin_login)]` on the handler per the auth guide so framework guest redirects resolve correctly.
2. **Wrong-door rejection (user choice 2).** After `auth.attempt` succeeds, check the door: on `/login`, an `is_admin` user is rejected (no session kept) with a flash/message pointing to `/admin/login`; on `/admin/login`, a non-admin is rejected with an admin-only message. Implement by checking `user.is_admin` before finalizing the session, or logging out immediately when wrong — never leave a session established for the wrong door. Failed/rejected attempts redirect back with the error; do not merge the guest cart on a rejected login.
3. **Guest routing.** `/account/*` guests keep going to `/login` and returning via `Redirect::intended` (today's behaviour, proven by `tests/access.rs`). Guests hitting `/admin/*` go to `/admin/login` and return to the intended admin page after a correct admin login. This means `RequireAdmin` (and the `Authenticate` group for `/admin/*`) must send guests to `/admin/login` — verify how the framework's `Authenticate` resolves its redirect target (it uses the `#[laravel::auth::page]` registration); if it only knows one login page, override `RequireAdmin`'s guest branch and order middleware so `/admin/login` itself is reachable signed-out (outside the admin group, `RedirectIfAuthenticated` applies), while every other `/admin/*` still 403s non-admins. Direct link to `/admin/login` must show the admin screen.
4. **Customer logout visible (user choice 3).** Add a Log out button to the `AccountLayout` sidebar (posts `/logout`, visible on every account page, touch-friendly, matching the sidebar styling). Keep the header-dropdown Log out, but make the dropdown work without hover: click/tap on "Account" toggles it (or keep hover on desktop AND click-to-open; it must be reachable on touch — no `group-hover`-only affordance). Admin keeps `AdminLayout`'s Log Out. `POST /logout` handler itself is unchanged (stage 08/10 semantics: account cart untouched).
5. **Copy hygiene.** `Login.tsx` is now purely the customer screen ("Sign In", register link). `AdminLogin.tsx` carries the ops copy formerly on `Login.tsx` ("Sign in to manage products, orders and cash collection"). Signed-in redirects stay: customer → `/account`, admin → `/admin` (`RedirectIfAuthenticated` on both GET doors; an admin signed in visiting `/admin/login` goes to `/admin`).
6. **Tests.** Update existing suites that post to `/login` as the admin (`tests/admin.rs`, `tests/cms.rs`, `tests/harden.rs` admin legs) to use `/admin/login`. New coverage (`tests/auth_split.rs` or additions): customer door rejects admin credentials and keeps no session; admin door rejects customer credentials; customer deep-link to `/account/*` still returns via intended; guest `/admin/products` lands on `/admin/login` and returns after admin login; signed-out access to both login GETs is 200; signed-in admin visiting `/login` still → `/admin` (per RedirectIfAuthenticated) regardless of the POST rejection. Keep the guest-cart merge tests green through the customer door.
7. Run `cargo fmt`, `cargo test` (expect 93 prior + new, all green except stage 06's known sandbox fail which is a check file, not a test), `npm run check`, `npm run build`.

## Outputs

- Admin login screen + split doors and guest routing in `app/`, logout affordances in `AccountLayout`/`Header`.
- `output/report.md` — the two doors as shipped, the guest-redirect mechanism chosen (including how `Authenticate` was pointed at `/admin/login`), wrong-door behaviour, logout placements, gates + walk results.
- Amendments landed in the same change: `_shared/access.md` (login rows, `/admin/*` guest target, logout rule), `_shared/scope.md` (accounts line), `_shared/decisions.md` (D14 — two login doors), `CONTEXT.md` pipeline row.

## Check

```
cd app && cargo test && npm run check && npm run build
```

Require all tests green (93 prior + new), then over HTTP from a cold server: guest `/admin` → `/admin/login` → admin login → intended admin page; customer credentials at `/admin/login` rejected with the admin-only message and no session; admin credentials at `/login` rejected pointing to `/admin/login`; customer login via `/login` still merges the guest cart; customer logout reachable from the account sidebar and by tapping Account in the header. Write `check.md`: `pass` or `fail: <why>`.
