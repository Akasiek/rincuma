# Rincuma on Laravel Rust: prototype findings

This prototype checks whether Rincuma could move from Axum, Toasty and Nuxt to Laravel Rust, Inertia and Vue.

## What the prototype covers

- Session auth: register, log in, log out, a login rate limit and guest redirects (adapted from movie-snob).
- Projects: list, create and inline rename, scoped to the owner.
- Unique project names per user, ignoring case and outer whitespace. This is the same rule as Rincuma issue #9:
  - A Postgres expression index, `(user_id, lower(btrim(name)))`, written as raw SQL in a Rust migration.
  - A check in the handler that returns a field error through `invalid!`.
  - The owner's row is locked with `lock_for_update()` inside `db::transaction`, so two requests can't both see a name as free.
- An ownership policy: `ProjectPolicy::update` is checked by the form type with `authorize(.., route("project"))`.
- Inertia pages in Vue: auth, the projects list and a rename row. Errors are kept per form through error bags (`create_project`, `rename-{id}`).
- Tests with `#[laravel::test]`: 5 auth tests, 7 project tests and 3 home page tests.

## Compared with the current stack

| Concern | Current Rincuma | Laravel Rust |
| --- | --- | --- |
| API layer | REST handlers, request/response structs, TS types kept by hand | Inertia props; no API layer |
| Form errors | 4xx JSON mapped to fields in vee-validate | Validation and `invalid!` errors land on the field automatically |
| Authorization | Owner checks written in each handler | `#[policy]` plus `authorize` on the input type |
| Transactions | Executor passed explicitly | Every query inside `db::transaction` joins it, model queries included |
| Expression SQL | Toasty `order_by` takes field paths only, hence the stored `due_sort_at` | `db::raw!` works in filters, orderings and selects |
| Migrations | Generated SQL; hand-written ones need a copied snapshot and a history id | Rust files; schema builder plus raw SQL |
| Row locks | None | `lock_for_update`, `shared_lock`, `skip_locked` |
| Tests | SQLite via `push_schema`; Postgres-only tests are ignored | Real Postgres; each test runs in a rolled-back transaction |
| Input trimming | Manual `trim()` | Default middleware trims every input |
| Time | jiff | jiff (in `Cargo.lock`, under `laravel::time`) |

## Friction found

- The CLI has no `laravel create`. `laravel new <name> --rust` run without a TTY picked React, so the frontend was switched to Vue by hand.
- Column `is_distinct_from` doesn't accept an `Option`. Optional filters are added with `if let`.
- The schema builder has no expression indexes, so a raw `CREATE UNIQUE INDEX` is needed (the same as Toasty).
- Tests need a running Postgres. `compose.yaml` starts one on port 5433, because 5432 is taken by Rincuma's own database.
- Each test runs inside a transaction, so the race the row lock prevents can't be shown in a test. It needs a separate concurrency check.
- movie-snob uses `laravel-rust` 0.1 and this app uses 0.3. Everything copied from movie-snob compiled unchanged.
- This is a beta framework: the docs are good, but there are no outside answers when something breaks.

## Verified

- `laravel migrate` ran all 4 migrations on the compose Postgres.
- `cargo test`: 148 passed, 0 failed (accounts and auth from #14, the app shell from #15, projects and tags from #16, tasks from #17, due dates and views from #18, repeating tasks from #19, task reminders from #20, and the installable app from #21 included). Reminder tests fake ntfy with `client::fake()` and pin the minute with `travel_to`. The whole suite runs in well under a second.
- Test note: errors of a named form are checked with `assert_invalid_in("create_project", &["name"])`, not `assert_redirect_back_with_errors`. The failure message said exactly that.

## Not verified yet

- The production image was built and run on amd64 only: s6 ran `init`, then `serve` and `schedule:work` as `rincuma`, and `docker stop` finished cleanly in 3 seconds. The arm64 build is untested.
- Reminders were checked end to end in dev against a local fake ntfy endpoint, not a real ntfy server.
- Installing the app (#21) was not tried: the production image serves the manifest and icons and the page head links them, but the install on Android and desktop Chrome is a manual check.

## Revised estimate for the full rewrite

About 2–3 weeks of focused work, down from 2–4. The auth and projects slice took one session at about 1,100 lines.

1. Backend, about 1 week:
   - Models and migrations for tasks, tags, projects and navigation preferences.
   - Port the recurrence, due date and completion logic. Most of it is plain Rust on jiff and can be copied.
   - List filters: Toasty workarounds such as `due_sort_at` become raw orderings, or can stay as they are.
2. Frontend, about 1–1.5 weeks:
   - Nuxt pages become Inertia pages.
   - `useFetch` and REST calls become props; vee-validate forms become `<Form>`.
   - reka-ui, Tailwind v4 and Tiptap components carry over mostly unchanged.
   - The PWA setup needs to be redone without Nuxt modules.
3. Data move, about 1–2 days: copy users, projects, tags, tasks and preferences from the old database. Passwords: check that the hash format is compatible.

## Running it

See [README.md](README.md) for development, production and moving sessions and cache to Redis.

The production `compose.yaml` has two services, app and Postgres:

- The `Dockerfile` builds in four stages: Vite assets, a release binary, s6-overlay, and a slim Debian runtime that runs as a non-root user.
- s6-overlay supervises two services, `serve` and `schedule:work` (task reminders), defined in `docker/s6/`. Before they start, the `init` oneshot generates `APP_KEY` on first start (kept in the storage volume), runs `migrate --force` and creates the first admin. No Laravel CLI is needed on the server.
- The database connection is built from `DB_*` variables in `src/config/database.rs`; `DATABASE_URL` still takes priority.
- Sessions and cache are stored in Postgres; queued jobs run inline (`QUEUE_CONNECTION=sync`). No Redis and no worker.
- HTTPS is left to a reverse proxy. `src/app.rs` trusts forwarded headers only from private networks.
