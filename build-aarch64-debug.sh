#!/bin/bash
cross build --target aarch64-unknown-linux-gnu --features openssl-vendored "$@"
