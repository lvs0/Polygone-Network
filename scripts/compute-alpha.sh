#!/usr/bin/env bash
# Polygone Compute Alpha — un pool, un job, un résultat vérifié.
#
# Ce script ne simule rien : il démarre une gateway réelle, un worker réel dans
# un processus séparé, soumet un job batch, attend sa fin, recalcule les
# empreintes des sorties, puis prouve qu'une empreinte annoncée fausse est
# refusée sans écrire d'état.
#
#   ./scripts/compute-alpha.sh                          # binaires de target/debug
#   POLYGONE_BIN_DIR=/opt/polygone/bin ./scripts/compute-alpha.sh
#   POLYGONE_GATEWAY_ADDR=100.65.62.54:8088 ./scripts/compute-alpha.sh
#
# Variables :
#   POLYGONE_BIN_DIR        répertoire des binaires (défaut target/debug) ;
#                           défini ⇒ aucune compilation n'est lancée.
#   POLYGONE_ALPHA_CWD      répertoire de travail (défaut : racine du dépôt).
#   POLYGONE_ALPHA_STATE    répertoire d'état jetable.
#   POLYGONE_GATEWAY_ADDR   adresse d'écoute ; non locale ⇒ jeton obligatoire.
#
# Pour un second hôte physique, lancer la gateway sur une adresse de son réseau
# de confiance, puis sur l'autre machine :
#
#   polygone-node worker --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN" --name cue-sandbox
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${POLYGONE_BIN_DIR:-$ROOT/target/debug}"
GATEWAY_BIN="$BIN_DIR/polygone-gateway"
NODE_BIN="$BIN_DIR/polygone-node"
WORKDIR="${POLYGONE_ALPHA_CWD:-$ROOT}"

ADDR="${POLYGONE_GATEWAY_ADDR:-127.0.0.1:${POLYGONE_ALPHA_PORT:-18088}}"
TOKEN="${POLYGONE_GATEWAY_TOKEN:-$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')}"
WORKER_NAME="${POLYGONE_WORKER_NAME:-worker-local}"
STATE="${POLYGONE_ALPHA_STATE:-/tmp/polygone-compute-alpha}"
BASE="http://$ADDR"

case "$ADDR" in
    127.*|"[::1]"*|localhost*) ;;
    *)
        if [ "${#TOKEN}" -lt 32 ]; then
            echo "jeton trop court pour une écoute non locale (32 caractères minimum)" >&2
            exit 1
        fi
        ;;
esac

for bin in "$GATEWAY_BIN" "$NODE_BIN"; do
    [ -x "$bin" ] || { echo "binaire absent ou non exécutable : $bin" >&2; exit 1; }
done

echo "== Polygone Compute Alpha =="
echo "binaires: $BIN_DIR"
echo "gateway : $ADDR"
echo "worker  : $WORKER_NAME (processus séparé)"
echo "état    : $STATE"
echo

if [ -z "${POLYGONE_BIN_DIR:-}" ]; then
    ( cd "$ROOT" && cargo build -q -p polygone-gateway --bins )
fi

rm -rf "$STATE"
mkdir -p "$STATE/home"

cd "$WORKDIR"

GATEWAY_PID=""
WORKER_PID=""
cleanup() {
    [ -n "$WORKER_PID" ] && kill "$WORKER_PID" 2>/dev/null || true
    [ -n "$GATEWAY_PID" ] && kill "$GATEWAY_PID" 2>/dev/null || true
    wait 2>/dev/null || true
}
trap cleanup EXIT

# Le worker local de la gateway est désactivé : seul le worker distant doit
# exécuter, sinon la preuve ne prouverait rien sur le placement. `HOME` est
# isolé pour que la démonstration ne touche jamais l'état réel de l'utilisateur.
# Aucun `--site-dir` : le binaire installé résout `../share/polygone/web`
# relativement à lui-même, et le binaire du dépôt retombe sur `./web`.
HOME="$STATE/home" \
POLYGONE_GATEWAY_ADDR="$ADDR" \
POLYGONE_GATEWAY_TOKEN="$TOKEN" \
POLYGONE_GATEWAY_JOBS="$STATE/jobs.json" \
POLYGONE_GATEWAY_WORKER=0 \
    "$GATEWAY_BIN" >"$STATE/gateway.log" 2>&1 &
