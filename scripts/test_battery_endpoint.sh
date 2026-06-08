#!/bin/bash

# Test the CDA battery_data endpoint against the running BMS453 simulator.
#
# What this does:
#   1. Optionally pushes parameter overrides into the simulator (PUT
#      /services/Battery_data_Read/parameters/<name>) so the next read returns
#      non-zero physical values.
#   2. Calls the CDA battery_data endpoint over HTTP and prints the response.
#
# Usage:
#   ./scripts/test_battery_endpoint.sh                            # read only
#   ./scripts/test_battery_endpoint.sh --set                      # push defaults, then read
#   ./scripts/test_battery_endpoint.sh --set 2000 95 75000 99999  # custom values
#   ./scripts/test_battery_endpoint.sh --clear                    # remove all overrides
#
# Env overrides:
#   CDA_HOST        (default localhost)
#   CDA_PORT        (default 20002)
#   SIM_HOST        (default localhost)
#   SIM_PORT        (default 8080)
#
# The simulator stores overrides as physical (post-conversion) values, e.g.
#   multiplier 0.5  ->  raw = physical * 2
#   multiplier 10.0 ->  raw = physical / 10
# We always send physical values, never raw bytes.

set -e

CDA_HOST="${CDA_HOST:-localhost}"
CDA_PORT="${CDA_PORT:-20002}"
SIM_HOST="${SIM_HOST:-localhost}"
SIM_PORT="${SIM_PORT:-8080}"
CDA_URL="http://${CDA_HOST}:${CDA_PORT}/vehicle/v15"
SIM_URL="http://${SIM_HOST}:${SIM_PORT}"

# Battery_data_Read parameters (physical units)
PARAM_CAP="Present_Full_Capacity"                              # [Ah], multiplier 10
PARAM_SOH="Battery_State_of_Health"                             # [%],  multiplier 0.5
PARAM_MILEAGE="Battery_Milage"                                 # [km], multiplier 1
PARAM_ENERGY="Sum_of_Energy_from_the_beginning_of_battery_life" # [kWh], multiplier 1

mode="read"
if [ "${1:-}" = "--set" ]; then
    mode="set"
    shift
elif [ "${1:-}" = "--clear" ]; then
    mode="clear"
    shift
fi

# Default physical values used when --set is passed with no numbers
CAP="${1:-1500}"   # 1500 Ah
SOH="${2:-95.0}"   # 95 %
MILEAGE="${3:-50000}"  # 50000 km
ENERGY="${4:-1234567}" # 1234567 kWh

echo "Testing battery_data endpoint at: ${CDA_URL}"
echo "Simulator mutation API: ${SIM_URL}"
echo ""

put_override() {
    local param="$1"
    local value="$2"
    local resp
    resp=$(curl -s -w "\nHTTP_STATUS:%{http_code}" -X PUT \
        "${SIM_URL}/services/Battery_data_Read/parameters/${param}" \
        -H "Content-Type: application/json" \
        -d "{\"value\": ${value}}")
    local code body
    code=$(echo "$resp" | grep HTTP_STATUS | cut -d: -f2)
    body=$(echo "$resp" | sed '/HTTP_STATUS/d')
    if [ "$code" != "200" ]; then
        echo "  ✗ set ${param} = ${value}  -> HTTP ${code}: ${body}"
        return 1
    fi
    local raw current
    raw=$(echo "$body" | jq -r '.raw_value')
    current=$(echo "$body" | jq -r '.current_value')
    echo "  ✓ ${param}: physical=${current}  raw=${raw}"
}

clear_overrides() {
    curl -s -X DELETE "${SIM_URL}/overrides" >/dev/null
    echo "Cleared all simulator overrides."
}

case "$mode" in
    set)
        echo "1. Pushing overrides into the simulator..."
        echo "   (physical units, conversion factors are applied by the sim)"
        put_override "$PARAM_CAP"    "$CAP"
        put_override "$PARAM_SOH"    "$SOH"
        put_override "$PARAM_MILEAGE" "$MILEAGE"
        put_override "$PARAM_ENERGY"  "$ENERGY"
        echo ""
        ;;
    clear)
        echo "1. Clearing all simulator overrides..."
        clear_overrides
        echo ""
        echo "(done — nothing more to test)"
        exit 0
        ;;
    read)
        echo "1. Skipping override step (use --set to push values first)."
        echo ""
        ;;
esac

echo "2. Getting authentication token from CDA..."
AUTH_RESPONSE=$(curl -s -w "\nHTTP_STATUS:%{http_code}" -X POST "${CDA_URL}/authorize" \
  -H "Content-Type: application/json" \
  -d '{"client_id":"bms_reader","client_secret":"test"}')

HTTP_STATUS=$(echo "$AUTH_RESPONSE" | grep HTTP_STATUS | cut -d: -f2)
AUTH_BODY=$(echo "$AUTH_RESPONSE" | sed '/HTTP_STATUS/d')

if [ "$HTTP_STATUS" != "200" ]; then
    echo "ERROR: Auth failed with status $HTTP_STATUS"
    echo "Response: $AUTH_BODY"
    exit 1
fi

TOKEN=$(echo "$AUTH_BODY" | jq -r '.access_token')
echo "✓ Got token: ${TOKEN:0:30}..."
echo ""

echo "3. Calling battery_data endpoint..."
RESPONSE=$(curl -s -w "\nHTTP_STATUS:%{http_code}" -X GET \
  "${CDA_URL}/components/BMS453/data/battery_data" \
  -H "Authorization: Bearer $TOKEN")

HTTP_STATUS=$(echo "$RESPONSE" | grep HTTP_STATUS | cut -d: -f2)
BODY=$(echo "$RESPONSE" | sed '/HTTP_STATUS/d')

echo "HTTP Status: $HTTP_STATUS"
echo ""
echo "Response Body:"
echo "$BODY" | jq '.' 2>/dev/null || echo "$BODY"
echo ""

if [ "$HTTP_STATUS" = "200" ]; then
    echo "✓ Request succeeded (HTTP 200)"

    ERROR=$(echo "$BODY" | jq -r '.error_code // empty' 2>/dev/null)
    if [ -n "$ERROR" ]; then
        echo "⚠ But response contains an error!"
        echo "Error Code: $ERROR"
        echo "Message: $(echo "$BODY" | jq -r '.message // empty' 2>/dev/null)"
    fi

    if [ "$mode" = "set" ]; then
        echo ""
        echo "Verifying CDA returned the pushed values..."
        # CDA sometimes returns ints (e.g. 87) for floats we sent (e.g. 87.5),
        # so compare as floats to avoid false negatives.
        ok=1
        for pair in "${PARAM_CAP}:${CAP}" "${PARAM_SOH}:${SOH}" "${PARAM_MILEAGE}:${MILEAGE}" "${PARAM_ENERGY}:${ENERGY}"; do
            name="${pair%%:*}"
            expected="${pair##*:}"
            got=$(echo "$BODY" | jq -r ".data.${name} // empty")
            if [ -z "$got" ]; then
                echo "  ✗ ${name}: missing from response"
                ok=0
                continue
            fi
            if awk -v a="$got" -v b="$expected" 'BEGIN{d=a-b; if (d<0) d=-d; exit !(d < 0.001)}'; then
                echo "  ✓ ${name} = ${got}  (matches pushed value ${expected})"
            else
                echo "  ✗ ${name}: expected ${expected}, got ${got}"
                ok=0
            fi
        done
        [ "$ok" = "1" ] || exit 1
    fi
else
    echo "✗ Request failed with HTTP $HTTP_STATUS"
    exit 1
fi
