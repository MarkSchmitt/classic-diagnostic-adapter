<!--
SPDX-FileCopyrightText: 2025 The Eclipse OpenSOVD contributors

SPDX-License-Identifier: Apache-2.0
-->

# AGENTS.md — Working with CDA in this Repository

This file is for AI coding agents (and humans) operating inside the
`classic-diagnostic-adapter` repo. It captures the local conventions,
the dev environment, and the things that are easy to get wrong.

## TL;DR

- **Two processes** you usually have running locally:
  1. **Simulator** on `http://localhost:8080` (reads MDD, serves CAN frames on `vxcan1`).
  2. **CDA** on `http://localhost:20002/vehicle/v15` (talks to the sim over `vxcan0`).
- **Order matters**: start the simulator *first* and wait for "Listening on…",
  *then* start CDA. CDA probes ECUs at startup; if the sim isn't up, it sees
  nothing and you'll be debugging the wrong thing.
- **Component name in the API is `BMS453` (uppercase)** — not `bms453`. (Yes, the
  in-repo skills say lowercase; that comment is stale. Uppercase works, lowercase
  returns 400 in this build.)
- The simulator stores values as **physical units** and applies conversions
  itself. Don't pre-divide by multipliers.

## Layout

```
cda-core/          — business logic, no I/O
cda-comm-can/      — CAN transport
cda-comm-doip/     — DoIP transport
cda-comm-uds/      — UDS protocol layer
cda-database/      — MDD parser + example binaries (see below)
cda-interfaces/    — trait definitions
cda-plugin-security/ — security access plugin
cda-main/          — binary entry point (`opensovd-cda`)
cda-simulator/     — the BMS453 simulator (separate binary, separate port)
mdds/              — the BMS453_00.04.02.mdd file lives here
scripts/           — shell helpers (test_battery_endpoint.sh, setup_vxcan.sh, …)
.opencode/         — agent + skill definitions for opencode
opensovd-cda-can.toml — CAN config used by ./start_with_can.sh
```

## Running the dev stack

```bash
# 0. one-off: create the vxcan pair (sudo, only needed once per boot)
sudo ./scripts/setup_vxcan.sh

# 1. simulator (terminal 1)
./start_bms453_simulator.sh vxcan1
#   Swagger UI: http://localhost:8080/swagger-ui
#   Add -v BMS453_Variant_005000 to run a non-base variant.

# 2. CDA (terminal 2)
./start_with_can.sh
#   API: http://localhost:20002/vehicle/v15/

# 3. verify (terminal 3)
./scripts/test_battery_endpoint.sh --set
```

The full "what to run where" workflow is codified in
`.opencode/skills/dev-session.md` and printed by the `/dev-session` skill.

## Starting and stopping the CDA (lifecycle)

Use `./start_with_can.sh` to manage the CDA process. It always sets
`RUST_LOG=debug` and `CDA_CONFIG_FILE=opensovd-cda-can.toml`, builds via
`cargo run -p opensovd-cda`, runs in the background, writes the PID to
`./cda.pid`, and redirects stdout+stderr to `./cda.log`.

```bash
./start_with_can.sh           # start in background (default: same as 'start')
./start_with_can.sh start     # explicit start
./start_with_can.sh stop      # stop a previously started instance
./start_with_can.sh restart   # stop then start
./start_with_can.sh status    # report whether CDA is running + log path
```

On start, the script prints the log file path so you can `tail -f cda.log`.
On stop, it sends SIGTERM (with a 10s grace period, then SIGKILL) and
removes the pid file. It refuses to start a second instance while one is
running.

**Log files:** `cda.log` and `cda.pid` live at the repo root. The log
grows fast — never read it whole. Use `tail` or `grep`:

```bash
tail -f cda.log                       # follow
grep -i error cda.log | tail -20      # recent errors
wc -l cda.log                         # line count
```

Both files are gitignored.

## Useful ports & endpoints

| Service | URL |
|---|---|
| CDA REST API | `http://localhost:20002/vehicle/v15` |
| CDA auth | `POST /authorize` with `{"client_id":"bms_reader","client_secret":"test"}` |
| CDA data | `GET /components/BMS453/data/<service_name>` |
| Simulator info | `http://localhost:8080/` |
| Simulator services list | `GET http://localhost:8080/services` |
| Simulator service detail | `GET http://localhost:8080/services/<name>` |
| Simulator stats | `GET / DELETE http://localhost:8080/stats` |
| Simulator variant | `GET http://localhost:8080/variant` |
| Simulator overrides | `GET / DELETE http://localhost:8080/overrides` |

**Auth note:** the auth feature is disabled by default. The token is still
required, but any `client_id`/`client_secret` is accepted.

## Mutating simulator state (the thing the `battery_data` defaults hide)

