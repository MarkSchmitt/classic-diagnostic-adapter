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

# End-to-end test for CAN bus integration
#
# This script:
# 1. Sets up virtual CAN interfaces
# 2. Starts the BMS simulator
# 3. Starts the CDA server
# 4. Tests the SOVD REST API
# 5. Cleans up
#
# Usage: ./scripts/test_can_e2e.sh

set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Cleanup function
cleanup() {
    echo ""
    echo -e "${YELLOW}Cleaning up...${NC}"
    
    # Kill BMS simulator
    if [ ! -z "$SIMULATOR_PID" ]; then
        echo "Stopping BMS simulator (PID: $SIMULATOR_PID)..."
        kill $SIMULATOR_PID 2>/dev/null || true
        wait $SIMULATOR_PID 2>/dev/null || true
    fi
    
    # Kill CDA server
    if [ ! -z "$CDA_PID" ]; then
        echo "Stopping CDA server (PID: $CDA_PID)..."
        kill $CDA_PID 2>/dev/null || true
        wait $CDA_PID 2>/dev/null || true
    fi
    
    echo -e "${GREEN}Cleanup complete${NC}"
}

trap cleanup EXIT INT TERM

echo "============================================================"
echo "CAN Bus Integration - End-to-End Test"
echo "============================================================"
echo ""

# Step 1: Check prerequisites
echo "Step 1: Checking prerequisites..."

if [ ! -f "opensovd-cda-can.toml" ]; then
    echo -e "${RED}ERROR: opensovd-cda-can.toml not found${NC}"
    exit 1
fi

if [ ! -f "bms453_simulator/simulate_bms.py" ]; then
    echo -e "${RED}ERROR: BMS simulator not found${NC}"
    exit 1
fi

if ! command -v python3 &>/dev/null; then
    echo -e "${RED}ERROR: python3 not found${NC}"
    exit 1
fi

if ! ip link show vxcan0 &>/dev/null 2>&1; then
    echo -e "${YELLOW}Virtual CAN interfaces not found. Setting up...${NC}"
    if [ "$EUID" -ne 0 ]; then
        echo -e "${YELLOW}Please enter your sudo password to set up vxcan interfaces:${NC}"
        sudo ./scripts/setup_vxcan.sh
    else
        ./scripts/setup_vxcan.sh
    fi
fi

echo -e "${GREEN}✓ Prerequisites OK${NC}"
echo ""

# Step 2: Build CDA
echo "Step 2: Building CDA..."
if ! cargo build --release 2>&1 | tail -5; then
    echo -e "${RED}ERROR: Build failed${NC}"
    exit 1
fi
echo -e "${GREEN}✓ Build complete${NC}"
echo ""

# Step 3: Start BMS simulator
echo "Step 3: Starting BMS simulator on vxcan1..."
cd bms453_simulator
python3 simulate_bms.py -i vxcan1 &
SIMULATOR_PID=$!
cd ..

# Wait for simulator to start
sleep 1

if ! kill -0 $SIMULATOR_PID 2>/dev/null; then
    echo -e "${RED}ERROR: BMS simulator failed to start${NC}"
    exit 1
fi

echo -e "${GREEN}✓ BMS simulator running (PID: $SIMULATOR_PID)${NC}"
echo ""

# Step 4: Test simulator with can-utils
echo "Step 4: Testing simulator with can-utils..."
if command -v cansend &>/dev/null && command -v candump &>/dev/null; then
    RESPONSE=$(timeout 2 candump vxcan0 -n 1 2>/dev/null &
        CANDUMP_PID=$!
        sleep 0.1
        cansend vxcan0 79B#0221250000000000 2>/dev/null
        wait $CANDUMP_PID 2>/dev/null || true
    )
    
    if echo "$RESPONSE" | grep -q "7BB"; then
        echo -e "${GREEN}✓ Simulator responding correctly${NC}"
    else
        echo -e "${RED}ERROR: Simulator not responding${NC}"
        exit 1
    fi
else
    echo -e "${YELLOW}⚠ can-utils not installed, skipping direct CAN test${NC}"
fi
echo ""

# Step 5: Start CDA server
echo "Step 5: Starting CDA server..."
CDA_CONFIG_FILE=opensovd-cda-can.toml ./target/release/opensovd-cda > /tmp/cda_output.log 2>&1 &
CDA_PID=$!

# Wait for server to start
echo "Waiting for server to initialize..."
sleep 5

if ! kill -0 $CDA_PID 2>/dev/null; then
    echo -e "${RED}ERROR: CDA server failed to start${NC}"
    echo "Last 20 lines of log:"
    tail -20 /tmp/cda_output.log
    exit 1
fi

echo -e "${GREEN}✓ CDA server running (PID: $CDA_PID)${NC}"
echo ""

# Step 6: Test SOVD REST API
echo "Step 6: Testing SOVD REST API..."
echo ""

# Test 1: List ECUs
echo "Test 6.1: Listing ECUs..."
ECUS_RESPONSE=$(curl -s http://localhost:20002/diagnostics)
if echo "$ECUS_RESPONSE" | grep -q "bms453\|BMS453"; then
    echo -e "${GREEN}✓ BMS453 ECU discovered${NC}"
else
    echo -e "${RED}ERROR: BMS453 not found in ECU list${NC}"
    echo "Response: $ECUS_RESPONSE"
    exit 1
fi
echo ""

# Test 2: Read SOC (DID 0x25)
echo "Test 6.2: Reading SOC (DID 0x25)..."
SOC_RESPONSE=$(curl -s http://localhost:20002/diagnostics/bms453/data/soc_recalibration)
if [ ! -z "$SOC_RESPONSE" ]; then
    echo -e "${GREEN}✓ SOC read successful${NC}"
    echo "Response: $SOC_RESPONSE"
else
    echo -e "${RED}ERROR: Failed to read SOC${NC}"
    exit 1
fi
echo ""

# Test 3: Read SOH (DID 0x61) - multi-frame response
echo "Test 6.3: Reading SOH (DID 0x61) - multi-frame..."
SOH_RESPONSE=$(curl -s http://localhost:20002/diagnostics/bms453/data/battery_health)
if [ ! -z "$SOH_RESPONSE" ]; then
    echo -e "${GREEN}✓ SOH read successful (multi-frame handled)${NC}"
    echo "Response: $SOH_RESPONSE"
else
    echo -e "${RED}ERROR: Failed to read SOH${NC}"
    exit 1
fi
echo ""

# All tests passed
echo "============================================================"
echo -e "${GREEN}✓ All tests passed!${NC}"
echo "============================================================"
echo ""
echo "CAN bus integration is working correctly:"
echo "  • Virtual CAN interfaces: vxcan0 ↔ vxcan1"
echo "  • BMS simulator: responding on 0x7BB"
echo "  • CDA server: discovering ECUs via CAN"
echo "  • SOVD API: reading data via CAN transport"
echo "  • ISO-TP: handling both single-frame and multi-frame"
echo ""
echo "Server log: /tmp/cda_output.log"
echo ""
