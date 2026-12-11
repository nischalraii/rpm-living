# Environment — can this machine build it?

Checked 2026-12-10 (stage 01 ran the same day; this table is the post-install state).

## Requirements

| Requirement | Needed | Found | Status |
|---|---|---|---|
| Rust | 1.99+ (`rustc`, `cargo`) | 1.100.1 in `~/.cargo/bin` (rustup) | ✅ |
| Node | ^22.18 \|\| ^24.11 \|\| >=26 | v22.24.0 in `~/.local/node/bin` (tarball), npm 10.9.9 | ✅ |
| npm | current | 10.9.9 (bundled with Node 22 tarball) | ✅ |
| Laravel CLI | new `Laravel CLI`, `~/.laravel/bin` | CLI 0.5.2, first on PATH; old `Laravel Installer 5.33.0` still in `~/.local/bin` | ✅ keep PATH order |
| git | any | 2.56.1 | ✅ |
| cc / ld / make / pkg-config / perl | present | all present | ✅ |
| OpenSSL headers | TLS for eSewa/Khalti calls | `/usr/include/openssl/ssl.h` | ✅ |
| Database | SQLite / MySQL / PostgreSQL | SQLite 3.54.1; app on `database-sqlite`, file `app/storage/app/database.sqlite` | ✅ |
| Disk | a few GB for `target/` | 390 G free | ✅ |
| CPU / RAM | — | 2 cores / 3.7 GB | ⚠️ slow first build |
| Gateway credentials | eSewa (`EPAYTEST` product code + secret), Khalti test merchant | none in the project | ❌ owner must supply |
| Gateway return URLs | eSewa/Khalti redirect the browser back, so `localhost` works locally; production needs the real domain registered in both dashboards | — | ⚠️ production only |
| Browser | visual UI checks | Firefox 161.0.1 (`/usr/bin/firefox`), headless screenshots work | ✅ use `_tools/shot.sh`; Chrome is absent |

## How each gap was closed

```
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
sh /tmp/rustup-init.sh -y --profile minimal --default-toolchain stable

# Node 22 LTS — official tarball, no version manager was installed
curl -fsSLO https://nodejs.org/dist/v22.24.0/node-v22.24.0-linux-x64.tar.xz
tar -xJf node-v22.24.0-linux-x64.tar.xz -C ~/.local && mv ~/.local/node-v22.24.0-linux-x64 ~/.local/node

# Laravel CLI — prints "Laravel CLI 0.5.2"
curl -fsSL https://laravel.com/install.sh | sh
laravel --version
```

PATH line in `~/.bashrc` (new CLI before the old Installer):

```
export PATH="$HOME/.local/node/bin:$HOME/.laravel/bin:$PATH"
```

That block sits **above** the `[[ $- != *i* ]] && return` guard in `~/.bashrc`, and `~/.bash_profile` sources `.bashrc`, so login and interactive shells both resolve `cargo`, `node` and `laravel`. A shell that sources neither (e.g. `sh -c`, some IDE tasks) still sees only the system PATH, where the OS `node` is 20.x and unsupported: run `cargo`/`npm` from a normal bash terminal.

## Notes

- None of these need root, and none are architectural — they are installs.
- The existing `laravel` on PATH is the Composer-installed *Installer* for PHP Laravel. The new CLI installs elsewhere; PATH order decides which wins. Stage 01's check catches the wrong one.
- First build on 2 cores / 3.7 GB: `CARGO_BUILD_JOBS=1` was enough. Measured — scaffold first build 1252 s, SQLite rebuild 739 s, `cargo check` its own long pass. Budget minutes, not seconds, for any dependency change.
- `/usr/bin/time` is not installed; measure with `date`.
- PHP 8.5 / Composer 2.10 on this machine are irrelevant to this project.
- Screenshots: Firefox is installed but a running instance makes plain `--headless` fail ("Firefox is already running"), so capture with a throwaway profile — `_tools/shot.sh` does this, saves a PNG and a downscaled readable copy. Verified 2026-12-10 against `frontend/prototype.html`: page styling and images rendered.
