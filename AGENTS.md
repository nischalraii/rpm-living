# Store on Laravel Rust — RPM Living

Plans and drives the build of the RPM Living motorcycle-apparel store (Kathmandu, NPR) on Laravel Rust: the output that leaves this workspace is a working app in `app/`.

## Where things live

| Folder | What it holds |
|---|---|
| `frontend/` | design source of truth: the supplied prototype, its 27 local images, generated `catalogue.json` |
| `stages/` | the build, in execution order, one contract per stage |
| `_shared/` | factory: scope, schema, conventions, payment rules, environment, decisions |
| `_tools/` | `links.py` (link/input check), `extract_catalogue.py` (regenerates the catalogue), `shot.sh` / `shot_prototype.sh` (headless Firefox screenshots), `index.py` |
| `_templates/` | blank stage contract |
| `app/` | the Rust app, created by stage 01 |

## Route by what just happened

| If | Go to | Then stop at |
|---|---|---|
| starting the build, nothing installed | [01_scaffold](stages/01_scaffold/CONTEXT.md) | its check: `cargo check` |
| scaffold compiles | [02_schema](stages/02_schema/CONTEXT.md) | its check |
| asked to change how something looks | [frontend/CONTEXT.md](frontend/CONTEXT.md) | the porting rules there |
| asked what products/prices exist | [frontend/catalogue.json](frontend/catalogue.json) | the generated file |
| asked what is in scope | [_shared/scope.md](_shared/scope.md) | the lists there |
| asked what guests vs members can do | [_shared/access.md](_shared/access.md) | the matrix |
| asked how the homepage/CMS works | [_shared/cms.md](_shared/cms.md) | the tables there |
| asked about money, eSewa, Khalti, COD | [_shared/payments.md](_shared/payments.md) | the rules there |
| asked what the database looks like | [_shared/data-model.md](_shared/data-model.md) | the table |
| asked whether the machine can build this | [_shared/environment.md](_shared/environment.md) | the gap table |
| a decision is still open | [_shared/decisions.md](_shared/decisions.md) | the assumed default |
| asked for status | scan `stages/*/output/` and any `check.md` | report what exists |

## The one rule

Nothing moves to the next stage until the last one's check passes. A failing check stops the build there; fix the stage, not the contract.
