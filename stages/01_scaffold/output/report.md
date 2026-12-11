# 01_scaffold — report

Run 2026-12-10. Toolchain installed for this run, app scaffolded at `app/`, running on SQLite.

## Tool versions actually used

| Tool | Version | Where |
|---|---|---|
| rustc / cargo | 1.100.1 | `~/.cargo/bin` (rustup, `minimal` profile) |
| Node | v22.24.0 | `~/.local/node/bin` (official linux-x64 tarball) |
| npm | 10.9.9 | ships with that Node |
| Laravel CLI | 0.5.2 | `~/.laravel/bin` (from `laravel.com/install.sh`) |

`laravel --version` prints `Laravel CLI 0.5.2`, so the new CLI wins over `Laravel Installer 5.33.0`
in `~/.local/bin`. PATH line added to `~/.bashrc`:

```
export PATH="$HOME/.local/node/bin:$HOME/.laravel/bin:$PATH"
```

The Laravel installer also appended `. "$HOME/.config/laravel-cli/env.sh"` to `~/.bashrc`.

## Scaffold

`laravel new app --rust` from the workspace root. Reported times:

| Step | Time |
|---|---|
| starter app downloaded | 2.12 s |
| npm dependencies installed | 31.81 s |
| application compiled (first `cargo build`) | 1252.48 s (~20m52s) |

## SQLite

`app/Cargo.toml`:

```toml
laravel-rust = { version = "0.3", features = ["database-sqlite", "redis", "sqs"] }
```

`database-postgres` replaced by `database-sqlite`; `redis` and `sqs` kept as the scaffold shipped them.

`app/src/config/database.rs` reduced to `Database::from_env(env)`. The scaffold additionally
registered a hardcoded `postgres://postgres@127.0.0.1/laravel` connection named `postgres`; with
the Postgres driver gone that connection could not be used, and leaving it would have failed at
config parse or startup. `ConnectionConfig` is gone from its imports.

`.env` and `.env.example` both set:

```
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Database file created at `app/storage/app/database.sqlite`.

Payment placeholders added to both files, empty except the documented test base URLs:

```
ESEWA_PRODUCT_CODE=
ESEWA_SECRET_KEY=
ESEWA_BASE_URL=https://rc-epay.esewa.com.np
KHALTI_SECRET_KEY=
KHALTI_BASE_URL=https://khalti.com
```

## Build and run

- Rebuild after the feature swap: `cargo build` finished in **12m19s** with `CARGO_BUILD_JOBS=1`.
- `laravel migrate` ran all 3 migrations: users, cache, jobs.
- `npm run dev` starts three processes (server, queue worker, Vite). The Rust server binds
  `127.0.0.1:8000`; Vite binds `localhost:5173` (IPv6 `[::1]`).
- `GET /` returns 200 and renders the Inertia `Welcome` page (`Laravel Rust v0.3.0`). Verified in
  headless Firefox with `_tools/shot.sh`: full page rendered, fonts and the welcome graphic loaded.

## Deviations

- Removed the dead Postgres connection block from `app/src/config/database.rs` (see above); the
  stage contract only names `Cargo.toml` and `.env`, but leaving it would not have started.
- First page load was briefly unstyled while Vite optimized dependencies: the manifest was not yet
  written, so the server logged `vite: unable to read the Vite manifest`. Once Vite reported
  `ready`, the same URL served the dev asset tags and rendered. Not a defect; relevant to any
  scripted smoke test that races Vite.
- `/usr/bin/time` is not installed, so wall times were measured with `date`.
- The scaffold leaves `APP_NAME=Laravel` and the default welcome page; identity strings belong to
  stage 03.
