#!/usr/bin/env bash
# fresh-install-proof.sh — le parcours Compute depuis un artefact de release.
#
# Ce que ce script prouve, dans l'ordre :
#   1. `scripts/release-dry-run.sh` produit `polygone-<os>-<arch>.tar.gz` et
#      `SHA256SUMS` sans rien publier ;
#   2. l'archive contient bien les six binaires (`polygone-node` et `polygone-tui`
#      compris) ;
#   3. `install.sh` — le vrai, celui du dépôt — accepte cette archive et
#      installe les six binaires dans un préfixe **vierge** ;
#   4. une archive contenant un membre hors allowlist est **refusée**, même
#      avec un SHA256 valide ;
#   5. depuis les binaires **installés** (jamais `target/debug`), et depuis un
#      répertoire de travail neutre, `compute-alpha.sh` exécute le parcours
#      complet : gateway, worker dans un processus séparé, quatre tâches,
#      empreintes recalculées, historique nommant le worker, empreinte fausse
#      refusée sans écriture d'état.
#
# Le seul élément substitué est le transport HTTP du téléchargement : un faux
# `curl` sert les fichiers produits localement. Tout le reste — SHA256SUMS,
# allowlist de membres, vérification de types, extraction, installation — est
# le code réel de `install.sh`.
#
# Ne publie rien, ne tague rien, ne pousse rien.
set -Eeuo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$(mktemp -d -t polygone-fresh-install.XXXXXX)"
cleanup() { rm -rf -- "$WORK"; }
trap cleanup EXIT INT TERM

# Tout le matériel d'essai vit dans WORK et disparaît au trap, jamais dans le dépôt.
DIST="${POLYGONE_PROOF_DIST_DIR:-$WORK/dist}"
PREFIX="$WORK/prefix"
NEUTRAL="$WORK/neutral"
export HOME="$WORK/home"
mkdir -p "$HOME" "$PREFIX" "$NEUTRAL"

step() { printf '\n== %s ==\n' "$*"; }
fail() { printf '\n✖ FAIL: %s\n' "$*" >&2; exit 1; }

HOST="$(rustc -vV | sed -n 's/^host: //p')"
case "$HOST" in
    x86_64-unknown-linux-gnu)  PLATFORM="linux-x86_64" ;;
    aarch64-unknown-linux-gnu) PLATFORM="linux-aarch64" ;;
    x86_64-apple-darwin)       PLATFORM="macos-x86_64" ;;
    aarch64-apple-darwin)      PLATFORM="macos-aarch64" ;;
    *) fail "hôte non supporté par install.sh : « $HOST »" ;;
esac
ASSET="polygone-$PLATFORM.tar.gz"

step "1. artefact de release (aucune publication)"
POLYGONE_DIST_DIR="$DIST" "$ROOT/scripts/release-dry-run.sh"
[[ -f "$DIST/$ASSET" ]] || fail "archive absente : $DIST/$ASSET"
[[ -f "$DIST/SHA256SUMS" ]] || fail "manifeste absent : $DIST/SHA256SUMS"

step "2. contenu de l'archive"
MEMBERS="$(tar -tzf "$DIST/$ASSET")"
for bin in polygone polygone-relay polygoned polygone-gateway polygone-node polygone-tui; do
    grep -Fxq -- "$bin" <<<"$MEMBERS" || fail "binaire absent de l'archive : $bin"
    printf '  + %s\n' "$bin"
done
grep -Fxq -- "web/index.html" <<<"$MEMBERS" || fail "web/index.html absent de l'archive"

# Transport substitué : le validateur, lui, n'est pas simulé.
mkdir -p "$WORK/fakebin"
cat > "$WORK/fakebin/curl" <<'CURL'
#!/usr/bin/env bash
set -Eeuo pipefail
out=""
url=""
while (($#)); do
  case "$1" in
    -o) out="$2"; shift 2 ;;
    --proto-redir|-H|-d) shift 2 ;;
    http*) url="$1"; shift ;;
    *) shift ;;
  esac
done
[[ -n "$out" && -n "$url" ]] || { echo "faux curl : arguments inattendus" >&2; exit 2; }
case "$url" in
  */SHA256SUMS) cp -- "$FAKE_SUMS" "$out" ;;
  */polygone-*.tar.gz) cp -- "$FAKE_ASSET" "$out" ;;
  *) echo "faux curl : URL inattendue $url" >&2; exit 22 ;;
