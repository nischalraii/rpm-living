# Conventions

Code rules every stage follows. Where a rule is about money or gateways, `payments.md` holds the detail; this file holds the shape.

## Money

- Integer **paisa** everywhere (NPR × 100): columns, structs, JSON, gateway amounts.
- Format for display only, at the edge (React component): `NPR 48,500` — grouped thousands, no decimals. Never store or compute with floats.
- At the gateway boundary: eSewa takes rupees with two decimals, Khalti takes paisa. Convert in one place, from the stored integer.
- A price that arrives from the client is a claim, not a fact. Recompute from the database before it becomes an order.

## Proving things are correct

- Totals are computed by one function on the server; the storefront, cart and checkout all call it. No second implementation in the UI.
- Webhook handlers are idempotent: guarded by order status and a recorded event id, not by trust in single delivery.
- Anything that changes stock or money runs inside a database transaction.

## Rust and framework style

- Follow the skeleton's own layout and idioms; it is a Laravel-shaped app in Rust, so read the framework guide for a topic before inventing a pattern.
- `rustfmt` clean; no `unwrap()`/`expect()` in request handlers or webhook code — return the framework's error type.
- Validation lives on input structs (`#[validate(...)]`), not in handler bodies.
- Keep dependencies few; pin `Cargo.lock` because the framework is pre-1.0 and churns.

## Naming and paths

- Routes: plural nouns, kebab-case (`/products`, `/checkout/success`).
- Admin routes under `/admin`, protected by auth plus an admin check.
- Views live with the rest of the app's views; admin is Inertia/React, storefront is server-rendered.
- Secrets come from `.env` only. `.env.example` gets every key with an empty or fake value.

## Tests

- Each stage adds tests for its own behaviour; a stage's check runs them.
- Tests use the framework's application testing, one real request, not a mock of our own code.
- Payment gateways sit behind one trait so tests use a fake; one manual sandbox run per enabled method happens in stage 06 and is recorded in its report.

## Frontend

- The design comes from `../frontend/prototype.html`; its data arrays do not. Read `../frontend/CONTEXT.md` before porting a screen.
- Tailwind v4 theme tokens defined once; no CDN, no per-page ad-hoc colours.
- TypeScript and Vite: port components, do not paste browser-Babel JSX.
