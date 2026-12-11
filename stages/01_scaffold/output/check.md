# 01_scaffold — check

**pass**

```
$ cd app && cargo check
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5m 01s
exit=0, 0 warnings
```

```
$ sqlite3 app/storage/app/database.sqlite '.tables'
cache           failed_jobs        job_batches     migrations     users
cache_locks     job_batch_jobs     jobs            sessions
```

`users`, `sessions`, `cache`, `cache_locks` and the queue tables are present; 3 migrations ran.

Also verified beyond the letter of the check: `GET http://127.0.0.1:8000/` returned 200 and the
Inertia `Welcome` page rendered in headless Firefox (`Laravel Rust v0.3.0`), so the app compiles,
migrates and serves.
