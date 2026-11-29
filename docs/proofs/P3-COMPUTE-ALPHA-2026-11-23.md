# Preuve P3 — Compute Alpha : un job exécuté par un worker séparé, résultat vérifié

> **Instantané daté du 2026-11-23.** Il décrit ce qui a été exécuté ce jour-là,
> pas une garantie permanente. Les identifiants ci-dessous sont ceux de
> l'exécution ; une nouvelle exécution en produit de nouveaux.

## 1. Ce qui manquait avant cette preuve

`P1` prouvait le plan de contrôle depuis deux hôtes : bail, acquittement,
démarrage, terminaison. Mais **aucune charge n'y était exécutée** et **aucune
sortie n'était transportée**. `P2` prouvait l'exécution, mais par un worker
vivant dans le processus de la gateway, sur une seule machine.

Le trou produit restait donc double :

1. `POST /api/v1/jobs/{id}/complete` n'acceptait que `task_id` : un worker
   distant n'avait aucun moyen de rendre un résultat ;
2. la gateway n'écoutait qu'en boucle locale, sans authentification : un autre
   hôte ne pouvait la joindre sans tunnel SSH manuel.

## 2. Ce qui a été livré

| Élément | Fichier | Rôle |
|---|---|---|
| `complete` avec sortie | `crates/gateway/src/jobs.rs` | la sortie voyage avec la transition ; BLAKE3 **recalculé** sur les octets reçus, refus `400 integrity_mismatch` sinon |
| Client HTTP + jeton | `crates/gateway/src/http_client.rs` | joint une gateway distante, refuse `https://` explicitement, réponse tronquée = erreur |
| Worker distant | `crates/gateway/src/remote.rs` | bail → ack → start → exécution locale → `complete` avec empreinte, ou `fail` motivé |
| CLI produit | `crates/gateway/src/bin/polygone-node.rs` | `worker`, `pool-create`, `pool-list`, `pool-add-member`, `submit`, `status`, `wait`, `result` |
| Jeton d'API | `crates/gateway/src/lib.rs`, `routes.rs` | `/api/v1/*` exige `Bearer` quand `POLYGONE_GATEWAY_TOKEN` est défini ; comparaison à longueur constante |
| Écoute non locale | `crates/gateway/src/lib.rs` | acceptée **seulement** avec un jeton de 32 caractères minimum |
| Démonstration | `scripts/compute-alpha.sh` | une commande : gateway, worker séparé, 4 tâches, empreintes recalculées |

## 3. Exécution réelle — boucle locale

```
$ ./scripts/compute-alpha.sh
gateway : 127.0.0.1:18088
worker  : worker-local (processus séparé)
gateway prête (PID 2093343)
worker démarré (PID 2093369)

pool : pool_52909ea34899a1812e805e12d42f91990ebc8b70cc4f0aa9d658549112db1f93
membre « worker-local » enregistré dans pool_52909ea3…db1f93 (1 membre(s))

job job_36f0bca917ee3a37a87adc9e7ab8c1a291e706509248bd4c6755984100c13354
  état  : succeeded
  tâche task_01db183d…6712 : succeeded
  tâche task_87239604…7116 : succeeded
  tâche task_a144accb…393a : succeeded
  tâche task_bf4b39c3…5128 : succeeded
  tentatives : 4
sorties : 4
  task_01db183d…6712  64 octets  blake3 48b1447425010493b2e44072452fb629926b4fd4672d6c5df55a42c2aaa6898c  intégrité vérifiée
  task_87239604…7116  64 octets  blake3 48b1447425010493b2e44072452fb629926b4fd4672d6c5df55a42c2aaa6898c  intégrité vérifiée
  task_a144accb…393a  64 octets  blake3 48b1447425010493b2e44072452fb629926b4fd4672d6c5df55a42c2aaa6898c  intégrité vérifiée
  task_bf4b39c3…5128  64 octets  blake3 48b1447425010493b2e44072452fb629926b4fd4672d6c5df55a42c2aaa6898c  intégrité vérifiée
OK — 4 sortie(s), empreintes recalculées localement.

--- preuve disque ---
pools=1 jobs=1
job_36f0bca9…3354 state=succeeded tasks=4
  tentative worker=worker-local issue=succeeded   (×4)
  sortie … len=64 blake3=48b14474…898c            (×4)

PROOF_OK
```

