#!/bin/bash
echo "Building .. storing logs in /tmp/cda_build.log"
cross build --target aarch64-unknown-linux-gnu --features openssl-vendored --release "$@" > /tmp/cda_build.log
