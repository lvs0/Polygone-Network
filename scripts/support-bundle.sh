#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
OUT_DIR="${POLYGONE_SUPPORT_DIR:-$HOME/polygone-support}"
OUT="$OUT_DIR/polygone-support-$STAMP"
BASE="${POLYGONE_SUPPORT_GATEWAY:-http://127.0.0.1:8088}"

mkdir -p "$OUT"
TMP="$(mktemp -d -t polygone-support.XXXXXX)"
cleanup() {
  rm -r -- "$TMP" 2>/dev/null || true
}
trap cleanup EXIT

redact() {
  sed -E \
    -e 's/(Authorization: Bearer )[^[:space:]]+/\1<redacted>/Ig' \
    -e 's/(POLYGONE_[A-Z_]*TOKEN[[:space:]]*=[[:space:]]*)[^[:space:]]+/\1<redacted>/g' \
    -e 's/("(token|secret|password|api_key|apikey)"[[:space:]]*:[[:space:]]*)"[^"]*"/\1"<redacted>"/Ig'
}

section() {
  printf '\n## %s\n' "$1" >>"$TMP/report.txt"
}

printf '# Polygone — bundle de support\n\nGénéré : %s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" >"$TMP/report.txt"

section Environnement
uname -a >>"$TMP/report.txt"
printf 'cargo : %s\n' "$(command -v cargo >/dev/null && cargo --version 2>/dev/null || printf absent)" >>"$TMP/report.txt"
printf 'node  : %s\n' "$(command -v node >/dev/null && node --version 2>/dev/null || printf absent)" >>"$TMP/report.txt"
printf 'python: %s\n' "$(command -v python3 >/dev/null && python3 --version 2>/dev/null || printf absent)" >>"$TMP/report.txt"

section Dépôt
printf 'chemin : %s\n' "$ROOT" >>"$TMP/report.txt"
printf 'HEAD   : %s\n' "$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || printf inconnu)" >>"$TMP/report.txt"
printf 'branche: %s\n' "$(git -C "$ROOT" branch --show-current 2>/dev/null || printf inconnue)" >>"$TMP/report.txt"
printf 'état   : %s\n' "$(git -C "$ROOT" status --porcelain 2>/dev/null | wc -l) fichier(s) modifié(s) ou non suivi(s)" >>"$TMP/report.txt"
git -C "$ROOT" status --short 2>/dev/null | redact >>"$TMP/report.txt"
git -C "$ROOT" diff --stat 2>/dev/null | redact >>"$TMP/report.txt"

section Ressources
printf 'cpu : %s\n' "$(nproc 2>/dev/null || printf inconnu)" >>"$TMP/report.txt"
grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo 2>/dev/null >>"$TMP/report.txt" || true
df -h "$ROOT" "$HOME" 2>/dev/null >>"$TMP/report.txt" || true

section Binaires
for name in polygone polygone-gateway polygone-node polygoned polygone-tui; do
  for dir in "$ROOT/target/debug" "$ROOT/target/release"; do
    if [[ -x "$dir/$name" ]]; then
      printf '%s %s\n' "$dir/$name" "$("$dir/$name" --version 2>/dev/null || printf 'version inconnue')" >>"$TMP/report.txt"
    fi
  done
done

section Gateway
if command -v curl >/dev/null; then
  if curl -fsS --max-time 3 "$BASE/api/v1/diagnostics" -o "$TMP/diagnostics.json" 2>/dev/null; then
    redact <"$TMP/diagnostics.json" >>"$TMP/report.txt"
    redact <"$TMP/diagnostics.json" >"$OUT/diagnostics.json"
  else
    printf 'diagnostics : gateway injoignable sur %s\n' "$BASE" >>"$TMP/report.txt"
  fi
else
  printf 'diagnostics : curl absent\n' >>"$TMP/report.txt"
fi

section Jobs
JOBS="${POLYGONE_GATEWAY_JOBS:-$HOME/.polygone/jobs.json}"
if [[ -r "$JOBS" ]]; then
  python3 - "$JOBS" >>"$TMP/report.txt" <<'PY'
import collections
import json
import sys

try:
    data = json.load(open(sys.argv[1], encoding="utf-8"))
except Exception as error:
    print(f"instantané illisible : {type(error).__name__}")
else:
    jobs = data.get("jobs", {}) if isinstance(data, dict) else {}
    states = collections.Counter(job.get("state", "inconnu") for job in jobs.values())
    print(f"instantané : {sys.argv[1]}")
    print(f"jobs conservés : {len(jobs)}")
    for state, count in sorted(states.items()):
        print(f"  {state}: {count}")
PY
else
  printf 'instantané : absent (%s)\n' "$JOBS" >>"$TMP/report.txt"
fi

section Journaux
for log in ${POLYGONE_SUPPORT_LOG:-}; do
  if [[ -r "$log" ]]; then
    printf '--- %s ---\n' "$log" >>"$TMP/report.txt"
    tail -n 200 "$log" | redact >>"$TMP/report.txt"
  fi
done

section Secrets
for candidate in "$ROOT/.env" "$ROOT/auth.json" "$HOME/.polygone/token"; do
  if [[ -e "$candidate" ]]; then
    printf '%s : présent, NON copié dans le bundle\n' "$candidate" >>"$TMP/report.txt"
  fi
done

cp "$TMP/report.txt" "$OUT/report.txt"
tar -czf "$OUT.tar.gz" -C "$OUT_DIR" "$(basename "$OUT")"
printf 'Bundle de support : %s\n' "$OUT"
printf 'Archive           : %s.tar.gz\n' "$OUT"
