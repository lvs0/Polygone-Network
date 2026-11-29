# ADR-0002 — Lignée canonique après le reset produit

- **Statut** : ACCEPTÉE
- **Date** : 2026-11-21
- **Autorité** : `docs/POLYGONE_PRODUCT_RESET.md` §0 (autorité du code source) et §11 Phase 0
- **Étend** `docs/decisions/ADR-0001-base-canonique-et-reconciliation.md` : celui-ci tranchait la base d'une fusion ; celui-ci tranche l'arbre de travail courant après le reset produit.
- **Chemin demandé par le reset** : `docs/ADR/0001-canonical-lineage.md`. Le répertoire existant est `docs/adr/` et le numéro `0001` y est déjà pris par l'ADR d'authentification du relais ; créer un second `0001` aurait rendu les références ambiguës. Le contenu de la décision est celui demandé, sous `docs/adr/0002`.

## Contexte

Le reset produit affirme que **Polygone Real est la dernière version** et qu'un autre
exemplaire de travail existe sur la machine. Les deux affirmations ont été vérifiées
par mesure, pas par lecture de README.

Mesures exécutées le 2026-11-21 (`git rev-parse`, `git log -1`, `git remote -v`,
`git status --porcelain`, `git stash list`, `git tag`, `git worktree list`,
`find`/`wc` sur les sources) :

| Arbre | Chemin absolu | Branche / HEAD | Date du HEAD | État mesuré |
|---|---|---|---|---|
| **Polygone Real** | `/home/lvs0/Projects/Polygone-real` | `main` / `f3d09c0` | 2026-10-29 | 84 modifications non commitées, 1 stash, 4 tags, 5 branches locales, 4 worktrees déclarés, 2,1 Gio de `target/` |
| **Polygone-canonical** | `/home/lvs0/Polygone-canonical` | `mission/portal-v1` / `4366672` (`main` au même commit) | 2026-11-21 | `f3d09c0` est un **ancêtre** ; **+147 commits** ; 26 branches, 6 tags, 20 modifications non commitées, **8 membres de workspace**, 48 706 lignes de Rust dans ces membres (61 930 dans tout l'arbre, archives incluses), `web/portal/` |
| Atlas | `/home/lvs0/Polygone-Atlas` | `main-v2` / `09bbd00` ; `03-REALIGNED` = `realign/v2` / `967afdb` | 2026-11-12 | lignée séparée, déjà fusionnée par ADR-0001 ; arbre propre |
| Company (worktree) | `/home/lvs0/polygone-company/worktree-product` | `company/continuous` / `0ffef81` (worktree de `Polygone-real`) | 2026-11-12 | travail unique sur le renouvellement des baux du daemon |
| Reprise (worktree) | `/home/lvs0/polygone-resume/worktree/reprise` | `reprise/2026-10` / `654995d` (worktree de `Polygone-real`) | 2026-10-25 | travail de reprise antérieur |
| Snapshot public | `/home/lvs0/Projets/Polygone` | `main` / `eb8c346`, remote `lvs0/Polygone` | 2026-08-09 | arbre propre, 35 commits, 6 242 lignes de Rust — correspond exactement au §15 du reset |
| Squelettes | `/home/lvs0/Projects/Polygone-Network`, `/home/lvs0/Projects/Polygone-v2` | aucun dépôt Git | 2026-09 | 3 753 et 515 lignes de Rust, 0 test — squelettes de septembre |
| Prototype isolé | `/home/lvs0/Projects/Polygone` | `master` / `d53e3ee` | 2026-10-28 | 3 commits, 132 lignes de Rust (neuron/synapse/cortex) — sans rapport avec le produit |

Remotes de `Polygone-canonical` : `origin` → `/home/lvs0/Projects/Polygone-real`,
`github` → `https://github.com/lvs0/Polygone-Network.git`,
`realign` → `/home/lvs0/Polygone-Atlas/03-REALIGNED`.

## Décision

1. **Base d'intégration : la lignée `Polygone-real`**, conformément à la désignation
   du propriétaire. `~/Projects/Polygone-real` est le dépôt de référence : il n'est
   ni réécrit, ni fusionné, ni nettoyé dans cette phase.
2. **Arbre de travail par défaut : `~/Polygone-canonical`.** Ce n'est pas un arbre
   concurrent : c'est un descendant direct de `f3d09c0` (+147 commits) qui contient
   la fusion `realign/v2` d'ADR-0001, la réconciliation `github/main` d'ADR-0004 et
   le travail Portal du 2026-11-21. Choisir `Polygone-real/main` comme arbre de
   travail reviendrait à abandonner 147 commits et à rouvrir une réconciliation déjà
   tranchée.
3. Aucun arbre n'est écrasé. Les 84 modifications non commitées de `Polygone-real`
   restent en place : le snapshot du 2026-11-09 n'en avait capturé que 78, donc une
   **archive fraîche est un prérequis** avant tout nettoyage ou commit de cet arbre.
4. Les worktrees `company/continuous` et `reprise/2026-10` sont **préservés** comme
   sources de travail unique ; rien n'y est porté sans comparaison et test.
5. Le snapshot public `~/Projets/Polygone` reste une **référence historique**. Aucun
   push, aucune fusion, aucun remplacement de son contenu dans ce cycle.

## Alternatives écartées

- **Travailler directement dans `Polygone-real/main`** : 84 modifications non
  commitées, pas de fusion `realign/v2`, 147 commits de retard. Coût de reprise
  supérieur au gain.
- **Prendre `Polygone-Atlas`** : lignée distincte, déjà intégrée ; la reprendre
  dupliquerait la réconciliation.
- **Créer un nouveau clone** : dupliquerait un arbre déjà réconcilié et ferait
  perdre le lien avec les preuves du 2026-11-19/21.
- **Utiliser le snapshot public** : exclu explicitement par le reset §15.

## Conséquences

- Le travail des phases 1+ se fait dans `~/Polygone-canonical`, branche `main`
  (`4366672`) ou une branche de mission créée depuis elle.
- `Polygone-real` est en lecture seule tant qu'une archive fraîche n'a pas été
  produite et vérifiée.
- Toute publication vers `github` reste une action séparée et autorisée ; cet ADR
  n'autorise aucun push.
- Les documents de vision antérieurs sont marqués supersédés, pas supprimés
  (voir `docs/INDEX.md` et les bandeaux de `VISION.md` / `ROADMAP.md`).

## Réversibilité

Aucun historique n'est réécrit. Revenir à l'état antérieur consiste à travailler
dans `~/Projects/Polygone-real` (`git switch main`) ; les deux arbres restent
intacts, et `~/Polygone-canonical` peut être abandonné sans perte de l'historique
`f3d09c0`.
