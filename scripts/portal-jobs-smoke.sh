#!/usr/bin/env bash
# Portal Compute — preuve HTTP réelle des requêtes envoyées par le Portal.
#
# Le Portal ne peut pas être vérifié par une simple lecture : ce script
# démarre la gateway réelle, puis envoie exactement les corps du Portal
# (création de pool, ajout de membre, soumission d'un job **sans**
# `workload_digest`), attend l'exécution par le worker local et relit les
# sorties. Il vérifie aussi que le Portal est bien servi par la gateway.
#
#   ./scripts/portal-jobs-smoke.sh
#   POLYGONE_BIN_DIR=/opt/polygone/bin ./scripts/portal-jobs-smoke.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${POLYGONE_BIN_DIR:-$ROOT/target/debug}"
GATEWAY_BIN="$BIN_DIR/polygone-gateway"
PORT="${POLYGONE_PORTAL_SMOKE_PORT:-18091}"
ADDR="127.0.0.1:$PORT"
BASE="http://$ADDR"
STATE="$(mktemp -d)"
GATEWAY_PID=""

cleanup() {
    [ -n "$GATEWAY_PID" ] && kill "$GATEWAY_PID" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "$STATE"
}
trap cleanup EXIT

[ -x "$GATEWAY_BIN" ] || {
    echo "binaire absent : $GATEWAY_BIN (lancer cargo build -p polygone-gateway --bins)" >&2
    exit 1
}

mkdir -p "$STATE/home"
# Le binaire du dépôt résout `./web` depuis le répertoire courant.
cd "$ROOT"

HOME="$STATE/home" \
POLYGONE_GATEWAY_ADDR="$ADDR" \
POLYGONE_GATEWAY_JOBS="$STATE/jobs.json" \
    "$GATEWAY_BIN" >"$STATE/gateway.log" 2>&1 &
GATEWAY_PID=$!

ready=0
for _ in $(seq 1 100); do
    if curl -fsS "$BASE/api/v1/pools" >/dev/null 2>&1; then
        ready=1
        break
    fi
    sleep 0.1
done
if [ "$ready" -ne 1 ]; then
    echo "la gateway n'a pas répondu sur $ADDR" >&2
    tail -20 "$STATE/gateway.log" >&2
    exit 1
fi

# 1. Le Portal et sa couche API sont réellement servis, et la couche API
#    connaît bien les routes pools/jobs.
curl -fsS "$BASE/portal/views.js" -o "$STATE/views.js"
grep -q 'data-form="job"' "$STATE/views.js" || {
    echo "portal/views.js ne contient pas le formulaire de job" >&2
    exit 1
}
curl -fsS "$BASE/portal/app.js" -o "$STATE/app.js"
grep -q 'submitJob' "$STATE/app.js" || {
    echo "portal/app.js ne contient pas le gestionnaire de soumission" >&2
    exit 1
}
curl -fsS "$BASE/portal/api.js" -o "$STATE/api.js"
grep -q '/api/v1/pools' "$STATE/api.js" || {
    echo "portal/api.js ne déclare pas /api/v1/pools" >&2
    exit 1
}
echo "portal servi : app.js + api.js + routes pools/jobs"

# 2. Corps exact du formulaire « Créer un pool ».
POOL_JSON="$(curl -fsS -H 'Content-Type: application/json' \
    -d '{"name":"portal-smoke","owner":"portal"}' "$BASE/api/v1/pools")"
POOL_ID="$(printf '%s' "$POOL_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["pool"]["id"])')"
echo "pool créé : $POOL_ID"

# 3. Corps exact de l'ajout de membre.
curl -fsS -H 'Content-Type: application/json' \
    -d '{"node_id":"portal-smoke-node"}' \
    "$BASE/api/v1/pools/$POOL_ID/members" >"$STATE/member.json"
python3 - "$STATE/member.json" <<'PY'
import json, sys
pool = json.load(open(sys.argv[1]))["pool"]
assert "portal-smoke-node" in pool["members"], pool
print("membre enregistré :", pool["members"])
PY

# 4. Corps exact du formulaire « Soumettre un job » — sans workload_digest.
JOB_JSON="$(curl -fsS -H 'Content-Type: application/json' -d "$(python3 - "$POOL_ID" <<'PY'
import json, sys
print(json.dumps({
    "pool_id": sys.argv[1],
    "owner": "portal",
    "name": "portal smoke",
    "kind": "blake3",
    "task_count": 2,
    "max_output_bytes": 65536,
    "input_hex": "polygone".encode().hex(),
}))
PY
)" "$BASE/api/v1/jobs")"
JOB_ID="$(printf '%s' "$JOB_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["spec"]["id"])')"
printf '%s' "$JOB_JSON" >"$STATE/job.json"
echo "job soumis : $JOB_ID"

python3 - "$STATE/job.json" <<'PY'
import json, sys
job = json.load(open(sys.argv[1]))["job"]
digest = job["spec"]["workload_digest"]
assert len(digest) == 64 and all(c in "0123456789abcdef" for c in digest), digest
assert job["state"] == "queued", job["state"]
print("digest dérivé par la gateway :", digest)
PY

# 5. Le worker local de la gateway exécute ; on relit l'état réel.
FINAL=""
for _ in $(seq 1 100); do
    STATE_NOW="$(curl -fsS "$BASE/api/v1/jobs/$JOB_ID" |
        python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["state"])')"
    FINAL="$STATE_NOW"
    case "$STATE_NOW" in
        succeeded|failed|cancelled|expired) break ;;
    esac
    sleep 0.2
done
[ "$FINAL" = "succeeded" ] || {
    echo "job non réussi : $FINAL" >&2
    exit 1
}
echo "état final : $FINAL"

# 6. Les sorties sont réellement stockées et bornées.
curl -fsS "$BASE/api/v1/jobs/$JOB_ID/results" >"$STATE/results.json"
python3 - "$STATE/results.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1]))
results = data["results"]
assert len(results) == 2, results
for entry in results:
    assert entry["output_hex"], entry
    assert entry["output_len"] > 0, entry
    assert len(entry["blake3"]) == 64, entry
print("sorties stockées :", len(results), "· tâches :", sorted(r["task_id"] for r in results))
PY

# 7. La liste relue par le Portal contient le job.
curl -fsS "$BASE/api/v1/jobs?limit=50" |
    python3 -c 'import json,sys; d=json.load(sys.stdin); assert len(d["jobs"])==1, d; print("liste jobs :", d["jobs"][0]["state"])'

echo
echo "PORTAL_JOBS_OK — pool, membre, job sans digest, exécution locale et"
echo "sorties réelles, à travers les corps exacts envoyés par le Portal."
