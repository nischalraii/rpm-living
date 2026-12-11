# 01_scaffold — toolchain in, app running

One job: get a Laravel Rust app that compiles, migrates and serves, on SQLite.

## Inputs

- Reference (every run): `../../_shared/environment.md` (the gap table and the exact install commands)
- Reference (every run): `../../_shared/decisions.md` — D3 (SQLite), D7 (stage 01 scaffolds the app inside this workspace)

Do NOT load: other stages, `data-model.md`, `payments.md`. Nothing here needs the store's shape.

## Process

1. Re-check the gap table. If a required tool is missing, install it with the command listed there; do not substitute another install path.
2. Confirm the Laravel CLI is the new one: `laravel --version` must print `Laravel CLI`. If it prints `Laravel Installer`, fix PATH order before continuing — the old Composer installer will scaffold the wrong thing.
3. From the workspace root, run `laravel new app --rust`. The app appears at `app/`.
4. In `app/Cargo.toml`, replace the `database-postgres` feature with `database-sqlite`.
5. In `app/.env`: `DB_CONNECTION=sqlite`, `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`. Create the database file if the app expects it to exist. Add the keys from `payments.md` as empty placeholders only, and mirror them in `.env.example`.
6. First build with `CARGO_BUILD_JOBS=1` to stay inside 3.7 GB of RAM.
7. `laravel migrate`, then start the dev server and confirm the skeleton page renders.

## Outputs

- `app/` — the scaffold, configured for SQLite, with a built binary.
- `output/report.md` — tool versions actually used, the `Cargo.toml` feature line, the `.env` keys set, first-build wall time, and anything that deviated.

## Check

Run `cd app && cargo check` and require exit 0. Then confirm the migrated database has the skeleton's tables:

```
sqlite3 app/storage/app/database.sqlite '.tables'
```

Expect at least `users` and the session/cache tables. Write `check.md` beside the report: `pass`, or `fail: <why>`.
