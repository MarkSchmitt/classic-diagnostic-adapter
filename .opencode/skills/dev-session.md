---
description: Orchestrate a full CDA development session — check vxcan interfaces, ports, binary, and print ready-to-run terminal commands in the correct startup order.
---

The user wants to start a CDA development session. Do the following steps in order:

## Step 1: Check vxcan interfaces

Run: `ip link show vxcan0 2>/dev/null && ip link show vxcan1 2>/dev/null`

If either interface is missing or DOWN, tell the user:
> The vxcan interfaces are not set up. Run this first (requires sudo):
> ```
> sudo ./scripts/setup_vxcan.sh
> ```
> Then invoke `/dev-session` again.

Stop here if interfaces are missing.

## Step 2: Check running services

Run: `ss -tlnp | grep -E '20002|8080'`

Report which of CDA (20002) and simulator (8080) are already running, if any.

## Step 3: Check release binary

Run: `ls -la ./target/release/opensovd-cda 2>/dev/null`

Note if it exists. If not, Terminal 2 command should use `cargo run --release` rather than the binary directly.

## Step 4: Print session startup instructions

Print the following three terminal blocks — clearly numbered, with copy-pasteable commands:

---

**Terminal 1 — Simulator** (start this first):
```bash
./start_bms453_simulator.sh vxcan1
# Or with a specific variant:
./start_bms453_simulator.sh vxcan1 -v BMS453_Variant_005000
```
Swagger UI will be available at: http://localhost:8080/swagger-ui
Wait until you see "Listening on..." before starting CDA.

**Available variants:**
- `BMS453` (base — default)
- `BMS453_Boot_Variant_001200`
- `BMS453_Variant_001500` / `_002000` / `_003000` / `_004000`
- `BMS453_Variant_004600` / `_004700` / `_004800` / `_004900` / `_005000`

---

**Terminal 2 — CDA server** (start after simulator is ready):
```bash
CDA_CONFIG_FILE=opensovd-cda-can.toml cargo run --release
```
CDA REST API will be at: http://localhost:20002/vehicle/v15/

> **Important:** CDA probes for ECUs at startup. If the simulator wasn't running when
> CDA started, no ECUs will be discovered — you must restart CDA (not just the simulator).

---

**Terminal 3 — Verify** (after both are running):
```bash
TOKEN=$(curl -s -X POST http://localhost:20002/vehicle/v15/authorize \
  -H 'Content-Type: application/json' \
  -d '{"client_id":"bms_reader","client_secret":"test"}' | jq -r '.access_token')
echo "Token: ${TOKEN:0:40}..."
curl -s -H "Authorization: Bearer $TOKEN" \
  http://localhost:20002/vehicle/v15/components/bms453/data/soc_percent | jq .
```

---

Also mention that `candump vxcan0` in a fourth terminal is useful for watching CAN traffic.
