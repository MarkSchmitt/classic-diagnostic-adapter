---
description: Investigate a CDA data service that is failing or returning unexpected results. Traces the failure through simulator definition, CDA parsing, and MDD structure. Usage — /parse-failure <service_name>
---

The user wants to investigate a failing or misbehaving CDA data service.
The service name is the argument they passed (e.g., `soc_percent`, `battery_voltage`).

Work through the following steps in order. Stop and report as soon as you find the root cause.

---

## Step 1: Known limitations check (do this first, before any network calls)

If the service name is any of these, stop immediately and explain the limitation:
- `battery_production_data_d_hexdump`
- `battery_production_data_hexdump`
- `measured_battery_capacity_hexdump`

For these services, say:
> **Known limitation:** This service uses a "semantic alias" — it is an alternate name
> that maps to the same underlying MDD data as another service. The simulator does not
> implement semantic alias resolution. This is a known, intentional skip in
> `scripts/test_all_data_services.py`. Fixing it requires significant simulator work.
> Use `--skip-known` when running `test_all_data_services.py` to suppress this.

---

## Step 2: Check simulator service definition

Run: `curl -s http://localhost:8080/services/<service_name> | jq .`

If the service is not found (404 or error), report:
> The simulator has no service named `<service_name>`. Possible causes:
> - Service name uses a different casing or separator (try `curl http://localhost:8080/services | jq '.[].name'`)
> - The service exists in the MDD but wasn't parsed correctly for this variant
> - The wrong variant is selected (use `/variant-debug` to check)

If found, note these values from the response:
- `sid` (hex) — the UDS service ID
- `sub_function` and `sub_function_len`
- `response_length` — if 0, the service is likely multiframe but `is_multiframe` wasn't set
- All `response_params`: their `byte_position`, `bit_position`, `bit_length`, `conversion.category`

---

## Step 3: Call the service through CDA

```bash
TOKEN=$(curl -s -X POST http://localhost:20002/vehicle/v15/authorize \
  -H 'Content-Type: application/json' \
  -d '{"client_id":"bms_reader","client_secret":"test"}' | jq -r '.access_token')

curl -sv -H "Authorization: Bearer $TOKEN" \
  http://localhost:20002/vehicle/v15/components/bms453/data/<service_name> 2>&1 | tail -40
```

Capture the full response body and HTTP status code.

---

## Step 4: Cross-reference and diagnose

Compare the simulator definition (Step 2) with the CDA response (Step 3) and check for
these specific failure patterns:

| Symptom | Likely cause |
|---------|-------------|
| `response_length == 0` | `is_multiframe` flag not set in MDD parsing; response wasn't assembled |
| CDA returns 500 with parse error | Frame length mismatch — check `response_length` vs actual bytes |
| A data param has `byte_position 0` or `1` | Those are SID/DID echo bytes — the param is at the wrong offset |
| `conversion.category == "TextTable"` but CDA returns integer | TextTable maps raw int → string label; this may be expected |
| `sub_function_len == 1` but service SID is `0x22` | 2-byte DID (SID 0x22 = ReadDataByIdentifier) needs `sub_function_len == 2` |
| CDA returns 404 for the service | Component or service name wrong; check lowercase |

---

## Step 5: MDD deep-dive (if cause still unclear)

If the issue involves byte layout or a specific parameter, suggest:

```bash
# First find the DID (from the simulator's service definition — the sub_function field)
DID_HEX="0x25"  # replace with actual value

cargo run --example dump_service_params -- mdds/BMS453_00.04.02.mdd $DID_HEX
```

This shows the raw MDD parameter layout including `byte_position`, `bit_position`,
`bit_length`, and conversion details. Compare against what the simulator reported.

---

## Step 6: Report

End with a structured summary:
```
Service:        <name>
Status:         KNOWN_LIMITATION | SIMULATOR_MISSING | CDA_PARSE_ERROR | WRONG_VALUE | OK
Root cause:     <one sentence>
Evidence:       <the key data point that led to this conclusion>
Next step:      <specific action — add to KNOWN_FAILURES, fix byte_position, etc.>
```
