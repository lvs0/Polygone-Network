# Preuve P1 — plan de contrôle depuis deux hôtes (2026-11-21)

> **Instantané daté du 2026-11-21.** Il prouve un parcours de contrôle exécuté
> entre deux machines réelles à cette date, pas l'état courant après de
> nouveaux commits, et **pas** la porte A du reset (voir §5).

## 1. Ce qui a été exécuté

Deux hôtes distincts, deux noyaux distincts :

| Hôte | Rôle | Noyau | Cœurs | Accès |
|---|---|---|---|---|
| Hope (machine locale) | gateway + contrôleur de pool | `Linux 7.2.5-3-omarchy x86_64` | 4 | local |
| `cue-sandbox` (`100.99.15.112`) | second hôte / worker | `Linux 6.18.38+ x86_64` | 8 (23 Gio) | root via Tailscale, puis tunnel SSH inverse |

La gateway refuse volontairement une écoute publique (loopback seulement,
voir `crates/gateway/src/lib.rs`). L'accès depuis le second hôte a donc utilisé
un **tunnel SSH inverse** :

```bash
ssh -N -R 18088:127.0.0.1:18088 root@cue-sandbox
```

Ce tunnel est un moyen de transport du test, **pas** le réseau pair-à-pair de
Polygone. Aucun code produit n'a été modifié pour l'occasion.

## 2. Parcours réel

1. Gateway démarrée sur Hope (`POLYGONE_GATEWAY_ADDR=127.0.0.1:18088`), état
   persisté dans `/tmp/polygone-e2e/jobs.json`.
2. Depuis `cue-sandbox`, `GET /api/v1/pools` → **200** (`{"pools":[]}`) : la
   seconde machine atteint réellement la gateway.
3. `POST /api/v1/pools` sur Hope → pool
   `pool_3bd080473c0a2e7d073538c8074c6201fd6f1c17cfffa9ba2de8f6450fa6f175`.
4. `POST /api/v1/pools/{id}/members` avec `cue-sandbox` → membre enregistré.
5. `POST /api/v1/jobs` : job batch de 2 tâches, digest de charge `ab` × 32,
   échéance 600 s, `max_attempts: 1` →
   `job_8fe0b6721ad98afdbcd0c11a3c662b35d9918ec7203735ce16a8741927dec8b5`.
6. Depuis `cue-sandbox`, pour chaque tâche :
   `lease` → `ack` → `start` → `complete`.
   - tâche `task_aa24…00e5` : `leased` → `accepted` → `running` → job `queued`
     (1/2 tâches réussies) ;
   - tâche `task_ba3c…e5d4` : `leased` → `accepted` → `running` → job
     `succeeded` (2/2).
7. État final lu depuis **les deux** hôtes : `succeeded` de chaque côté.
8. Historique : deux tentatives, worker `cue-sandbox`, issue `succeeded`.
9. Persistance : `jobs.json` contient `pools=1`, `jobs=1`.

Sorties clés observées :

```text
cue_http=200
pool=pool_3bd08047…0fa6f175
members= ['cue-sandbox']
lease: state=leased worker=cue-sandbox lease=lease_ac40b33b2d
ack  : state=accepted
start: state=running
done : state=queued tasks=1/2
lease: state=leased worker=cue-sandbox lease=lease_aa9b2caacc
done : state=succeeded tasks=2/2
hope_view: state=succeeded
cue_view : state=succeeded
attempts: [('cue-sandbox','succeeded'), ('cue-sandbox','succeeded')]
file: pools=1 jobs=1
PROOF_OK
```

## 3. Ce que cette preuve démontre

- deux machines réelles joignent le **même** pool privé (membre explicite) ;
- une soumission faite sur Hope est **louée, acquittée, démarrée et terminée**
  depuis `cue-sandbox` ;
- la machine à états `queued → leased → accepted → running → succeeded` et le
  retour en file entre deux tâches fonctionnent sur le fil ;
- l'historique des tentatives reste séparé de l'identité logique des tâches ;
- l'état final est identique vu des deux hôtes et durable sur disque.

## 4. Ce que cette preuve ne démontre pas

- **Aucune charge n'a été exécutée** sur `cue-sandbox` : le worker du test est
  un enchaînement `curl`, pas un runner. `echo`/`blake3` ne sont pas invoqués.
- **Aucun résultat n'est transporté** : `complete` ne porte ni sortie, ni
  manifeste, ni checksum. Le contrat de sortie est validé à la soumission, pas
  vérifié à la réception.
- Aucun transfert d'artefacts, aucune isolation d'exécution, aucun worker
  daemon, aucune sélection par capacité.
- Le transport inter-hôtes est un tunnel SSH, pas le réseau Polygone.
- Un seul bail actif par job ; pas de concurrence multi-tâches.

**Porte A du reset : non franchie.** Les cases « le worker exécute le job »,
« la sortie revient et son manifeste/checksum est validé » restent ouvertes.

## 5. Reproductibilité

```bash
cd ~/Polygone-canonical
cargo build -p polygone-gateway
ssh -N -R 18088:127.0.0.1:18088 root@cue-sandbox &
POLYGONE_GATEWAY_ADDR=127.0.0.1:18088 \
POLYGONE_GATEWAY_JOBS=/tmp/polygone-e2e/jobs.json \
./target/debug/polygone-gateway --site-dir ./web &
# puis le parcours pools/jobs/lease/ack/start/complete décrit au §2
```

Le script complet utilisé est archivé hors dépôt dans
`/tmp/polygone-e2e-run.sh` (temporaire, non versionné). Les identifiants
ci-dessus sont ceux de l'exécution du 2026-11-21 ; une nouvelle exécution en
produit de nouveaux.

## 6. Portes locales au même moment

- `cargo test -p polygone-core -p polygone-gateway` : **96** + **86/3/4/14/1/5**,
  0 échec.
- `cargo clippy -p polygone-core -p polygone-gateway --all-targets -D warnings` :
  exit 0.
- `cargo fmt --all -- --check` : exit 0.
- Suite workspace complète : **non rejouée** (compilation des dépendances
  au-delà de 10 min) ; le total de 759 tests d'`ARCHITECTURE.md` est
  arithmétique, pas mesuré ce jour.