GATEWAY_PID=$!

ready=0
for _ in $(seq 1 100); do
    if "$NODE_BIN" pool-list --gateway "$BASE" --token "$TOKEN" >/dev/null 2>&1; then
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
echo "gateway prête (PID $GATEWAY_PID)"

"$NODE_BIN" worker --gateway "$BASE" --token "$TOKEN" --name "$WORKER_NAME" \
    --interval-ms 200 >"$STATE/worker.log" 2>&1 &
WORKER_PID=$!
echo "worker démarré (PID $WORKER_PID)"
echo

POOL_ID="$("$NODE_BIN" pool-create --gateway "$BASE" --token "$TOKEN" \
    --name "alpha" --owner "hope" | sed -n 's/^pool créé : //p')"
[ -n "$POOL_ID" ] || { echo "aucun pool créé" >&2; exit 1; }
echo "pool : $POOL_ID"

"$NODE_BIN" pool-add-member --gateway "$BASE" --token "$TOKEN" \
    --pool "$POOL_ID" --node "$WORKER_NAME"
echo

JOB_ID="$("$NODE_BIN" submit --gateway "$BASE" --token "$TOKEN" \
    --pool "$POOL_ID" --kind blake3 --input "polygone" --tasks 4 \
    --name "blake3 × 4" | sed -n 's/^job soumis : //p')"
[ -n "$JOB_ID" ] || { echo "aucun job soumis" >&2; exit 1; }
echo

"$NODE_BIN" wait --gateway "$BASE" --token "$TOKEN" --job "$JOB_ID" --timeout 60

echo
echo "--- scénario négatif : empreinte annoncée fausse ---"
# Le worker est arrêté pour que le bail de ce job reste au script : sans cela
# il pourrait légitimement l'exécuter avant la tentative d'altération.
kill "$WORKER_PID" 2>/dev/null || true
wait "$WORKER_PID" 2>/dev/null || true
WORKER_PID=""

NEG_ID="$("$NODE_BIN" submit --gateway "$BASE" --token "$TOKEN" \
    --pool "$POOL_ID" --kind blake3 --input "tamper" --tasks 1 \
    --name "négatif" | sed -n 's/^job soumis : //p')"
[ -n "$NEG_ID" ] || { echo "aucun job négatif soumis" >&2; exit 1; }

NEG_TASK="$(curl -fsS -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/jobs/$NEG_ID" \
    | python3 -c 'import json,sys
d=json.load(sys.stdin)
print(next(k for k,v in d["job"]["task_states"].items() if v=="published"))')"

curl -fsS -o /dev/null -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d "{\"worker\":\"$WORKER_NAME\",\"task_id\":\"$NEG_TASK\",\"ttl_seconds\":60}" \
    "$BASE/api/v1/jobs/$NEG_ID/lease"
curl -fsS -o /dev/null -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d "{\"worker\":\"$WORKER_NAME\"}" "$BASE/api/v1/jobs/$NEG_ID/ack"
curl -fsS -o /dev/null -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d '{}' "$BASE/api/v1/jobs/$NEG_ID/start"

BODY="$STATE/negative.complete.json"
CODE="$(curl -sS -o "$BODY" -w '%{http_code}' \
    -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d "{\"task_id\":\"$NEG_TASK\",\"worker\":\"$WORKER_NAME\",\"output_hex\":\"706f6c79676f6e65\",\"blake3\":\"$(printf '0%.0s' $(seq 1 64))\",\"output_len\":8}" \
    "$BASE/api/v1/jobs/$NEG_ID/complete")"
