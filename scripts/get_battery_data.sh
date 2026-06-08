#!/bin/bash

# BMS453 Battery Data Retrieval Script
# This script authenticates with CDA and retrieves SOC and SOH data

set -e

# Configuration
CDA_HOST="${CDA_HOST:-localhost}"
CDA_PORT="${CDA_PORT:-20002}"
BASE_URL="http://${CDA_HOST}:${CDA_PORT}/vehicle/v15"
CLIENT_ID="${CLIENT_ID:-bms_reader}"
CLIENT_SECRET="${CLIENT_SECRET:-test}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check for jq
if ! command -v jq &> /dev/null; then
    echo -e "${YELLOW}Warning: jq is not installed. Output will not be formatted.${NC}"
    echo "Install with: sudo apt-get install jq"
    USE_JQ=false
else
    USE_JQ=true
fi

echo "========================================="
echo "BMS453 Battery Data Retrieval"
echo "========================================="
echo "Server: ${BASE_URL}"
echo "Client ID: ${CLIENT_ID}"
echo ""

# Step 1: Get JWT token
echo -e "${YELLOW}[1/4] Authenticating...${NC}"
AUTH_RESPONSE=$(curl -s -X POST "${BASE_URL}/authorize" \
  -H "Content-Type: application/json" \
  -d "{
    \"client_id\": \"${CLIENT_ID}\",
    \"client_secret\": \"${CLIENT_SECRET}\"
  }")

if [ "$USE_JQ" = true ]; then
    TOKEN=$(echo "$AUTH_RESPONSE" | jq -r '.access_token')
else
    TOKEN=$(echo "$AUTH_RESPONSE" | grep -o '"access_token":"[^"]*"' | cut -d'"' -f4)
fi

if [ -z "$TOKEN" ] || [ "$TOKEN" = "null" ]; then
    echo -e "${RED}Failed to get authentication token!${NC}"
    echo "Response: $AUTH_RESPONSE"
    exit 1
fi

echo -e "${GREEN}✓ Authentication successful${NC}"
echo "Token: ${TOKEN:0:30}..."
echo ""

# Step 2: Get State of Charge (SOC)
echo -e "${YELLOW}[2/4] Retrieving State of Charge (SOC)...${NC}"
SOC_RESPONSE=$(curl -s -X GET "${BASE_URL}/components/BMS453/data/routine_state_soc_recalibration" \
  -H "Authorization: Bearer $TOKEN")

echo "Response from routine_state_soc_recalibration:"
if [ "$USE_JQ" = true ]; then
    echo "$SOC_RESPONSE" | jq '.'
else
    echo "$SOC_RESPONSE"
fi
echo ""

# Step 3: Get State of Health (SOH)
echo -e "${YELLOW}[3/4] Retrieving State of Health (SOH)...${NC}"
SOH_RESPONSE=$(curl -s -X GET "${BASE_URL}/components/BMS453/data/battery_data" \
  -H "Authorization: Bearer $TOKEN")

echo "Response from battery_data:"
if [ "$USE_JQ" = true ]; then
    echo "$SOH_RESPONSE" | jq '.'
else
    echo "$SOH_RESPONSE"
fi
echo ""

# Step 4: Get extended battery data
echo -e "${YELLOW}[4/4] Retrieving Extended Battery Data...${NC}"
EXTENDED_RESPONSE=$(curl -s -X GET "${BASE_URL}/components/BMS453/data/actual_kernel_data" \
  -H "Authorization: Bearer $TOKEN")

echo "Response from actual_kernel_data:"
if [ "$USE_JQ" = true ]; then
    echo "$EXTENDED_RESPONSE" | jq '.'
else
    echo "$EXTENDED_RESPONSE"
fi
echo ""

echo -e "${GREEN}=========================================${NC}"
echo -e "${GREEN}Data retrieval complete!${NC}"
echo -e "${GREEN}=========================================${NC}"

# Optional: Parse and display key values
if [ "$USE_JQ" = true ]; then
    echo ""
    echo "Summary:"
    echo "--------"

    # Try to extract SOC value if present
    SOC_VALUE=$(echo "$SOC_RESPONSE" | jq -r '.data.SOC_Value // empty' 2>/dev/null || echo "")
    if [ -n "$SOC_VALUE" ]; then
        echo "State of Charge (SOC): $SOC_VALUE"
    fi

    # Try to extract SOH value if present
    SOH_VALUE=$(echo "$SOH_RESPONSE" | jq -r '.data.Battery_State_of_Health // empty' 2>/dev/null || echo "")
    if [ -n "$SOH_VALUE" ]; then
        echo "State of Health (SOH): $SOH_VALUE"
    fi
fi
