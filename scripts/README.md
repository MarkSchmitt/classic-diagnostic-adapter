# CAN Bus Testing Scripts

This directory contains scripts for testing the CAN bus transport implementation in the Classic Diagnostic Adapter.

## Scripts Overview

### 1. `setup_vxcan.sh` - Virtual CAN Setup

Creates a pair of linked virtual CAN interfaces for testing without physical CAN hardware.

**Usage:**
```bash
sudo ./scripts/setup_vxcan.sh
```

**What it does:**
- Loads the `vcan` kernel module
- Creates linked virtual CAN interfaces: `vxcan0` ↔ `vxcan1`
- Brings up both interfaces
- Displays interface status

**Result:**
- `vxcan0` - Used by the CDA (configured in `opensovd-cda-can.toml`)
- `vxcan1` - Used by the BMS simulator

Frames sent to `vxcan0` appear on `vxcan1` and vice versa.

### 2. `test_simulator.sh` - Simulator Verification

Quick test to verify the BMS simulator is responding correctly.

**Prerequisites:**
- Virtual CAN interfaces set up (`setup_vxcan.sh`)
- BMS simulator running: `cd bms453_simulator && python3 simulate_bms.py -i vxcan1`
- `can-utils` installed

**Usage:**
```bash
./scripts/test_simulator.sh
```

**What it does:**
- Sends a ReadDataByIdentifier request for DID 0x25 (SOC)
- Waits for response from the simulator
- Verifies the simulator is responding on the correct CAN ID (0x7BB)

### 3. `test_can_e2e.sh` - End-to-End Integration Test

Comprehensive automated test of the entire CAN bus stack.

**Prerequisites:**
- `sudo` access (for setting up vxcan if needed)
- Python 3 installed
- Project built or ready to build

**Usage:**
```bash
./scripts/test_can_e2e.sh
```

**What it does:**
1. Checks prerequisites (config files, simulator, Python)
2. Sets up virtual CAN interfaces if needed
3. Builds the CDA in release mode
4. Starts the BMS simulator on `vxcan1`
5. Tests the simulator with `can-utils` (if available)
6. Starts the CDA server with CAN configuration
7. Tests the SOVD REST API:
   - Lists ECUs (verifies BMS453 is discovered)
   - Reads SOC via CAN (single-frame ISO-TP)
   - Reads SOH via CAN (multi-frame ISO-TP)
8. Reports results and cleans up

**Output:**
- Colored status messages for each step
- Server log saved to `/tmp/cda_output.log`
- Automatic cleanup on exit (kills simulator and server)

## Quick Start Guide

### First-Time Setup

1. **Install prerequisites:**
   ```bash
   # Debian/Ubuntu
   sudo apt install can-utils python3
   
   # Gentoo
   sudo emerge can-utils python3
   ```

2. **Setup virtual CAN:**
   ```bash
   sudo ./scripts/setup_vxcan.sh
   ```

### Manual Testing Workflow

**Terminal 1: Setup & Monitor**
```bash
sudo ./scripts/setup_vxcan.sh
candump vxcan0  # Monitor CAN traffic
```

**Terminal 2: BMS Simulator**
```bash
cd bms453_simulator
python3 simulate_bms.py -i vxcan1
```

**Terminal 3: CDA Server**
```bash
CDA_CONFIG_FILE=opensovd-cda-can.toml cargo run --release
```

**Terminal 4: Test API**
```bash
# List ECUs
curl http://localhost:20002/diagnostics

# Read SOC
curl http://localhost:20002/diagnostics/bms453/data/soc_recalibration

# Read SOH
curl http://localhost:20002/diagnostics/bms453/data/battery_health
```

### Automated Testing

Just run the end-to-end test:
```bash
./scripts/test_can_e2e.sh
```

## Troubleshooting

### "vcan module not found"
Your kernel doesn't have CAN support enabled. On most distributions, this is built-in. If not, you'll need to compile your kernel with `CONFIG_CAN=m` and `CONFIG_CAN_VXCAN=m`.

### "BMS simulator not responding"
1. Check the simulator is running: `ps aux | grep simulate_bms`
2. Verify it's using the correct interface: should be `vxcan1`
3. Check CAN traffic: `candump vxcan1`

### "No ECUs discovered"
1. Check CDA logs for CAN initialization errors
2. Verify the configuration file has correct CAN IDs:
   - Request: `0x79B` (1947)
   - Response: `0x7BB` (1979)
3. Test the simulator directly with `test_simulator.sh`

### "Permission denied" on vxcan setup
The `setup_vxcan.sh` script requires root privileges. Run with `sudo`.

## Architecture Notes

### Virtual CAN Pair
```
┌─────────────┐         ┌─────────────┐
│     CDA     │◄───────►│     BMS     │
│   (vxcan0)  │  linked │ (vxcan1)    │
└─────────────┘         └─────────────┘
```

### CAN IDs Used
- **Request (CDA → BMS):** `0x79B` (1947 decimal)
- **Response (BMS → CDA):** `0x7BB` (1979 decimal)

### ISO-TP Frame Types Tested
- **Single Frame:** SOC read (DID 0x25) - response fits in one frame
- **Multi-Frame:** SOH read (DID 0x61) - requires segmentation
  - First Frame (FF)
  - Flow Control (FC)
  - Consecutive Frames (CF)

## Related Files

- `/opensovd-cda-can.toml` - CAN configuration file
- `/bms453_simulator/` - BMS453 simulator implementation
- `/mdds/BMS453_00.04.02.mdd` - Diagnostic database
- `/CANBUS_PLAN.md` - Implementation plan and architecture

## See Also

- [CAN Bus Implementation Plan](../CANBUS_PLAN.md)
- [BMS Simulator README](../bms453_simulator/README.md) (if exists)
- [ISO-TP Protocol Specification](https://en.wikipedia.org/wiki/ISO_15765-2)
