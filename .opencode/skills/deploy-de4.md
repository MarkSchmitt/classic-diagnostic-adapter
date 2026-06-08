---
name: deploy-de4
description: Build the CDA binary for de4 (aarch64/arm64), copy it to the device, and start/stop it.
---

## de4 Device

The de4 OBD stick is an **aarch64 / arm64** device, reachable via `ssh de4`.
CDA lives at `/home/root/cda/` on the device.

## Build for de4

Use `cross` (not `cargo`) to cross-compile:

```bash
./build-aarch64-release.sh
```

This runs:
```
cross build --target aarch64-unknown-linux-gnu --features openssl-vendored --release
```

The compiled binary is at:
```
target/aarch64-unknown-linux-gnu/release/opensovd-cda
```

## Deploy (copy to de4)

```bash
scp target/aarch64-unknown-linux-gnu/release/opensovd-cda de4:/home/root/cda/opensovd-cda
```

## Start / Stop CDA on de4

NEVER start the cda manually, always use the start and stop scripts!

```bash
# Start (clears logs, starts candump + CDA in background, writes PIDs)
ssh de4 'cd /home/root/cda && ./start.sh'

# Stop (sends SIGTERM to CDA and candump, removes PID files)
ssh de4 'cd /home/root/cda && ./stop.sh'

# Restart after a new binary is deployed
ssh de4 'cd /home/root/cda && ./stop.sh; ./start.sh'
```

PID files: `/home/root/cda/cda.pid`, `/home/root/cda/candump.pid`

## Log Files

**Both log files are deleted and recreated fresh on every `start.sh` run.**

| File | Contents |
|------|----------|
| `/home/root/cda/cda.log` | CDA (opensovd-cda) stdout + stderr |
| `/home/root/cda/candump.log` | Raw CAN frames from `candump can0` |

**These files grow very quickly and can become very large — never read them as a whole.**
Always use `tail`, `grep`, or line-limited commands:

```bash
# Last N lines
ssh de4 'tail -50 /home/root/cda/cda.log'
ssh de4 'tail -100 /home/root/cda/candump.log'

# Follow live output
ssh de4 'tail -f /home/root/cda/cda.log'

# Search for errors without loading the full file
ssh de4 'grep -i error /home/root/cda/cda.log | tail -20'
ssh de4 'grep "7BB" /home/root/cda/candump.log | tail -20'

# Check file size before deciding how to read
ssh de4 'ls -lh /home/root/cda/*.log'
```

## Full deploy + restart workflow

```bash
./build-aarch64-release.sh && \
scp target/aarch64-unknown-linux-gnu/release/opensovd-cda de4:/home/root/cda/opensovd-cda && \
ssh de4 'cd /home/root/cda && ./stop.sh; ./start.sh'
```

## Verify it's running

```bash
ssh de4 'ps aux | grep opensovd-cda | grep -v grep'
ssh de4 'tail -20 /home/root/cda/cda.log'
```
