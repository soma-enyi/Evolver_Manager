#!/usr/bin/env bash
# upgrade.sh — Deploy implementation_v2 and call proxy.upgrade().
#
# TODO: implement this script
# Steps needed:
#   1. Build implementation_v2: cargo build --release --target wasm32-unknown-unknown -p implementation_v2
#   2. Deploy implementation_v2.wasm via `stellar contract deploy`
#   3. Call proxy.upgrade(new_implementation) via `stellar contract invoke`
#   4. Verify proxy.get_version() incremented
#
# Required env vars: ADMIN_SECRET, PROXY_ADDRESS, RPC_URL, NETWORK_PASSPHRASE

set -euo pipefail
echo "upgrade.sh: not yet implemented"
exit 1