The simulator returns `0` for everything out of the box. To make the
`Battery_data_Read` service return non-zero values, push overrides into the
simulator's REST API:

```bash
# PUT /services/{name}/parameters/{param}   body: {"value": <physical>}
curl -X PUT http://localhost:8080/services/Battery_data_Read/parameters/Present_Full_Capacity \
     -H 'Content-Type: application/json' \
     -d '{"value": 1500}'
```

The `value` is the **physical** value (post-conversion). The simulator
applies the inverse conversion before encoding bytes on the wire. So
`"value": 1500` for `Present_Full_Capacity` (multiplier 10.0) becomes
`raw_value: 150`.

`scripts/test_battery_endpoint.sh --set [cap] [soh] [mileage] [energy]`
does this end-to-end and verifies the round trip through CDA.

### Battery_data_Read parameters

| Parameter | Unit | Multiplier |
|---|---|---|
| `Present_Full_Capacity` | Ah | 10.0 |
| `Battery_State_of_Health` | % | 0.5 |
| `Battery_Milage` | km | 1.0 |
| `Sum_of_Energy_from_the_beginning_of_battery_life` | kWh | 1.0 |

Use **integer-friendly** values unless you want to see CDA's int truncation:
`Battery_State_of_Health = 87.5` round-trips as `87`.

## Inspecting MDD contents

There are seven example binaries in `cda-database/examples/`. The most useful:

```bash
cargo run --example list_all_services        -- mdds/BMS453_00.04.02.mdd
cargo run --example dump_service_params     -- mdds/BMS453_00.04.02.mdd 0x25
cargo run --example compare_variant_services -- mdds/BMS453_00.04.02.mdd
cargo run --example find_services_by_did    -- mdds/BMS453_00.04.02.mdd 0x0304
```

The `.opencode/agents/mdd-analyst.md` agent picks the right tool
automatically and explains the byte layout. Useful when the simulator
returns a 404 ("no such service") or a parse error from CDA.

## Common failure modes (and the fast diagnosis)

| Symptom | Fast check | Likely cause |
|---|---|---|
| CDA returns 404 for a service | `curl /services/<name>` on the sim | Service not in current variant, or wrong name |
| CDA returns 400 for `components/bms453/…` | `curl -X GET .../components/BMS453/...` | Component name casing — use `BMS453` |
| All values are `0` | `curl /overrides` on the sim | No overrides set — use the `PUT` endpoint above |
| `battery_data` returns 500 | `curl /services/Battery_data_Read` on the sim | Check `is_multiframe` and `response_length` |
| Variant-specific service missing | `curl /variant` and `curl /overrides` | Restart sim → CDA in that order |
| CDA never sees any frames | `curl /stats` on the sim — request count is 0 | Routing issue, sim not on vxcan1 / CDA not on vxcan0 |

For a structured walkthrough of any failing service, the
`.opencode/skills/parse-failure.md` skill produces a fault report.

## Things the simulator does not do

- **Semantic aliases** — services like
  `battery_production_data_d_hexdump` map to the same MDD data as another
  service and aren't implemented. `scripts/test_all_data_services.py
  --skip-known` suppresses them.
- **Bit-positioned parameters** — `bit_position != 0` parameters are
  byte-aligned in the simulator's encoder (known TODO in
  `cda-simulator/src/mdd/response_gen.rs`).
- **Persistent state** — overrides are lost when the simulator restarts.

## Available opencode skills (`.opencode/skills/`)

- `dev-session.md` — print the three-terminal startup recipe.
- `query.md` — one-liner JWT + curl for a CDA data service.
- `parse-failure.md` — diagnose a broken data service.
- `variant-debug.md` — diagnose variant detection problems.
- `deploy-de4.md` — build for, and operate on, the de4 OBD stick.

## Available opencode agents (`.opencode/agents/`)

- `mdd-analyst` — expert on MDD byte layouts and service ↔ DID mapping.
- `diagnostic-investigator` — autonomous end-to-end root-cause analysis.
- `de4-remote` — runs commands on the de4 device over SSH (use for log tails,
  process checks, deploys — not for local dev).

## Conventions

- Rust 1.88+ required (see `README.md`).
- Code style: see `CODESTYLE.md`. `cargo clippy --all-targets --all-features
  -- -D warnings -W clippy::pedantic` and the nightly rustfmt command
  listed there are the gates.
- Tests: `cargo test --locked --lib` for unit tests, `cargo test --locked
  --features integration-tests` for the framework.
- **Do not commit secrets**. `cda.log` and `candump.log` grow fast and are
  log-volume — never read them whole; always `tail` or `grep`.
- **Do not add code comments** unless the user explicitly asks for them.
- **Do not commit** without an explicit request.
