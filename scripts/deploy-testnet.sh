#!/usr/bin/env bash
# Arisan Orbit — zero-cost testnet deployment (friendbot-funded).
# Prereqs: stellar CLI + rust wasm32v1-none target.
set -euo pipefail
cd "$(dirname "$0")/.."
STELLAR="${STELLAR:-stellar}"
NET="${NET:-testnet}"

echo "== Build contract =="
"$STELLAR" contract build
WASM=target/wasm32v1-none/release/arisan_orbit.wasm

echo "== Identities (friendbot) =="
for name in arisan-admin arisan-ana arisan-budi arisan-citra; do
  "$STELLAR" keys generate "$name" --network $NET --fund 2>/dev/null || true
  echo "$name: $("$STELLAR" keys address "$name")"
done
ADMIN=$("$STELLAR" keys address arisan-admin)
ANA=$("$STELLAR" keys address arisan-ana)
BUDI=$("$STELLAR" keys address arisan-budi)
CITRA=$("$STELLAR" keys address arisan-citra)

echo "== Deploy =="
CID=$("$STELLAR" contract deploy --wasm "$WASM" --source arisan-admin --network $NET)
echo "CONTRACT_ID=$CID"

# Native XLM SAC on testnet
TOKEN=$("$STELLAR" contract id asset --asset native --network $NET)
echo "TOKEN_XLM_SAC=$TOKEN"

echo "== Initialize: 3 members, 10 XLM/round, 1-day rounds =="
"$STELLAR" contract invoke --id "$CID" --source arisan-admin --network $NET -- \
  initialize --admin "$ADMIN" --token "$TOKEN" \
  --contribution 100000000 --round_duration 86400 \
  --members "[\"$ANA\",\"$BUDI\",\"$CITRA\"]"

"$STELLAR" contract invoke --id "$CID" --source arisan-admin --network $NET -- start
echo "Circle live. Demo a round:"
echo "  stellar contract invoke --id $CID --source arisan-ana   --network testnet -- contribute --member $ANA"
echo "  stellar contract invoke --id $CID --source arisan-budi  --network testnet -- contribute --member $BUDI"
echo "  stellar contract invoke --id $CID --source arisan-citra --network testnet -- contribute --member $CITRA"
echo "  # third contribution releases the 30 XLM pot to Ana automatically"