esac
CURL
chmod 755 "$WORK/fakebin/curl"

# Conserver le PATH réel : le curl factice ne sert qu'au téléchargement de la release.
REAL_PATH="$PATH"
export FAKE_ASSET="$DIST/$ASSET"
export FAKE_SUMS="$DIST/SHA256SUMS"
export PATH="$WORK/fakebin:$REAL_PATH"

step "3. installation dans un préfixe vierge (vrai install.sh)"
export POLYGONE_INSTALL_DIR="$PREFIX/bin"
export POLYGONE_CONFIG_DIR="$PREFIX/config"
export POLYGONE_DATA_DIR="$PREFIX/data"
export POLYGONE_SHARE_DIR="$PREFIX/share/polygone"
export POLYGONE_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
[[ "$PREFIX" == *"/prefix" ]] || fail "préfixe inattendu : $PREFIX"

bash "$ROOT/install.sh" || fail "install.sh a refusé l'artefact produit"

for bin in polygone polygone-node polygone-gateway polygone-relay polygoned polygone-tui; do
    [[ -x "$PREFIX/bin/$bin" ]] || fail "binaire non installé : $PREFIX/bin/$bin"
    INSTALLED_VERSION="$("$PREFIX/bin/$bin" --version 2>&1 | head -1)" || fail "binaire installé non exécutable : $bin"
    [[ "$INSTALLED_VERSION" == "$bin $POLYGONE_VERSION" ]] || fail "version installée incorrecte : $bin annonce « $INSTALLED_VERSION », attendu « $bin $POLYGONE_VERSION »"
    printf '  installé : %s\n' "$INSTALLED_VERSION"
done
[[ -f "$PREFIX/share/polygone/web/index.html" ]] || fail "assets du Portal non installés"
# Ce chemin est exactement celui que le binaire installé résout relativement à
# lui-même (`<exe>/../share/polygone/web`) : sans lui, la gateway refuse de
# démarrer.
[[ -f "$PREFIX/bin/../share/polygone/web/index.html" ]] || fail "web introuvable depuis l'exécutable installé"
"$PREFIX/bin/polygone-node" --help >/dev/null || fail "polygone-node installé ne répond pas à --help"

step "4. garde-fou : un membre hors allowlist est toujours refusé"
mkdir -p "$WORK/badstage" "$WORK/bad"
tar -xzf "$DIST/$ASSET" -C "$WORK/badstage"
printf 'charge inattendue\n' > "$WORK/badstage/unexpected"
tar -czf "$WORK/bad/$ASSET" -C "$WORK/badstage" \
    polygone polygone-relay polygoned polygone-gateway polygone-node polygone-tui unexpected web
( cd "$WORK/bad" && sha256sum -- "$ASSET" ) > "$WORK/bad/SHA256SUMS"
(
    export POLYGONE_INSTALL_TEST=1
    export FAKE_ASSET="$WORK/bad/$ASSET"
    export FAKE_SUMS="$WORK/bad/SHA256SUMS"
    # shellcheck disable=SC1091
    source "$ROOT/install.sh"
    if fetch_release "$PLATFORM" latest >/dev/null 2>&1; then
        echo "archive avec membre inattendu acceptée" >&2
        exit 1
    fi
) || fail "le validateur a accepté une archive hors allowlist"
printf 'archive hors allowlist refusée (attendu)\n'

step "5. parcours complet depuis les binaires installés"
export FAKE_ASSET="$DIST/$ASSET"
export FAKE_SUMS="$DIST/SHA256SUMS"
# Les appels HTTP du scénario Compute doivent utiliser le vrai curl, pas le substitut
# de téléchargement utilisé par l'installateur.
export PATH="$REAL_PATH"
POLYGONE_BIN_DIR="$PREFIX/bin" \
POLYGONE_ALPHA_CWD="$NEUTRAL" \
POLYGONE_ALPHA_STATE="$WORK/state" \
POLYGONE_WORKER_NAME="worker-installe" \
    "$ROOT/scripts/compute-alpha.sh" || fail "le parcours Compute a échoué depuis l'installation"

step "FRESH INSTALL PROOF"
printf 'artefact      : %s\n' "$DIST/$ASSET"
printf 'installation  : %s\n' "$PREFIX"
printf 'binaires      : 6, dont polygone-node et polygone-tui\n'
printf 'exécution     : binaires installés, répertoire de travail neutre\n'
printf 'PROOF_OK — artefact de release installé et parcours Compute complet vérifié.\n'
