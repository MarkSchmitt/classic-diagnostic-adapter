---
description: Query a CDA data service with authentication. Usage — /query [service] or /query [component] [service]. Handles JWT token acquisition automatically.
---

The user wants to query a CDA data service. Parse their arguments:
- If one argument: treat as `<service>`, use default component `bms453`
- If two arguments: treat as `<component> <service>`
- If no arguments: list all available services

The CDA base URL is `http://localhost:20002/vehicle/v15`.
Authentication uses `client_id: "bms_reader"` and `client_secret: "test"` (from `scripts/get_data.sh`).
Component names in the API are **lowercase** (e.g., `bms453` not `BMS453`).

---

## If a service name was given

Output this self-contained bash snippet (substitute actual values for `<COMPONENT>` and `<SERVICE>`):

```bash
TOKEN=$(curl -s -X POST http://localhost:20002/vehicle/v15/authorize \
  -H 'Content-Type: application/json' \
  -d '{"client_id":"bms_reader","client_secret":"test"}' | jq -r '.access_token')

echo "Token acquired."

curl -s \
  -H "Authorization: Bearer $TOKEN" \
  http://localhost:20002/vehicle/v15/components/<COMPONENT>/data/<SERVICE> \
  | jq .
```

## If no service name was given

Output this snippet to list all available services:

```bash
TOKEN=$(curl -s -X POST http://localhost:20002/vehicle/v15/authorize \
  -H 'Content-Type: application/json' \
  -d '{"client_id":"bms_reader","client_secret":"test"}' | jq -r '.access_token')

echo "Available services for <COMPONENT>:"

curl -s \
  -H "Authorization: Bearer $TOKEN" \
  http://localhost:20002/vehicle/v15/components/<COMPONENT>/data/ \
  | jq -r '.items[].id'
```

---

After showing the snippet, offer these common services as quick examples:
- `soc_percent` — State of Charge
- `soh_percent` — State of Health
- `identification_renaultr2` — Variant identification
- Use `/query` with no args to list all available ones

If the user gets a 401 error, the auth feature may be disabled — the token is still required
but any credentials work (this is the default CDA configuration).

If the user gets a 404 on the component, remind them component names are lowercase (`bms453`).
