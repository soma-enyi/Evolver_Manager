#!/usr/bin/env bash
# deploy.sh — Deploy proxy + implementation_v1 and initialise the proxy.
#
# TODO: implement this script
# Steps needed:
#   1. Build contracts:  cargo build --release --target wasm32-unknown-unknown
#   2. Deploy implementation_v1.wasm via `stellar contract deploy`
#   3. Deploy proxy.wasm via `stellar contract deploy`
#   4. Call proxy.init(admin, v1_address) via `stellar contract invoke`
#   5. Print deployed addresses for use in upgrade.sh / invoke.sh
#
# Required env vars: ADMIN_SECRET, RPC_URL, NETWORK_PASSPHRASE

set -euo pipefail
echo "deploy.sh: not yet implemented"
exit 1
