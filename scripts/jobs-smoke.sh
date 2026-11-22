#!/usr/bin/env bash
# jobs-smoke.sh — preuve que la boucle Compute va jusqu'au résultat.
#
# Démarre une gateway réelle sur la boucle locale, avec un fichier de jobs
# temporaire (jamais `~/.polygone`), crée un pool privé, soumet un job batch,
# attend que le worker local l'exécute et lit les sorties par l'API.
#
# Usage : ./scripts/jobs-smoke.sh [port]
# Sortie : code 0 si le job atteint `succeeded` avec une sortie par tâche.
set -euo pipefail

PORT="${1:-8123}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$ROOT/target/debug/polygone-gateway"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/polygone-jobs-smoke.XXXXXX")"
LOG="$WORK/gateway.log"

cleanup() {
  if [[ -n "${GATEWAY_PID:-}" ]] && kill -0 "$GATEWAY_PID" 2>/dev/null; then
    kill "$GATEWAY_PID" 2>/dev/null || true
    wait "$GATEWAY_PID" 2>/dev/null || true
  fi
  rm -rf "$WORK"
}
trap cleanup EXIT

if [[ ! -x "$BIN" ]]; then
  echo "binaire absent : $BIN (lancer 'cargo build -p polygone-gateway')" >&2
  exit 1
fi

json() { python3 -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1]))" "$1"; }

POLYGONE_SITE_DIR="$ROOT/web" \
POLYGONE_GATEWAY_ADDR="127.0.0.1:$PORT" \
POLYGONE_GATEWAY_JOBS="$WORK/jobs.json" \
POLYGONE_GATEWAY_NODES="$WORK/nodes.json" \
POLYGONE_GATEWAY_TASKS="$WORK/tasks.json" \
  "$BIN" >"$LOG" 2>&1 &
GATEWAY_PID=$!

BASE="http://127.0.0.1:$PORT"
for _ in $(seq 1 50); do
  if curl -fsS "$BASE/api/v1/network/status" >/dev/null 2>&1; then break; fi
  sleep 0.1
done
curl -fsS "$BASE/api/v1/network/status" >/dev/null || {
  echo "gateway non joignable ; journaux :" >&2
  cat "$LOG" >&2
  exit 1
}

POOL_ID=$(curl -fsS -X POST "$BASE/api/v1/pools" \
  -H 'Content-Type: application/json' \
  -d '{"name":"smoke","owner":"smoke-owner"}' | json 'd["pool"]["id"]')
echo "pool créé : $POOL_ID"

JOB_ID=$(curl -fsS -X POST "$BASE/api/v1/jobs" \
  -H 'Content-Type: application/json' \
  -d "{\"pool_id\":\"$POOL_ID\",\"owner\":\"smoke-owner\",\"name\":\"smoke batch\",
       \"workload_digest\":\"$(printf 'ab%.0s' $(seq 1 32))\",
       \"task_count\":3,\"kind\":\"blake3\",\"input_hex\":\"706f6c79676f6e65\",
       \"deadline_in_seconds\":600,\"max_attempts\":1,
       \"output_paths\":[\"out/result.txt\"],\"max_output_bytes\":65536}" \
  | json 'd["job"]["spec"]["id"]')
echo "job soumis : $JOB_ID"

STATE=""
for _ in $(seq 1 100); do
  STATE=$(curl -fsS "$BASE/api/v1/jobs/$JOB_ID" | json 'd["job"]["state"]')
  [[ "$STATE" == "succeeded" || "$STATE" == "failed" ]] && break
  sleep 0.1
done
echo "état final : $STATE"

RESULTS=$(curl -fsS "$BASE/api/v1/jobs/$JOB_ID/results" | json 'len(d["results"])')
echo "sorties enregistrées : $RESULTS"

if [[ "$STATE" != "succeeded" ]]; then
  echo "ÉCHEC : le job n'a pas abouti" >&2
  cat "$LOG" >&2
  exit 1
fi
if [[ "$RESULTS" != "3" ]]; then
  echo "ÉCHEC : attendu 3 sorties, obtenu $RESULTS" >&2
  exit 1
fi

curl -fsS "$BASE/api/v1/jobs/$JOB_ID/results" | python3 -m json.tool | head -30
echo "OK — un pool, un job batch, un résultat, sur une gateway réelle."
