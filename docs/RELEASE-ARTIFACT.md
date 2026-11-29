# Artefact de release — contrat vérifiable

> **Instantané daté du 2026-11-23.** Ce document décrit l'archive réellement
> produite par `scripts/release-dry-run.sh` et acceptée par `install.sh`, pas
> une intention. La publication GitHub reste une action humaine distincte.

## 1. Ce que contient l'archive

Un `tar.gz` nommé `polygone-<os>-<arch>.tar.gz`, avec quatre plateformes
admises par l'installeur : `linux-x86_64`, `linux-aarch64`, `macos-x86_64`,
`macos-aarch64`.

**Six binaires à la racine** (fichiers réguliers, jamais des liens) :

| Binaire | Rôle |
|---|---|
| `polygone` | CLI unifiée + TUI |
| `polygone-relay` | relais réseau |
| `polygoned` | daemon arrière-plan |
| `polygone-gateway` | site + API HTTP |
| `polygone-node` | worker et CLI de jobs d'un pool privé (Compute) |
| `polygone-tui` | console terminal : nœuds, pools, jobs, activité, réglages |

Plus `web/` (site, Portal, PWA), avec des fichiers réguliers et des répertoires
internes dont chaque segment respecte l'allowlist de chemins sûrs. Le sous-ensemble
minimal exigé est `web/index.html`, `web/manifest.webmanifest` et `web/sw.js` :
sans eux l'archive est refusée.

**Actualisation du 2026-11-24 :** les répertoires imbriqués tels que
`web/portal/` sont admis ; leurs fichiers restent soumis à la même allowlist.
Les liens, types spéciaux, doublons et chemins hors de `web/` restent refusés.

Aucun autre membre n'est admis. Un chemin supplémentaire, un doublon, un lien
symbolique, un lien matériel, un périphérique ou un FIFO invalident l'archive
entière — même avec un `SHA256SUMS` correct.

## 2. Ce qui vérifie quoi

| Contrôle | Où | Effet d'un écart |
|---|---|---|
| Empreinte SHA256 de l'archive | `install.sh` (`fetch_release`) | release refusée, repli sur compilation depuis les sources |
| `SHA256SUMS` absent ou mal formé | `install.sh` | refus fail-closed, aucun binaire installé |
| Ensemble des membres et allowlist | `install.sh` | archive refusée en nommant la cause |
| Types de fichiers (liens compris) | `install.sh` | archive refusée avant toute extraction |
| Binaires réguliers après extraction | `install.sh` | refus par binaire manquant |
| Mêmes règles appliquées à l'artefact produit | `scripts/release-dry-run.sh` | `FAIL`, aucun `dist/` utilisable |
| Altération détectée | `scripts/release-dry-run.sh` | `FAIL` |
| Installation puis parcours Compute | `scripts/fresh-install-proof.sh` | `FAIL` |

`scripts/test-installer.sh` couvre les cas hostiles : `SHA256SUMS` absent,
empreinte fausse, membre `unexpected`, doublon de binaire, binaire remplacé par
un lien symbolique vers `/etc/passwd`. Chacun est refusé.

## 3. Produire et vérifier localement

```bash
# 1. Construire les six binaires
cargo build --release -p polygone-client -p polygone-relay -p polygoned -p polygone-gateway -p polygone-tui

# 2. Fabriquer l'artefact et le faire valider par les règles de l'installeur
./scripts/release-dry-run.sh
# → dist/polygone-<os>-<arch>.tar.gz + dist/SHA256SUMS, aucun téléversement

# 3. Installer cet artefact dans un préfixe vierge et exécuter le parcours
./scripts/fresh-install-proof.sh
```

`release-dry-run.sh --build` compile d'abord ; sans le drapeau, il réutilise
`target/release` et échoue si un des six binaires manque.