Le worker local de la gateway était désactivé (`POLYGONE_GATEWAY_WORKER=0`) :
ces quatre tâches ont donc été exécutées par le processus `polygone-node`, pas
par la gateway. `blake3` de `"polygone"` vaut bien
`48b1447425010493b2e44072452fb629926b4fd4672d6c5df55a42c2aaa6898c` : la sortie
n'est pas un marqueur, c'est l'empreinte recalculée deux fois indépendamment
(par la gateway à la réception, par la CLI à la lecture).

## 4. Exécution réelle — interface non locale

Le même script, lié à l'adresse tailnet de la machine, avec jeton obligatoire :

```
$ POLYGONE_GATEWAY_ADDR=100.65.62.54:18089 ./scripts/compute-alpha.sh
gateway : 100.65.62.54:18089
gateway prête (PID 2101417)
job job_1d8c4d0526634739890307fa573a2173f6f1579f3840a2df355c1d8f11ab7414
  état : succeeded — 4 tâches
OK — 4 sortie(s), empreintes recalculées localement.
PROOF_OK
```

Cela prouve le chemin **authentifié sur une interface réelle** (bind non local
accepté parce qu'un jeton existe, requêtes refusées sans jeton). Cela ne prouve
pas encore un second hôte physique — voir §5.

## 5. Porte A — état exact

| Case de la Porte A | État | Preuve |
|---|---|---|
| Deux machines rejoignent un pool | **plan de contrôle démontré**, exécution non | `P1` (deux hôtes), §3 ici (transport authentifié) |
| Un job soumis sur une machine s'exécute sur l'autre | **non démontré sur deux hôtes physiques** | §3 : worker dans un processus séparé, même machine |
| La sortie revient et est validée | **démontré** | §3, 4 sorties, empreintes recalculées |
| Les limites du worker sont appliquées | **non démontré** | seul `max_output_bytes` du contrat est appliqué |
| Redémarrage / interruption ne perdent pas le job | **non démontré** | — |
| Chaque échec a un état et une raison visibles | **partiel** | `fail` motivé + `last_error` ; pas de test d'interruption |
| Test répétable depuis une installation propre | **démontré** | `./scripts/compute-alpha.sh` |

**Blocage du second hôte** : `cue-sandbox` est en ligne sur le tailnet
(`100.99.15.112`) et seul le port 22 y répond. Tailscale SSH y exige une
vérification interactive (`# Tailscale SSH requires an additional check`,
URL `login.tailscale.com/...`) qui ne peut pas être satisfaite depuis une
session non interactive. **Aucun contournement n'a été tenté.** Une fois cette
vérification approuvée, la preuve à deux hôtes demande deux commandes :

```bash
# sur Hope
POLYGONE_GATEWAY_ADDR=100.65.62.54:8088 POLYGONE_GATEWAY_TOKEN=… \
POLYGONE_GATEWAY_WORKER=0 ./target/debug/polygone-gateway --site-dir ./web

# sur cue-sandbox (binaire copié par le canal d'accès habituel, pas par Polygone)
./polygone-node worker --gateway http://100.65.62.54:8088 --token … --name cue-sandbox
```

puis `submit` + `wait` depuis Hope : la sortie doit nommer `cue-sandbox` dans
l'historique des tentatives.

## 6. Portes exécutées

| Commande | Résultat |
|---|---|
| `cargo fmt --all` | RC=0 |
| `cargo clippy -p polygone-gateway --all-targets -- -D warnings` | RC=0 |
| `cargo test -p polygone-gateway -j 2` | **127 tests, 0 échec** (lib 94, main 3, jobs_api 4, jobs_worker 2, local_api 14, remote_compute 1, remote_worker 4, serve 5) |
| `./scripts/compute-alpha.sh` | RC=0, `PROOF_OK` |
| `POLYGONE_GATEWAY_ADDR=100.65.62.54:18089 ./scripts/compute-alpha.sh` | RC=0, `PROOF_OK` |

## 7. Limites assumées

- Une tâche à la fois par job (un seul bail actif dans le modèle `core`).
- Familles exécutées : `echo`, `blake3`. Pas de shell, pas de code arbitraire,
  pas d'E/S : ce n'est **pas** un sandbox d'exécution.
- Sorties transportées en hexadécimal, bornées par `max_output_bytes`.
- Pas de TLS : le transport est en clair sur un réseau de confiance.
- Pas de sélection de worker par capacité ni par charge.
- Un checksum ne prouve pas la correction du calcul.
- Aucune exécution n'a été observée sur un second hôte physique (§5).
