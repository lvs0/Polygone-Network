#!/usr/bin/env bash
# Polygone TUI — preuve réelle du rendu sur une gateway vivante.
#
# Démarre la gateway, crée un pool et un job par l'API, attend l'exécution par
# le worker local, puis vérifie la frame `--once` : les données réelles
# apparaissent, le daemon absent est nommé, et une gateway arrêtée donne
# « gateway injoignable » sans panic.
#
#   ./scripts/tui-smoke.sh
#   POLYGONE_BIN_DIR=/opt/polygone/bin ./scripts/tui-smoke.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${POLYGONE_BIN_DIR:-$ROOT/target/debug}"
TUI="$BIN_DIR/polygone-tui"
GATEWAY="$BIN_DIR/polygone-gateway"
PORT="${POLYGONE_TUI_SMOKE_PORT:-18095}"
BASE="http://127.0.0.1:$PORT"
STATE="$(mktemp -d)"
GATEWAY_PID=""

cleanup() {
    [ -n "$GATEWAY_PID" ] && kill "$GATEWAY_PID" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "$STATE"
}
trap cleanup EXIT

for binary in "$TUI" "$GATEWAY"; do
    [ -x "$binary" ] || {
        echo "binaire absent : $binary (cargo build -p polygone-tui -p polygone-gateway --bins)" >&2
        exit 1
    }
done

"$TUI" --help | grep -q -- '--once' || {
    echo "l'aide de la TUI ne documente pas --once" >&2
    exit 1
}

mkdir -p "$STATE/home"
cd "$ROOT"
HOME="$STATE/home" \
POLYGONE_GATEWAY_ADDR="127.0.0.1:$PORT" \
POLYGONE_GATEWAY_JOBS="$STATE/jobs.json" \
    "$GATEWAY" >"$STATE/gateway.log" 2>&1 &
GATEWAY_PID=$!

ready=0
for _ in $(seq 1 100); do
    if curl -fsS "$BASE/api/v1/pools" >/dev/null 2>&1; then
        ready=1
        break
    fi
    sleep 0.1
done
[ "$ready" -eq 1 ] || {
    echo "gateway muette sur $BASE" >&2
    tail -20 "$STATE/gateway.log" >&2
    exit 1
}

POOL_JSON="$(curl -fsS -H 'Content-Type: application/json' \
    -d '{"name":"tui-lab","owner":"hope"}' "$BASE/api/v1/pools")"
POOL_ID="$(printf '%s' "$POOL_JSON" |
    python3 -c 'import json,sys; print(json.load(sys.stdin)["pool"]["id"])')"

JOB_JSON="$(curl -fsS -H 'Content-Type: application/json' -d "$(python3 - "$POOL_ID" <<'PY'
import json, sys
print(json.dumps({
    "pool_id": sys.argv[1],
    "owner": "hope",
    "name": "tui alpha",
    "kind": "blake3",
    "task_count": 2,
    "max_output_bytes": 4096,
    "input_hex": "747569".encode().hex(),
}))
PY
)" "$BASE/api/v1/jobs")"
JOB_ID="$(printf '%s' "$JOB_JSON" |
    python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["spec"]["id"])')"

state=""
for _ in $(seq 1 100); do
    state="$(curl -fsS "$BASE/api/v1/jobs/$JOB_ID" |
        python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["state"])')"
    case "$state" in
        succeeded|failed|cancelled|expired) break ;;
    esac
    sleep 0.2
done
[ "$state" = "succeeded" ] || {
    echo "job non réussi : $state" >&2
    exit 1
}

"$TUI" --gateway "$BASE" --once --screen calcul >"$STATE/frame.txt"
cat "$STATE/frame.txt"

for expected in \
    "Pools privés (1)" \
    "tui-lab" \
    "Jobs batch (1)" \
    "tui alpha" \
    "succeeded" \
    "gateway joignable" \
    "daemon absent"; do
    grep -qF -- "$expected" "$STATE/frame.txt" || {
        echo "frame incomplète : « $expected » absent" >&2
        exit 1
    }
done

# La TUI ne doit pas inventer de zéro quand le daemon local est absent.
if grep -qE '(^|[^0-9])0 %' "$STATE/frame.txt"; then
    echo "un pourcentage nul a été inventé alors que le daemon est absent" >&2
    exit 1
fi

# Gateway arrêtée : message explicite, code de sortie 0, aucune panic.
kill "$GATEWAY_PID"
wait "$GATEWAY_PID" 2>/dev/null || true
GATEWAY_PID=""
"$TUI" --gateway "$BASE" --once >"$STATE/down.txt"
grep -qF "gateway injoignable" "$STATE/down.txt" || {
    echo "gateway arrêtée non signalée" >&2
    cat "$STATE/down.txt" >&2
    exit 1
}
if grep -qiE 'panicked|unwrap failed' "$STATE/down.txt"; then
    echo "panic détectée hors ligne" >&2
    exit 1
fi

echo
echo "TUI_SMOKE_OK — pool et job réels affichés, daemon absent nommé,"
echo "gateway arrêtée signalée, aucune valeur inventée."