`fresh-install-proof.sh` substitue uniquement le transport du téléchargement
(un faux `curl` sert les fichiers locaux). Le `SHA256SUMS`, l'allowlist, la
vérification de types, l'extraction et l'installation sont le code réel de
`install.sh`. La preuve mise à jour du 2026-11-24 est
`docs/proofs/P4-INSTALL-COMPUTE-ALPHA-2026-11-24.md`.

## 4. Ce que l'archive ne prouve pas

- **Aucune signature détachée.** Le `SHA256SUMS` est récupéré sur la même
  origine HTTPS que l'archive : il détecte une corruption ou une substitution
  sur le trajet, pas une release publiée compromise.
- **Aucun binaire n'est reproductible bit-à-bit.** L'archive, elle, l'est :
  `release-dry-run.sh` fige `mtime`, propriétaires et ordre des membres.
- **Rien sur l'isolation d'exécution.** `polygone-node` exécute les familles
  `echo` et `blake3`, sans shell, sans E/S, sans code arbitraire.
- **Rien sur la Porte A.** Un parcours vérifié sur une machine ne remplace pas
  deux hôtes physiques ; voir `docs/proofs/P4-INSTALL-COMPUTE-ALPHA-2026-11-24.md` §7.
- **Rien sur l'exécution macOS.** Deux DMG non signés sont produits ; la
  plateforme de référence reste Linux x86_64 et les cibles macOS ne sont pas
  exécutées ici.

## 5. Reprise vérifiée du 2026-11-29 — binaire `2.2.0-beta.1`

L'archive de référence a été reconstruite depuis `target/release` (rustc 1.98.1)
après observation d'un artefact du 19 novembre devenu incompatible avec le
contrat `worker` ajouté entre-temps. Le contrôle de version de
`release-dry-run.sh` ne suffisait pas : les binaires périmés annonçaient déjà
`2.2.0-beta.1`. C'est le parcours Compute depuis les binaires installés qui a
révélé l'écart (`unknown field 'worker'`), puis la recompilation qui l'a clos.

| Champ | Valeur |
|---|---|
| Fichier | `dist/polygone-linux-x86_64.tar.gz` |
| Taille | 9 358 036 octets |
| SHA-256 | `50d448f919d9d0bb70d6261eeaf246009732b29c951de229a164a228e9fedc7d` |
| Membres | 40, dont 6 binaires réguliers et `web/` complet |
| Ancien artefact | SHA `b2d6685359afa9fb45c840afb9d26b2e54c77411bf0388270c9847626281b6c2`, sauvegardé sous `/home/lvs0/Ops/backups/polygon-install-20261129-105736/` |
| Preuve | `make install-proof` → `PROOF_OK` : installation vierge, Compute exécuté depuis les binaires installés, fausse empreinte refusée sans écriture |

Cette archive est un artefact local vérifié, pas une release publiée. Le parcours
Compute reste sur un seul hôte physique, avec un worker en processus séparé.

## 6. Installateurs natifs — 2026-11-29

| Artefact | Vérification locale |
|---|---|
| `dist/native/polygone-windows-x86_64/polygone-2.2.0-beta.1-windows-x86_64.exe` | `84d56b03cbbd65aa8a6f0a549cdb97c0f6e465097a09d68986520fea8facade1`, 4 906 222 octets, PE32 Windows (Inno Setup) |
| `dist/native/polygone-macos-aarch64/polygone-aarch64.dmg` | `8d8c32f03ba2b9c9f23fe3b4d9338f10ed1ecb78715633743c3fac9e26508286`, 8 362 640 octets, Apple DMG v4 |
| `dist/native/polygone-macos-x86_64/polygone-x86_64.dmg` | `3fab37ec54ebe3842827b48762fa4021927b0de0fb1ed15a70fcf3100ce490c7`, 9 125 444 octets, Apple DMG v4 |

Preuve : run `native-installers` `46258857026`, run `CI` final `46259882741` vert
(canari Windows échec attendu non bloquant). Ces artefacts sont locaux, non
signés, non publiés, et aucun test d'exécution Windows/macOS n'a été fait.
