# Issue factory

A single-user local tool that shows GitLab work items as items travelling factory lines. Back end in Rust (axum, sqlx, Postgres), front end in Vue 3 + TypeScript + Vite.

## Vocabulary (the same word everywhere: code, tables, configuration keys, UI)

- **line**: a process pipeline (functional requirements, technical requirements, client bugs, development).
- **step**: one stage of a line, identified by a GitLab scoped label (e.g. `dev::review`), with `places` (items worked at once) and `expected_days`.
- **station**: how a step is drawn on screen. **belt**: where items beyond the places wait before a station.
- **feeds**: a line feeding another line. **exits**: legitimate ways out of a line (e.g. closed without development). **ends_at**: the final state of a line that feeds nothing.
- **feature**: a group of work items across lines; never itself on a line.
- **check**: a requirement on work items (e.g. a task identifier pattern).
- **sync**: pulling from GitLab into Postgres, on a button click or at start-up.
- **work_item**, **label_change**, **merge_request**: the synced GitLab data.

## Architecture rules (hard)

- The file tree alone must say what each part does: find a thing and its purpose from names and layout, without searching.
- One concept per file, named after it. The same word for the same concept everywhere.
- No catch-all names: no `utils`, `helpers`, `common`, `misc`, `shared`, no `types.rs` dumping ground, no `mod.rs`-only logic.
- Every crate's `lib.rs` and every front end folder's entry file starts with one or two sentences saying what it is for and what it must not contain.
- No speculative placeholder files for later phases; planned parts are listed below, not created.
- Crate dependency directions are fixed and enforced by each crate's `Cargo.toml`: `flow`, `gitlab`, `store`, `config` depend on `domain` only; `sync` on `domain`, `gitlab`, `store`; `api` on everything.

## Tree (phases 1 and 2 exist now)

```
issue-factory/
├─ CLAUDE.md             this file
├─ factory.yaml          example configuration: lines, steps, exits, checks, feature source
├─ docker-compose.yml    database (postgres:17), backend, frontend; `docker compose up` starts all
├─ .env.example          environment variables (copy to .env)
├─ mockup/project/       sources of the design mock-ups published as the "Issue flow board" artifact
│                        (Factory.dc.html = the factory floor the front end must match); not part of the app
├─ backend/              Cargo workspace (`cargo build|test|clippy` run here), Dockerfile
│  ├─ .cargo/config.toml sets TS_RS_EXPORT_DIR for the type export
│  └─ crates/
│     ├─ domain/         [phase 1] vocabulary as types only, no I/O: work_item, iteration, line, step, feature,
│     │                  feature_membership, label_change, merge_request, check, factory (the whole validated configuration)
│     ├─ config/         [phase 1] reads factory.yaml, validates it into domain types (one validate_*.rs per concern)
│     ├─ flow/           [phase 2] pure calculations, one rule per file, assembled by floor_snapshot.rs (input, output types, `floor_snapshot()`):
│     │                  working_days, step_at, next_step, item_position, time_in_step, station_load, station_state, item_age,
│     │                  compiled_checks, item_warnings, item_schedule, exit_count, released, feature_progress;
│     │                  test_fixtures.rs (unit-test builders), tests/mockup_floor.rs (the mock-up's data, its states asserted)
│     ├─ gitlab/         [phase 3] GitLab client; lib.rs header only for now
│     ├─ store/          [phase 1] Postgres pool + embedded migrations (crates/store/migrations/*.sql); no queries yet
│     ├─ sync/           [phase 3] runs gitlab into store; lib.rs header only for now
│     └─ api/            [phase 1] axum server and binary entry; one file per route in src/route/
└─ frontend/             Vue 3 + TS + Vite, Dockerfile
   └─ src/
      ├─ api/            [phase 1] one file per back end route (health.ts, factory.ts); generated/ = types from Rust
      └─ app/            [phase 1] main.ts, App.vue, theme.css
      planned, not created: floor/layout, floor/scene, feature, station, team, sync
```

Flow conventions: time is never read from a clock (`now` is a parameter); durations are working days (Mon-Fri, UTC); a work item is open unless its state is `closed`; merge requests in state `closed` are ignored.

Phases: 1 skeleton, 2 flow calculations (`flow`, done), 3 GitLab sync (`gitlab`, `sync`), later the factory canvas (`floor/*`, `station`, `feature`, `team`, `sync` folders of the front end).

## Commands

- Back end: `cd backend && cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.
- Regenerate the TypeScript types after changing a type served by the API: `cd backend && cargo test export_bindings`. Files are written to `frontend/src/api/generated/` (path set in `backend/.cargo/config.toml`) and are committed; never edit them by hand. A type is served to the front end when it has `#[derive(TS)]` and `#[ts(export)]` (in `domain`, or the snapshot types in `flow`). Give `i64` fields `#[ts(type = "number")]` (ts-rs would say `bigint`, but JSON carries a number).
- Front end: `cd frontend && npm install && npm run build` (type checks with vue-tsc), `npm run dev` for the dev server on 5174 (proxies `/api` to `BACKEND_URL`, default `http://localhost:8700`).
- Everything: `docker compose up` (database on host port 5433, back end on 8700, front end on 5174).
- Back end environment: `DATABASE_URL`, `FACTORY_CONFIG` (path to factory.yaml), `GITLAB_URL`, `GITLAB_TOKEN` (the last two unused in phase 1). The back end fails at start-up with a clear message if the database is unreachable. Never invent or commit a token.

## Windows toolchain note

The local Rust toolchain is `stable-x86_64-pc-windows-gnu` without a complete MinGW (no `as.exe`), so crates that link Windows APIs through `raw-dylib` (windows-sys 0.60+, windows-link) fail with `dlltool ... CreateProcess`. `backend/Cargo.lock` therefore pins older releases of `tokio`, `mio`, `socket2`, `hyper-util`, `chrono`, `parking_lot(_core)`, `home` and `winapi-util`, and uses sqlx 0.8. Do not run a blanket `cargo update`; with a real MinGW or the MSVC toolchain installed the pins can be lifted. The Docker build is unaffected. Also put the `self-contained` MinGW folder of the toolchain on PATH for local builds (`.../toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained`).
