# Preuve P4 — paquet, installation vierge et Compute Alpha

> **Instantané daté du 2026-11-24.** Cette preuve décrit une exécution sur Hope ; elle ne constitue ni une release publiée ni une preuve multi-hôte.

## 1. Environnement et périmètre

- Hôte : Hope, `x86_64-unknown-linux-gnu`.
- Dépôt : `/home/lvs0/Polygone-canonical`.
- Branche : `mission/portal-v1`, HEAD observé `f6d4d37`.
- Arbre de travail déjà modifié avant cette reprise ; aucun commit, merge, reset, tag ou push n'a été effectué.
- Version Cargo : `2.1.0`.
- Les cinq exécutables de l'archive proviennent de `target/debug`, pas d'un build optimisé `--release`.

## 2. Défauts corrigés

Le Portal contient désormais `web/portal/`. L'ancien validateur de l'installeur n'autorisait que `web/` et les fichiers réguliers immédiatement ou récursivement sous ce dossier, mais rejetait les entrées de type répertoire pour les sous-dossiers normaux. Le paquet construit était donc refusé.

Corrections réalisées :

- `install.sh` autorise les répertoires internes de `web/` uniquement si chaque segment satisfait la même allowlist de chemins sûrs. Les liens symboliques, liens physiques, périphériques, FIFO, chemins inattendus et fichiers racine supplémentaires restent refusés.
- `scripts/release-dry-run.sh` applique les mêmes règles, contrôle les doublons, vérifie les ressources web requises après extraction et nettoie correctement ses temporaires même lorsqu'une validation échoue.
- `scripts/test-installer.sh` ajoute une ressource imbriquée positive (`web/portal/index.html`) tout en conservant les cas négatifs (hash absent/faux, entrée supplémentaire, doublon et lien symbolique).
- `scripts/fresh-install-proof.sh` conserve son paquet dans son répertoire temporaire par défaut et ne laisse le faux `curl` actif que pour les étapes de téléchargement ; le scénario HTTP Compute utilise ensuite le vrai `curl`.
- `scripts/compute-alpha.sh` vérifie que le rejet d'intégrité ne change pas l'état du job et n'écrit aucune sortie, puis clôture explicitement le job négatif en état `failed` au lieu de laisser un bail actif.

## 3. Paquet de test

Commande exécutée :

```bash
POLYGONE_BIN_DIR="$PWD/target/debug" \
POLYGONE_DIST_DIR="/tmp/polygone-release-dry-run-20261124" \
  bash ./scripts/release-dry-run.sh
```

Résultat : code retour 0. L'archive Linux contient 38 entrées : cinq exécutables, 31 fichiers web et les deux répertoires `web/` et `web/portal/`. Les cinq binaires requis et les ressources PWA sont présents. Le SHA-256 contrôlé pour cet artefact de test est :

```text
ef73ae13911b1b3e35ec9070f017b0cec471b74e820064a3887d1d0a8a06b9be
```

Le script a ensuite modifié une copie de l'archive et confirmé que l'altération change son empreinte. Aucun upload, tag ou push n'a eu lieu.

## 4. Installation vierge et exécution depuis les binaires installés

Commande exécutée :

```bash
POLYGONE_BIN_DIR="$PWD/target/debug" \
  CARGO_TERM_COLOR=never TMPDIR=/tmp \
  bash ./scripts/fresh-install-proof.sh
```

Résultat : `PROOF_OK`, code retour 0.

Le script a :
1. généré un paquet et son manifeste dans un dossier temporaire ;
2. vérifié l'archive avec les règles de l'installeur ;
3. appelé le véritable `install.sh` avec un `HOME`, un préfixe et des répertoires de configuration/données temporaires ;
4. installé les cinq binaires, l'alias de compatibilité et les ressources web, puis généré et vérifié la configuration ;
5. refusé une archive contenant un membre racine inattendu, même avec un SHA-256 cohérent ;
6. lancé Compute Alpha depuis les exécutables installés, dans un répertoire de travail neutre.

Le répertoire temporaire complet a été supprimé par le trap de fin. Le dossier `dist/` déjà présent dans le dépôt (daté du 2026-11-19) n'a pas été utilisé ni modifié.

## 5. Résultat Compute Alpha

Le worker est un processus séparé de la gateway, mais les deux tournent sur **le même hôte physique Hope**.

- Un pool privé a été créé.
- Un job batch de quatre tâches `blake3` a terminé en `succeeded`.
- Quatre sorties de 64 octets ont été récupérées.
- La gateway a recalculé BLAKE3 sur les octets reçus ; la CLI a également vérifié les empreintes.
- Le scénario négatif a soumis une empreinte volontairement fausse : réponse HTTP `400 integrity_mismatch`.
- Immédiatement après le refus, le job est resté `running` et le nombre de sorties persistées était `0` ; le script l'a ensuite clos explicitement en `failed`, toujours avec `0` sortie.

Cette preuve établit le parcours paquet → installation → exécution locale par worker séparé → résultat vérifié. Elle ne prouve pas l'exécution d'une charge sur un deuxième ordinateur.

