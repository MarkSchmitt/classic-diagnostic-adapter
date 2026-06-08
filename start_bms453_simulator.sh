#!/bin/bash

# Start or stop the BMS453 CAN/ISO-TP simulator.
#
# Usage:
#   ./start_bms453_simulator.sh                       # start with defaults
#   ./start_bms453_simulator.sh start                 # explicit start
#   ./start_bms453_simulator.sh -v BMS453_Variant_005000 \
#                                                     # start with a specific variant
#   ./start_bms453_simulator.sh start vxcan1 -v BMS453 # interface + variant
#   ./start_bms453_simulator.sh stop                  # stop a running instance
#   ./start_bms453_simulator.sh status                # report whether running
#   ./start_bms453_simulator.sh restart                # stop then start
#
# On start:
#   - runs `cargo run -p cda-simulator` in the background
#   - writes the PID to ./simulator.pid
#   - redirects stdout+stderr to ./simulator.log
#   - any args after the lifecycle verb are forwarded to cda-simulator
#     (e.g. interface name like vxcan0, variant flag -v ..., etc.)
#
# On stop:
#   - sends SIGTERM to the cargo wrapper, then to the cda-simulator child
#   - removes ./simulator.pid

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

MDD_FILE="$SCRIPT_DIR/mdds/BMS453_00.04.02.mdd"

PID_FILE="$SCRIPT_DIR/simulator.pid"
LOG_FILE="$SCRIPT_DIR/simulator.log"

is_running() {
    [ -f "$PID_FILE" ] || return 1
    local pid
    pid=$(cat "$PID_FILE")
    [ -n "$pid" ] || return 1
    kill -0 "$pid" 2>/dev/null
}

start() {
    if is_running; then
        echo "Simulator is already running (pid $(cat "$PID_FILE")). Use '$0 stop' first."
        return 1
    fi

    : > "$LOG_FILE"
    echo "Starting BMS453 simulator in background..."
    echo "  MDD file: $MDD_FILE"
    echo "  args:     $*"
    echo "Output is being redirected to: $LOG_FILE"

    nohup cargo run -p cda-simulator -- \
        -m "$MDD_FILE" \
        "$@" > "$LOG_FILE" 2>&1 &
    echo $! > "$PID_FILE"

    # Wait a moment to catch immediate-startup failures.
    sleep 2
    if is_running; then
        echo "✓ Simulator started (pid $(cat "$PID_FILE")). Tail with: tail -f $LOG_FILE"
    else
        echo "✗ Simulator exited immediately. Last log lines:"
        tail -20 "$LOG_FILE"
        rm -f "$PID_FILE"
        return 1
    fi
}

stop() {
    if ! is_running; then
        echo "Simulator is not running (no pid file or process gone)."
        rm -f "$PID_FILE"
        return 0
    fi

    local pid
    pid=$(cat "$PID_FILE")
    echo "Stopping simulator (pid $pid)..."

    # The pid is the cargo wrapper; cargo's child is cda-simulator.
    # Kill the child first (graceful), then the wrapper if needed.
    pkill -TERM -P "$pid" 2>/dev/null || true
    kill -TERM "$pid" 2>/dev/null || true

    # Wait up to 10s for graceful exit
    for _ in $(seq 1 20); do
        if ! kill -0 "$pid" 2>/dev/null; then
            rm -f "$PID_FILE"
            echo "✓ Simulator stopped."
            return 0
        fi
        sleep 0.5
    done

    echo "Process did not stop gracefully, sending SIGKILL..."
    pkill -KILL -P "$pid" 2>/dev/null || true
    kill -KILL "$pid" 2>/dev/null || true
    rm -f "$PID_FILE"
    echo "✓ Simulator killed."
}

status() {
    if is_running; then
        echo "Simulator is running (pid $(cat "$PID_FILE"))."
        echo "Log: $LOG_FILE"
    else
        echo "Simulator is not running."
        [ -f "$PID_FILE" ] && echo "(stale pid file present)" || true
    fi
}

case "${1:-start}" in
    start)   shift; start "$@" ;;
    stop)    stop ;;
    restart) shift; stop || true; start "$@" ;;
    status)  status ;;
    *)
        # Backward compatibility: any other verb (e.g. "-v", "vxcan0")
        # is treated as a simulator argument and we start in the default mode.
        start "$@"
        ;;
esac
