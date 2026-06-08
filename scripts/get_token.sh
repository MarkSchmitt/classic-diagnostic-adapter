#!/bin/bash

# Simple script to get a JWT token from CDA
# Usage: ./get_token.sh [host] [port]

CDA_HOST="${1:-localhost}"
CDA_PORT="${2:-20002}"
BASE_URL="http://${CDA_HOST}:${CDA_PORT}/vehicle/v15"

# Get token
TOKEN=$(curl -s -X POST "${BASE_URL}/authorize" \
  -H "Content-Type: application/json" \
  -d '{"client_id":"user","client_secret":"pass"}' | jq -r '.access_token')

if [ -z "$TOKEN" ] || [ "$TOKEN" = "null" ]; then
    echo "Error: Failed to get token" >&2
    exit 1
fi

# Output just the token
echo "$TOKEN"
