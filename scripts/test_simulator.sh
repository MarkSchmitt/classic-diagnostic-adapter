#!/bin/bash
# Copyright (c) 2025 The Contributors to Eclipse OpenSOVD (see CONTRIBUTORS)
#
# See the NOTICE file(s) distributed with this work for additional
# information regarding copyright ownership.
#
# This program and the accompanying materials are made available under the
# terms of the Apache License Version 2.0 which is available at
# https://www.apache.org/licenses/LICENSE-2.0
#
# SPDX-License-Identifier: Apache-2.0

# Quick test that BMS simulator is responding on vxcan0
#
# Prerequisites:
# - Virtual CAN interfaces set up (run setup_vxcan.sh)
# - BMS simulator running on vxcan1
# - can-utils installed (for cansend/candump)

set -e

echo "============================================================"
echo "Testing BMS Simulator Communication"
echo "============================================================"

# Check if vxcan0 exists
if ! ip link show vxcan0 &>/dev/null; then
    echo "ERROR: vxcan0 interface not found"
    echo "Please run: sudo ./scripts/setup_vxcan.sh"
    exit 1
fi

# Check if can-utils is installed
if ! command -v cansend &>/dev/null || ! command -v candump &>/dev/null; then
    echo "ERROR: can-utils not installed"
    echo "Install with: sudo apt install can-utils (Debian/Ubuntu)"
    echo "           or: sudo emerge can-utils (Gentoo)"
    exit 1
fi

echo ""
echo "Sending SOC read request (DID 0x25) to BMS..."
echo "Request CAN ID: 0x79B"
echo "Response CAN ID: 0x7BB"
echo ""

# Start candump in background to capture response
RESPONSE=$(timeout 2 candump vxcan0 -n 1 2>/dev/null &
    CANDUMP_PID=$!
    sleep 0.1
    # Send ReadDataByIdentifier for DID 0x25 (SOC)
    cansend vxcan0 79B#0221250000000000 2>/dev/null
    wait $CANDUMP_PID 2>/dev/null || true
)

echo "Response received:"
echo "$RESPONSE"
echo ""

# Check if we got a response from 0x7BB
if echo "$RESPONSE" | grep -q "7BB"; then
    echo "✓ SUCCESS: BMS simulator is responding correctly!"
    echo ""
    echo "The response should contain:"
    echo "  - CAN ID 0x7BB (response ID)"
    echo "  - Service response 0x61 (positive response to 0x21)"
    echo "  - DID 0x25"
    echo "  - SOC data (should be ~75% = 0x04B0)"
    echo ""
    exit 0
else
    echo "✗ FAILED: No response from BMS simulator"
    echo ""
    echo "Troubleshooting:"
    echo "1. Make sure the simulator is running:"
    echo "   cd bms453_simulator && python3 simulate_bms.py -i vxcan1"
    echo "2. Check that vxcan0 and vxcan1 are linked:"
    echo "   ip link show type vcan"
    echo "3. Monitor CAN traffic:"
    echo "   candump vxcan0"
    echo ""
    exit 1
fi