## 6. Portes de validation

| Contrôle | Résultat |
|---|---|
| `cargo test -p polygone-core -p polygone-gateway -j 1` | 223 tests réussis, 0 échec : core 96, gateway 127 |
| `cargo clippy -p polygone-core -p polygone-gateway --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `bash scripts/test-installer.sh` | `PASS`, y compris le sous-dossier web imbriqué et les refus fail-closed |
| `scripts/release-dry-run.sh` | `DRY RUN`, 38 membres acceptés, altération détectée |
| `scripts/fresh-install-proof.sh` | `PROOF_OK`, installation réelle en préfixe temporaire et Compute exécuté depuis les binaires installés |
| `node --check` sur les modules Portal/PWA et parse JSON du manifeste | exit 0 |
| `bash -n` sur les scripts d'installation et de preuve ; `git diff --check` | exit 0 |

La suite complète `cargo test --workspace` n'a pas été lancée pendant cette reprise ; les tests Rust ont été limités aux crates `core` et `gateway` pour contenir la charge mémoire de Hope.

## 7. Limites et prochaine porte

- `cue-sandbox` était **hors ligne** dans l'état Tailscale observé pendant cette reprise ; la preuve d'exécution sur deux hôtes physiques reste donc ouverte.
- Les tâches exercées restent bornées aux opérations prises en charge (`echo` et `blake3`) ; aucun code arbitraire n'est exécuté.
- Les limites de ressources effectives, l'isolation/sandbox du worker, le placement par capacité et le transport TLS ne sont pas démontrés par cette preuve.
- L'archive est un artefact de test assemblé depuis `target/debug`, pas une release optimisée ni publiée.
- Le dépôt reste non commité et non publié ; les autres lignées et worktrees n'ont pas été fusionnés ni supprimés.

## 8. Reprise du 2026-11-29 — artefact `2.2.0-beta.1` depuis `target/release`

Cette section complète l'instantané du 24 novembre. Les chiffres ci-dessous ont
été observés pendant la reprise, sans modifier la lignée `mission/portal-v1`
(HEAD `f6d4d37`, arbre toujours sale, aucun commit ni push).

### Écart détecté puis clos

- Le `dist/` du 19 novembre (SHA `b2d668…`) utilisait des binaires antérieurs à
  l'ajout du champ `worker` dans `FailRequest` et `TaskRequest`. Le parcours
  `fresh-install-proof.sh` échouait donc sur ``unknown field `worker` ``.
- `scripts/fresh-install-proof.sh` avait le mode `0644` : exécution directe
  refusée (`Permission non accordée`). Il est passé en `0755`, contenu inchangé.
- Le scénario négatif de `scripts/compute-alpha.sh` fermait le job avec un corps
  `{task_id, reason}` alors que le contrat exige `{task_id, worker, reason}`.
  La requête envoie maintenant `worker` ; le job négatif se clôt en `failed`
  sans sortie persistée.
- Sauvegarde complète avant édition :
  `/home/lvs0/Ops/backups/polygon-install-20261129-105736/`.

### Artefact et preuve

- `cargo build --release --workspace -j 1` : réussi en 11 min 58 s, rustc 1.98.1.
- `scripts/release-dry-run.sh` : archive de **9 358 036 octets**, SHA-256
  `50d448f919d9d0bb70d6261eeaf246009732b29c951de229a164a228e9fedc7d`,
  40 membres, 6 binaires réguliers, `web/` complet, altération détectée.
- `scripts/fresh-install-proof.sh` : **PROOF_OK**. Vrai `install.sh` dans un
  préfixe vierge, 6 binaires + alias vérifiés, configuration générée, archive
  hostile refusée, puis pool/job de 4 tâches `blake3` exécuté par les binaires
  installés : 4 sorties de 64 octets, empreintes recalculées par la gateway et
  la CLI.
- Scénario négatif : fausse empreinte → `400 integrity_mismatch`, job resté
  `running`, 0 sortie, puis clôture explicite en `failed` avec 0 sortie.
- La cible `make install-proof` rejoue désormais cette preuve.

### Portes de la reprise

| Contrôle | Résultat |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -j 1 --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test -j 1 --workspace --no-fail-fast` | 794 réussis, 0 échec |
| `node scripts/check-docs.mjs --tests 794` | documents cohérents |
| `node scripts/check-ci-honesty.mjs` | matrice honnête, 6 jobs |
| `scripts/test-installer.sh` | PASS |
| `scripts/p0-two-process.sh` | PASS |
| `POLYGONE_BIN_DIR=target/release scripts/portal-jobs-smoke.sh` | `PORTAL_JOBS_OK` |
| `bash -n` sur les scripts modifiés ; `git diff --check` | exit 0 |

### Limites inchangées

Toujours un seul hôte physique : la gateway et le worker sont deux processus,
pas deux machines. Pas de TLS, pas de sandbox OS, pas de preuve deux hôtes,
aucune publication. `~/Projects/Polygone-real` est laissé à l'autre agent actif.
