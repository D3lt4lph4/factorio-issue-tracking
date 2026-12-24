# Issue factory

A single-user local tool that shows GitLab work items as items travelling factory lines. Back end in Rust (axum, sqlx, Postgres), front end in Vue 3 + TypeScript + Vite.

## Vocabulary (the same word everywhere: code, tables, configuration keys, UI)

- **line**: a process pipeline (functional requirements, technical requirements, client bugs, development).
- **step**: one stage of a line, identified by a GitLab scoped label (e.g. `dev::review`), with `places` (items worked at once) and `expected_days`.
- **station**: how a step is drawn on screen. **belt**: where items beyond the places wait before a station.
- **storage**: an optional tank before the first step of a line (`storage: { name, label, capacity?, priority_prefix? }`), holding open work items not started yet: they carry its label and no step or exit label (a step label wins: the item has started). Stored items are not a queue: not on a belt, no age tone, never late in a step, never a bottleneck; only `checks` warn. Ordered by **priority** (scoped label `priority::<n>` by default, lower first), then longest stored. Overflowing above its capacity.
- **station states**: running, bottleneck, blocked, starved (empty and nothing waits, not even in the storage before it), **idle** (empty while the storage before it holds items). A storage never blocks the line feeding it.
- **silo**, **rocket**: every line has a silo: a large one at the end of a line that `ends_at`, a small one beside the last station of a line that feeds another. A rocket is one GitLab iteration (both dates known, started by today); it carries the closed work items whose last step was on the line and whose closing day (UTC) falls within the iteration's dates, whatever iteration they were planned in. An item that moved on to another line is in no rocket until it is closed, then in the rocket of the line of its last step; one closed through an exit or never started is in none. The rocket of the current iteration is **loading** (its items are listed); those of ended iterations are **launched** (a count each, the most recent first). An iteration without a title is named by its end date ("Sprint to 19 Dec"). Without any iteration the silo shows the line's total.
- **category**: an optional label per line (`category: "cat::dev"`) that every work item of the line carries; two lines never share one. A line that names a category holds a work item only when it carries the category and a step, storage or exit label of the line; a line that names none holds any item carrying one of its labels.
- **train**, **column**, **platform**, **track**, **station**, **yard**, **group**, **factory**: a line that ends may say `ships_by: train` (default `rocket`): it is then drawn as a column that ends at a platform, which shows what a silo shows (its panel says train and departures). A column flows down (`flows: down`, the default: storage on top, then for each step a belt and its station, the platform at the bottom) or up (`flows: up`: the same upside down). The floor is up to three walled factories 60 tiles apart: the main one on the left holds every line that is not a column, and the ore; on its right, the columns flowing up form a factory, their platforms level under a track along its top, above the factory of the columns flowing down, their platforms level on a track along its bottom. A factory without lines is not drawn, and a column factory is named after the group of its first column. Columns stand side by side in file order; consecutive ones naming the same `group` stand together in a frame with that name. The track under the platforms of a column factory, with those platforms, is a station. One closed track links each pair of factories (three with three factories, one with two, none with one) and the tracks never cross: the track of the main factory and of a column factory leaves the main one by its east wall, crosses the column factory along its station and comes back around it to enter the main one by its north wall (south for the columns flowing down); the track of the two column factories is a rectangle on their east side. Every track passes each wall through a gate. A factory has a yard, a strip of free ground inside its east wall, where the track that does not serve its columns runs beside a platform built for it. Each track has one train that stands at its two stops in turn, for show: on a track with a station, an engine and one wagon per platform filled according to that line's count; on the other, an engine and four wagons. The view opens on the main factory when the floor has several, and the "Go to" row glides it to a factory or to the whole floor. No line may feed a line shipping by train, it has no exits, and `flows` is refused on a line that does not ship by train. A column has no loader arms, and items do not travel along it: they appear at their place. A line that takes only work items created by e-mail has a mailbox for a storage and a blue bay.
- **client**, **only**: the `clients` section lists the clients (a label, projects, or both); a work item belongs to the first client, in file order, whose label it carries, failing that the first whose projects contain its project. A line may be restricted with `only: { client: acme, by_email: true }` to the work items of a client, to those created by e-mail (GitLab's type `ticket`) or not, or both. Lines told apart this way may share a category and labels, as belts of one process: a work item goes to the first, in file order, that takes it, for its step, storage, exit, spilled pile and rocket alike; two lines sharing a label are refused when the earlier one has no `only`, unless they name different categories: the category of the work item then says which line holds it. `only: { no_other_category: true }` restricts a line to the work items carrying no category of another line.
- **stray**: an open work item that no line holds. It is **spilled** when a line claims it: it carries the category of a line (the first such line in file order), or failing that a step, storage or exit label of a line without its category; it lies below the first belt of that line. Otherwise it is **ore**.
- **ore**, **patch**: with `ore: true` the ore is grouped into patches on a strip left of the lines, one per subgroup or project directly inside a read group (`acme/product/mobile/app` read through `acme/product` gives the patch `mobile`; a project inside no read group gives a patch named by its full path); the largest first, each sized by its count. Without the `ore` key no patch is shown. Spilled items list their items the longest untouched first; the panel of a patch lists them under their project, the project holding the most first.
- **feeds**: a line feeding another line. **exits**: legitimate ways out of a line (e.g. closed without development). **ends_at**: the final state of a line that feeds nothing.
- **feature**: a group of work items across lines; never itself on a line. With the `epic` source a sync also reads the open epics of the configured groups (subgroups included): only those have a card, even with no work item yet, and an epic closed in GitLab has none. A card counts the feature's open work items wherever they are: those in a storage or on no line are "not started". A card links to the feature in GitLab. A label source tells no state: all its features have a card.
- **parked**: optional tanks beside a line (`parked: [{ name, label }, …]`) for its open work items set aside, kept open to be handled later: the line holds them (its category, its `only`) and they carry the label of a tank, which wins over a step or storage label and loses to an exit label; an item carrying the labels of two tanks is in the first of the list. They are neither on the belts nor strays, a feature counts them as not started, and the panel of the tank lists them the longest untouched first. The label without the line's category is spilled, as any label of the line. Belts of one process may share a parked label like any other. A tank is drawn only when it holds something: on a row under the storage, side by side; on a column beside it, one above the other (without a storage: above, or left of, the first belt). The colour of its bands tells the tanks of one line apart.
- **open**, **parked**, **off_floor**: the count of every open work item, of those parked, and of the strays (spilled and ore together); shown beside the legend ("561 open: 217 on the lines, 115 parked, 229 on none", a count of zero left out).
- **check**: a requirement on work items (e.g. a task identifier pattern).
- **sync**: pulling from GitLab into Postgres, on a button click or at start-up.
- **work_item**, **label_change**, **merge_request**: the synced GitLab data.

## Architecture rules (hard)

- The file tree alone must say what each part does: find a thing and its purpose from names and layout, without searching.
- One concept per file, named after it. The same word for the same concept everywhere.
- No catch-all names: no `utils`, `helpers`, `common`, `misc`, `shared`, no `types.rs` dumping ground, no `mod.rs`-only logic.
- Every crate's `lib.rs` and every front end folder's entry file starts with one or two sentences saying what it is for and what it must not contain.
- No speculative placeholder files for later phases; planned parts are listed below, not created.
- Crate dependency directions are fixed and enforced by each crate's `Cargo.toml`: `flow`, `gitlab`, `store`, `config`, `sample` depend on `domain` only; `sync` on `domain`, `gitlab`, `store`; `simulator` on `domain` and `config` only (its tests also use `gitlab` as a dev-dependency); `api` on everything (not `simulator`).

## Tree (phases 1 to 6 exist now)

```
issue-factory/
├─ CLAUDE.md             this file
├─ factory.yaml          example configuration: gitlab scope (groups, projects), lines, steps, exits, checks, feature source
├─ docker-compose.yml    database (postgres:17), backend, frontend; `docker compose up` starts all
├─ start.ps1             starts all on this PC without building images: database in Docker, back end and front end directly
├─ .env.example          environment variables (copy to .env)
├─ mockup/project/       sources of the design mock-ups published as the "Issue flow board" artifact
│                        (Factory.dc.html = the first sketch of the floor; the app has since gone beyond it); not part of the app
├─ backend/              Cargo workspace (`cargo build|test|clippy` run here), Dockerfile
│  ├─ .cargo/config.toml sets TS_RS_EXPORT_DIR for the type export
│  └─ crates/
│     ├─ domain/         [phase 1] vocabulary as types only, no I/O: work_item, iteration, line, step, feature,
│     │                  feature_membership, label_change, merge_request, check, storage, gitlab_scope, client, sync_run, sync_status (latest and last succeeded run), synced_work_item (one work item with everything the sync read about it), factory (the whole validated configuration)
│     ├─ config/         [phase 1] reads factory.yaml, validates it into domain types (one validate_*.rs per concern, including validate_gitlab_scope, validate_storage, validate_categories, validate_clients)
│     ├─ flow/           [phase 2] pure calculations, one rule per file, assembled by floor_snapshot.rs (input, output types, `floor_snapshot()`):
│     │                  working_days, step_at, next_step, item_position (step, exit, storage or off the floor), time_in_step, station_load,
│     │                  station_state (incl. idle and the storage/feeds rule), item_age, item_priority, storage_floor (a line's storage and its ordered items),
│     │                  compiled_checks, item_warnings, item_schedule, exit_count, released (total and per ending line), silo (the rockets of a line: one per iteration), client_of (the client of a work item), spilled (which line a stray fell off), stray_item, ore_patches, feature_progress (open, not_started, stuck);
│     │                  test_fixtures.rs (unit-test builders), tests/mockup_floor.rs (the mock-up's data, its states asserted)
│     ├─ gitlab/         [phase 3] GitLab REST v4 client (reqwest + native-tls), one file per thing asked: changed_issues, label_events, open_epics,
│     │                  related_merge_requests; plus send_request (429/Retry-After, 401/403/404 messages), fetch_pages, feature_of_issue;
│     │                  tests/client_against_mock_gitlab.rs (local axum mock) with tests/fixtures/*.json
│     ├─ store/          [phase 3] Postgres pool, migrations (crates/store/migrations/*.sql), one query file per table (work_item, label_change,
│     │                  merge_request, feature, feature_membership, sync_run incl. last succeeded) + synced_work_item (save one unit) + floor_data (load everything for the floor)
│     ├─ sample/         [phase 3] made-up work items placed on the configured steps and 40 in the development storage, for running without GitLab (domain only, no real names)
│     ├─ sync/           [phase 3] one run: IssueSource and SyncStore traits (GitLab / Postgres implementations, fakes in tests), run_sync.rs
│     ├─ api/            axum server and binary entry; one file per route in src/route/: health, factory, floor (GET /api/floor),
│     │                  start_sync (POST /api/sync), sync_status (GET /api/sync: latest and last succeeded run); seed_sample_data, sync_in_background;
│     │                  tests/postgres_integration.rs (needs TEST_DATABASE_URL)
│     └─ simulator/      [phase 6] a stand-in for GitLab (binary `factory-simulator`, package `factory-simulator`): a world of issues, label changes, merge requests and features
│                        built from factory.yaml, advanced by pure rules, served on the GitLab REST v4 paths the `gitlab` crate reads.
│                        world/ (state: simulated_issue, simulated_label_change, simulated_merge_request, simulated_feature, world_state, simulated_setup,
│                        issue_changes, issue_features, issue_schedule, issue_position, issue_title, task_identifier_shape, random, simulated_users),
│                        rules/ (starting_world with seed_* files, backdated_journey; advance with finish_last_steps, move_items_forward, move_to_step,
│                        pull_from_storage, leave_by_exit, new_requirements_arrive, spawn_fed_items, place_new_item, open_merge_request,
│                        merge_open_merge_requests, move_chance, storage_priority; summarize_world), http_api/ (one file per endpoint: group_issues,
│                        project_issues, label_events_of_issue, related_merge_requests_of_issue, advance_now, simulator_summary; page_of_list, issue_json,
│                        simulator_router), simulator_settings.rs (flags and environment), main.rs; tests/gitlab_client_against_simulator.rs (the real gitlab client against the simulator)
└─ frontend/             Vue 3 + TS + Vite, Dockerfile
   ├─ screenshots/       take_screenshots.mjs (headless Chrome via playwright-core: stills, close-up, simplified level, motion and travel
   │                     sequences, 300-item stress measurement); out/ is git-ignored
   └─ src/
      ├─ api/            [phase 1] one file per back end route (health.ts, factory.ts, floor.ts, sync.ts), all calling askBackEnd.ts; generated/ = types from Rust
      ├─ app/            main.ts, App.vue (the page: wires state to components), App.test.ts (the page rendered to HTML, compared with the recorded __snapshots__/), theme.css
      ├─ errorMessage.ts the text of a caught error, for the user
      ├─ client/         ClientFilter.vue, selectedClient.ts, clientOption.ts (the client choice as the value of the select, and back)
      ├─ floor/          [phase 4, 5] FactoryFloor.vue (mounts the scene, passes layout, travel plan, selection of a station or storage, and dimming), FloorLegend.vue, openSummary.ts (the sentence counting the open work items),
      │  │               configuredLine.ts and lineFloorOf.ts (a line by its key, in the configuration and in the snapshot), openWorkItems.ts (every open work item of the floor),
      │  │               loadedFloor.ts (factory + snapshot from the back end), dimming.ts (which items match the filters), filteredCounts.ts (under a filter, the count of matching items a station, storage, parked tank, spill, ore patch or rocket shows in place of its total, written "3 of 86", and the counts and name of the sentence beside the legend)
      │  ├─ layout/      pure TS, no Pixi/Vue: floorLayout.ts (configuration + snapshot -> positions in tiles: measures the factories, places them, joins all they hold),
      │  │               factoryLayout (the main factory with its lines and ore, the two column factories with their groups), trackLayout (tracks, train stops, platforms in the yards, rails under the column platforms),
      │  │               feederLayout (the lines feeding a line stacked on its left, and the merger, corners, side inlets and collecting belts joining them), oreLayout (the ore patches on their strip),
      │  │               line/ = one line laid along its flow, east, south or north: lineLayout (name, storage, parked tanks, spilled items, belts, stations, work items, exit chests, silo or platform),
      │  │               lineFlow (distances along and across the flow -> places on the floor), beltPile (waiting items on a belt), stationPlaces (a machine's width and its places),
      │  │               lineWithFloor (each configured line joined with its floor, an error naming the line when a part is missing), lineTree (which lines feed which), geometry, floorMeasures (every size, in tiles),
      │  │               hitTest (item, storage, spilled items, parked tank, ore patch, silo, station, belt), detailLevel (zoom -> detailed/simplified blend), initialFrame (what the view opens on; phone: floor height around the most troubled station);
      │  │               recordedLayouts.test.ts compares layouts with fixtures/recordedLayouts/*.json (RECORD_LAYOUT=1 records them again after a wanted change);
      │  │               fixtures/ = a recorded /api/factory and /api/floor of the sample data, stressSnapshot.ts (300 items), everyPartFloor.ts (a made-up floor with the parts the sample lacks)
      │  ├─ travel/      pure TS: snapshotDiff (which items moved, were taken out of a storage, entered, left and to which chest), travelPath (the way along the
      │  │               belts through corners and mergers), pathPoint (point along a path), travelPlan (first-load slide, reload trips)
      │  └─ scene/       Pixi v8 only, one file per thing drawn or animated: FloorScene (assembles them, one ticker, reuses objects
      │                  across reloads via reuseByKey), FloorTiles, Belt, BeltCorner, BeltTee, Merger, Chest (an exit chest), RocketSilo (a line's silo, large or small: the rocket being loaded, its count, the last launch), Spill (the items spilled beside a line), ParkedTank (the tank of the items set aside, its count and its pipe), OrePatch, StorageTank (sight-glass gauge, count, outlet, overflowing look), Machine (a station:
      │                  MachineBody silhouettes, StatusLight, MachineRotor, Beacon, OutputGate), Arm, Item, ItemTravel, ItemTooltip,
      │                  StationBlock and LineName (the simplified level), DetailLevel, Camera (pan, zoom, pinch, fit, taps, hover),
      │                  floorText, floorPalette
      ├─ feature/        FeatureCards.vue, selectedFeature.ts, featureCounts.ts (the count lines of the cards), featureStateWords.ts (stuck, no work item, not started or moving), featureLink.ts
      ├─ station/        StationPanel.vue, selectedStation.ts, stationExplanation.ts (the state sentence), warningWords.ts (also used by storage/)
      ├─ storage/        StoragePanel.vue (a storage's items in priority order), selectedStorage.ts
      ├─ silo/           SiloPanel.vue (the rocket being loaded with its items, the earlier launches), selectedSilo.ts, rocketWords.ts (rocket name, headline, launch lines)
      ├─ stray/          StrayPanel.vue (the items spilled beside a line, those in its parked tank, or an ore patch), selectedStray.ts, strayWords.ts (titles, sentences, last touched)
      ├─ team/           TeamFilter.vue, selectedTeamMember.ts, teamMembers.ts
      └─ sync/           SyncControl.vue, syncRun.ts (latest and last succeeded run, polling, message)
```

Flow conventions: time is never read from a clock (`now` is a parameter); durations are working days (Mon-Fri, UTC); a work item is open unless its state is `closed`; merge requests in state `closed` are ignored.

Phases: 1 skeleton, 2 flow calculations (`flow`, done), 3 GitLab sync (`gitlab`, `sync`, store queries, routes; done), 4 the factory floor, first version (done), 5 the factory floor, full version (belts, machines, arms, travelling items, simplified zoomed-out level; done), 6 a GitLab simulator (`simulator`, done): a stand-in server so the sync and the travelling items can be tried without a GitLab.
Storage (a tank before the first step of a line for items not started, the idle station state, the storage panel; done). Rocket silo (the rockets of every line, the silo panel; done). Line category and its warning, spilled items, ore patches (done).

## Commands

- Back end: `cd backend && cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.
- Regenerate the TypeScript types after changing a type served by the API: `cd backend && cargo test export_bindings`. Files are written to `frontend/src/api/generated/` (path set in `backend/.cargo/config.toml`) and are committed; never edit them by hand. A type is served to the front end when it has `#[derive(TS)]` and `#[ts(export)]` (in `domain`, or the snapshot types in `flow`). Give `i64` fields `#[ts(type = "number")]` (ts-rs would say `bigint`, but JSON carries a number).
- Front end: `cd frontend && npm install && npm run build` (type checks with vue-tsc), `npm test` (Vitest), `npm run dev` for the dev server on 5174 (proxies `/api` to `BACKEND_URL`, default `http://localhost:8700`).
- Screenshots: with the back end running on sample data (`FACTORY_SAMPLE_DATA=1`) and `npm run dev` up, `npm run screenshots` writes desktop and phone PNGs to `frontend/screenshots/out/` and prints the 300-item stress frame times; it fails on a console error or failed request (Chrome path: `CHROME_PATH`, default the Windows install). With `FACTORY_DB_CONTAINER=<postgres container name>` it also moves two work items in the database (and back) to capture the travel sequence.
- GitLab simulator: `cd backend && cargo run -p factory-simulator` serves the GitLab REST v4 paths the `gitlab` crate reads on 127.0.0.1:8710 (any `PRIVATE-TOKEN` accepted), built from `factory.yaml`: about 20 open items on each feeding line, 300 in a storage, history backdated up to 60 days, features, merge requests. It advances every 30 s and on `POST /simulator/advance`; `GET /simulator` summarises it. Flags, each with an environment variable: `--port` (`SIMULATOR_PORT`, 8710), `--seed` (`SIMULATOR_SEED`, 1; same seed = same start), `--advance-every-seconds` (`SIMULATOR_ADVANCE_EVERY_SECONDS`, 30, 0 = off), `--config` (`FACTORY_CONFIG`), `--open-items-per-feeding-line`, `--stored-items`, `--closed-items-per-line`, `--features`, `--history-days`. `powershell -File start.ps1 -Simulated` starts it with the back end (`GITLAB_URL=http://127.0.0.1:8710`, `GITLAB_TOKEN=simulator`, no sample data, own database `factory_simulated` in the same Postgres container, .env GitLab values ignored) and the front end. It is not part of docker-compose.
- Everything: `docker compose up` (database on host port 5433, back end on 8700, front end on 5174). On this PC use `./start.ps1` instead: the antivirus re-signs HTTPS, so image builds cannot download packages. It reads `.env`, and without one starts on sample data. Call the back end as `127.0.0.1`, not `localhost`, from PowerShell (it listens on IPv4 only and the IPv6 attempt times out).
- Back end environment: `DATABASE_URL`, `FACTORY_CONFIG` (path to factory.yaml), `GITLAB_URL`, `GITLAB_TOKEN` (both empty = sync off, POST /api/sync answers "GitLab is not configured"; the token needs the `read_api` scope), `FACTORY_SAMPLE_DATA=1` (fills an empty database with made-up work items at start-up). Which groups/projects are read is the `gitlab:` section of factory.yaml. With GitLab configured the back end starts one sync in the background at start-up. The back end fails at start-up with a clear message if the database is unreachable. Never invent or commit a token.

- Database tests: `docker run -d --rm --name factory-test-db -e POSTGRES_PASSWORD=test -p 5544:5432 postgres:17`, then `cd backend && TEST_DATABASE_URL=postgres://postgres:test@localhost:5544/postgres cargo test -p factory-api --test postgres_integration` (each test uses its own schema). Without `TEST_DATABASE_URL` these tests are skipped.

## Windows toolchain note

The local Rust toolchain is `stable-x86_64-pc-windows-gnu` without a complete MinGW (no `as.exe`), so crates that link Windows APIs through `raw-dylib` (windows-sys 0.60+, windows-link) fail with `dlltool ... CreateProcess`. `backend/Cargo.lock` therefore pins older releases of `tokio`, `mio`, `socket2`, `hyper-util`, `chrono`, `parking_lot(_core)`, `home` and `winapi-util`, `native-tls` (0.2.14) and `schannel` (0.1.23), and uses sqlx 0.8 and reqwest with `native-tls` (rustls needs a C compiler through `ring`). The Docker image therefore installs `libssl-dev` (build) and `libssl3`, `ca-certificates` (run). Do not run a blanket `cargo update`; with a real MinGW or the MSVC toolchain installed the pins can be lifted. The Docker build is unaffected. Also put the `self-contained` MinGW folder of the toolchain on PATH for local builds (`.../toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained`).