echo "complete avec empreinte fausse → HTTP $CODE"
cat "$BODY"; echo
[ "$CODE" = "400" ] || { echo "l'empreinte fausse n'a pas été refusée" >&2; exit 1; }
python3 - "$BODY" <<'PY'
import json, sys
error = json.load(open(sys.argv[1]))
assert error["error"] == "integrity_mismatch", error
assert "recalculée" in error["message"], error
print("refus nommé : integrity_mismatch /", error["message"])
PY

# Le refus d'intégrité ne doit ni réussir le job, ni modifier son état courant.
NEG_STATE="$(curl -fsS -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/jobs/$NEG_ID" \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["state"])')"
echo "état après rejet d'intégrité : $NEG_STATE"
[ "$NEG_STATE" = "running" ] || { echo "le rejet d'intégrité a modifié l'état inattendu : $NEG_STATE" >&2; exit 1; }

NEG_RESULTS="$(curl -fsS -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/jobs/$NEG_ID/results" \
    | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["results"]))')"
echo "sorties enregistrées après rejet : $NEG_RESULTS"
[ "$NEG_RESULTS" = "0" ] || { echo "une sortie refusée a été écrite" >&2; exit 1; }

# Fermer proprement la tâche négative après avoir prouvé que le résultat rejeté
# n'a produit aucun effet. Le job doit terminer en échec explicite, sans sortie.
python3 - "$NEG_TASK" "$WORKER_NAME" >"$STATE/negative.fail.request.json" <<'PY'
import json, sys
print(json.dumps({
    "task_id": sys.argv[1],
    "worker": sys.argv[2],
    "reason": "negative integrity proof: rejected output was not persisted",
}))
PY
curl -fsS -o "$STATE/negative.fail.json" \
    -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
    -d @"$STATE/negative.fail.request.json" \
    "$BASE/api/v1/jobs/$NEG_ID/fail" >/dev/null
NEG_STATE="$(curl -fsS -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/jobs/$NEG_ID" \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["job"]["state"])')"
echo "état terminal du job négatif : $NEG_STATE"
[ "$NEG_STATE" = "failed" ] || { echo "le job négatif n'a pas été clôturé en échec" >&2; exit 1; }

NEG_RESULTS="$(curl -fsS -H "Authorization: Bearer $TOKEN" "$BASE/api/v1/jobs/$NEG_ID/results" \
    | python3 -c 'import json,sys; print(len(json.load(sys.stdin)["results"]))')"
[ "$NEG_RESULTS" = "0" ] || { echo "une sortie refusée a été écrite après clôture" >&2; exit 1; }

python3 - "$STATE/jobs.json" "$NEG_ID" <<'PY'
import json, sys
state = json.load(open(sys.argv[1]))
job = state["jobs"].get(sys.argv[2])
assert job is not None, "le job négatif doit exister sur disque"
assert job["state"] == "failed", f"état terminal inattendu : {job['state']}"
assert not state.get("outputs", {}).get(sys.argv[2]), "aucune sortie ne doit être persistée"
print("jobs.json : job négatif clôturé en échec, aucune sortie enregistrée")
PY

echo
echo "--- preuve disque ---"
python3 - "$STATE/jobs.json" <<'PY'
import json, sys
state = json.load(open(sys.argv[1]))
jobs = state["jobs"]
outputs = state.get("outputs", {})
print(f"pools={len(state.get('pools', {}))} jobs={len(jobs)}")
for job_id, job in jobs.items():
    print(f"{job_id} state={job['state']} tasks={len(job['task_states'])}")
    for attempt in job.get("attempts", []):
        print(f"  tentative worker={attempt['worker']} issue={attempt['outcome']}")
    for task_id, out in outputs.get(job_id, {}).items():
        print(f"  sortie {task_id} len={out['output_len']} blake3={out['blake3']}")
PY

echo
echo "PROOF_OK — un pool, un job batch, un worker séparé, un résultat dont"
echo "l'empreinte a été recalculée par la gateway et par la CLI, et une"
echo "empreinte fausse refusée sans écriture d'état."
