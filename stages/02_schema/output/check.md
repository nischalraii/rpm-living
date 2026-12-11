pass

`cd app && cargo test` → exit 0, 8 passed, 0 failed (6 schema tests + 2 scaffold tests).
`laravel migrate:fresh --seed` → 12 migrations ran, database seeded.
`sqlite3 app/storage/app/database.sqlite 'select count(*) from products'` → 10
(8 active catalogue products + 2 inactive).
Money columns report type INTEGER; the helmet has S/M/L/XL variants.
