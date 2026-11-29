# ⬡ Polygone

**La confidentialité et le calcul, sans plateforme au milieu.**

Polygone est un produit local-first : une identité sur votre machine, un transport
chiffré entre pairs, des ressources mesurées que vous choisissez de partager, et des
services qui s'exécutent sans compte cloud obligatoire.

Version **2.2.0-beta.1** · Licence **AGPL-3.0-or-later** · Pas de compte · Pas de télémétrie · Pas de jeton.

> **Bêta locale, pas release publiée.** Le paquet Linux x86_64 est construit et vérifié localement. L'exécution Compute sur un second hôte physique reste une porte ouverte ; le périmètre exact et les limites sont décrits dans [`BETA.md`](BETA.md).

---

## Ce qui existe réellement

| Service | État | Ce que cela veut dire |
|---|---|---|
| **Messages** | `live` | Envoi/réception chiffrés ML-KEM-1024 + AES-256-GCM, fragments Shamir 4-sur-7, relais aveugle, TTL. En CLI. |
| **Drive** | `live` | Transfert de fichiers fragmenté et chiffré, intégrité BLAKE3. En CLI ; pas d'upload depuis le Portal. |
| **Hide** | `live` | Proxy SOCKS5 local vers un nœud de sortie, à travers le relais. **Un saut réel**, pas un réseau multi-hop anonyme. |
| **Compute** | `live` | Pool privé : réservation CPU/RAM/GPU/stockage, tâches `echo`/`blake3`. Un `polygone-node` sur un autre hôte exécute les tâches et renvoie la sortie ; la gateway recalcule son empreinte BLAKE3 et exige le worker titulaire du bail. La signature ML-DSA-65 n'existe que pour les tâches avec exécuteur local attaché. Pas encore prouvé sur deux hôtes physiques. |
| **Polygone Portal** | `live` | Interface locale de référence : accueil, favoris, services, paramètres, réseau, activité, compute. Branchée sur les routes réelles. |
| **Petals · IA locale** | `partiel` | Inférence via Ollama local, sans cloud ni crédit. L'inférence distribuée n'est pas branchée. |
| **Serverless** | `partiel` | Spécification de quorum et découpage présents ; le dispatch réel vers des nœuds distincts n'est pas prouvé. |
| **Mesh** | `partiel` | Découverte LAN best-effort sur interfaces autorisées, en CLI. Pas de Bluetooth ni de Wi-Fi Direct. |

« Partiel » n'est pas une promesse : c'est une partie du parcours qui manque. Le détail
par service est dans le Portal (`Services`) et dans `STAGING.md`.

## Lancer le produit

Prérequis : **Linux x86_64** (plateforme de référence validée). macOS et Windows disposent
d'artefacts non signés expérimentaux, sans exécution validée sur cible.

### Depuis une release

```bash
curl --proto '=https' --tlsv1.2 -fsSL \
  https://raw.githubusercontent.com/lvs0/Polygone-Network/main/install.sh | bash
```

L'installateur vérifie une empreinte SHA256 récupérée sur la même origine HTTPS. Une
empreinte absente, ambiguë ou différente arrête l'installation. Cela détecte une
corruption ou une substitution sur le trajet, **pas** une release publiée compromise :
aucune signature détachée n'est vérifiée.

L'archive contient six binaires à la racine — `polygone`, `polygone-relay`,
`polygoned`, `polygone-gateway`, `polygone-node`, `polygone-tui` — plus `web/`,
qui peut contenir des répertoires imbriqués sûrs comme `web/portal/`. Tout membre hors allowlist,
doublon ou lien invalide l'archive entière. Contrat détaillé :
`docs/RELEASE-ARTIFACT.md`.

### Console terminal (TUI)

```bash
polygone-tui                       # gateway locale http://127.0.0.1:8088
polygone-tui --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN"
polygone-tui --once                # une frame sur stdout, sans terminal
```

La TUI lit les routes réelles (`daemon`, `resources`, `identity`, `settings`,
`usage`, `pools`, `jobs`, `events`, `network/status`) et affiche « daemon
absent » quand la gateway répond 503 — jamais un zéro inventé. Elle annule un
job non terminal (`x`, deux fois) mais ne compose pas d'entrée : la soumission
reste au Portal. Guide : `docs/TUI.md`.

### Depuis les sources

```bash
cargo build --workspace --release
./target/release/polygoned &
./target/release/polygone-gateway --site-dir ./web
```

### Compute Alpha — un pool, un worker, un résultat vérifié

Un pool privé peut exécuter un job batch sur une **autre** machine : le worker
y est un processus séparé, joint par HTTP authentifié, et la gateway recalcule
l'empreinte des octets reçus avant d'accepter un succès.

```bash
# Sur la machine du pool (gateway) : elle doit être joignable par le worker.
export POLYGONE_GATEWAY_TOKEN=$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')
POLYGONE_GATEWAY_ADDR=127.0.0.1:8088 \
POLYGONE_GATEWAY_WORKER=0 \
  polygone-gateway

# Sur la seconde machine : installer Polygone, puis uniquement le worker.
# Aucun SSH à piloter, aucun binaire à compiler.
polygone-node worker \
  --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN" --name ma-machine

# Depuis n'importe où : soumettre et récupérer.
polygone-node pool-create --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN" \
  --name alpha --owner moi
polygone-node submit --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN" \
  --pool pool_… --kind blake3 --input "bonjour" --tasks 4
polygone-node wait --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN" --job job_…
```

`wait` et `result` **recalculent** localement chaque empreinte et sortent en 1 si
une sortie ne correspond pas. Une empreinte prouve l'intégrité du transfert, pas
la correction du calcul : aucune garantie de ce type n'est annoncée.

Écoute non locale : elle n'est acceptée qu'avec `POLYGONE_GATEWAY_TOKEN` (32
caractères minimum). Il n'y a **pas** de TLS — le transport est en clair, et la
confidentialité repose sur un réseau de confiance (tailnet, LAN privé).

Deux conséquences à connaître :

- le Portal statique n'envoie pas de jeton ; avec `POLYGONE_GATEWAY_TOKEN`
défini, ses appels `/api/v1/*` reçoivent `401`. Le mode jeton sert au worker
distant et à la CLI — pour utiliser le Portal, gardez la gateway en boucle
locale sans jeton ;
- `polygone-node` est installé par le même installateur que les autres
binaires. Sur la seconde machine, installez Polygone normalement puis lancez
`polygone-node worker` ; rien n'est à compiler ni à copier à la main.

Démonstration complète en une commande : `./scripts/compute-alpha.sh`
(gateway réelle, worker dans un processus séparé, 4 tâches, empreintes
recalculées, empreinte fausse refusée ; voir
`docs/proofs/P3-COMPUTE-ALPHA-2026-11-23.md`).

Depuis une **installation fraîche** de l'artefact de release :
`./scripts/fresh-install-proof.sh` (voir
`docs/proofs/P4-INSTALL-COMPUTE-ALPHA-2026-11-24.md`).

### Ouvrir Polygone Portal

```
http://127.0.0.1:8088/portal.html
```

Le Portal est la GUI de référence. Il lit les routes de la gateway locale, n'envoie
aucune requête hors de cette origine et n'exige aucun compte. Sans daemon, les
ressources restent « non mesurées » — jamais zéro.

Guide complet : [`docs/PORTAL.md`](docs/PORTAL.md).

## Architecture

Trois couches, un seul produit visible.

1. **Socle** — identité locale, ML-KEM-1024 (FIPS 203), ML-DSA-65 (FIPS 204),
   AES-256-GCM, BLAKE3, Shamir 4-sur-7, relais, découverte et confiance entre pairs.
2. **Ressources** — CPU, RAM, GPU, stockage et réseau mesurés, plafonnés, réservés et
   restitués. Contribution **désactivée par défaut**, consentement explicite, retrait
   immédiat. Un plafond de palier n'est pas un quota OS : tant que `enforced` vaut 0,
   l'interface l'écrit.
3. **Services** — Messages, Drive, Hide, Compute, IA locale, Serverless, Gateway et SDK.

Binaires : `polygone` (CLI/TUI), `polygoned` (daemon), `polygone-gateway` (API + site +
Portal), `polygone-relay` (relais), `polygone-fabric` (laboratoire opt-in).

## Le Portal en quatre espaces

- **Accueil** — état du nœud, alertes actionnables, ressources mesurées, réservations
  actives, services, activité récente.
- **Favoris** — pages et services épinglés dans ce navigateur.
- **Services** — état, confidentialité, utilisation et limites de chaque service.
- **Paramètres** — apparence, identité publique, réseau, contribution et limites,
  confidentialité, sauvegarde, désinstallation.

Outils secondaires : **Réseau** (pairs, révocation locale, latence mesurée), **Activité**
(événements et tâches réellement observés), **Compute** (tâches et ressources).

Actions réelles du Portal : enregistrer les limites (`POST /api/v1/settings`), révoquer
un appareil (`POST /api/v1/nodes/{id}/revoke`), créer/annuler une tâche
(`POST /api/v1/tasks`). Le reste renvoie à la CLI avec la commande exacte.

## Confidentialité et sécurité

- L'identité vit dans `~/.polygone` ; les clés secrètes ne sont jamais servies par l'API.
- La gateway écoute en **loopback par défaut**. Une adresse non locale exige
  `POLYGONE_GATEWAY_TOKEN` (32 caractères minimum). Pas de TLS ni d'authentification
  de lecture : ne pas l'exposer sur Internet en l'état.
- Les écritures de limites sont bornées, atomiques, sauvegardées et refusent une origine
  étrangère (protection CSRF).
- Le relais voit l'IP source et les identifiants de routage ; il ne lit pas le contenu.
- Aucune télémétrie, aucune publicité, aucun compte cloud obligatoire.

## Limites connues

- Pas d'anonymat réseau : le relais voit l'IP source ; Hide fait un saut réel.
- Pas de RAM distante magique : Polygone déporte des tâches, il ne transforme pas la RAM
  d'un pair en RAM locale.
- Pas de stockage permanent promis ; le ledger ne conserve pas l'historique.
- Produits macOS/Windows non exécutés sur cible ; des artefacts non signés existent, un test local ne prouve pas un réseau entre deux hôtes.
- Aucun jeton `POLY`, aucune marketplace, aucune spéculation.

## Documentation

| Sujet | Document |
|---|---|
| Guide du Portal | [`docs/PORTAL.md`](docs/PORTAL.md) |
| Contrats d'API | [`docs/architecture/API-CONTRACTS.md`](docs/architecture/API-CONTRACTS.md) |
| Architecture | [`ARCHITECTURE.md`](ARCHITECTURE.md) |
| Vision d'autorité | [`VISION.md`](VISION.md) |
| État vérifié | [`STATE.md`](STATE.md) · [`ETAT-REEL.md`](ETAT-REEL.md) |
| Modèle de menace | [`docs/THREAT-MODEL-SERVICES.md`](docs/THREAT-MODEL-SERVICES.md) |
| Sécurité | [`SECURITY.md`](SECURITY.md) |
| Contribution | [`CONTRIBUTING.md`](CONTRIBUTING.md) |
| Journal des versions | [`CHANGELOG.md`](CHANGELOG.md) |

## Vérifications

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node scripts/check-docs.mjs
node scripts/check-ci-honesty.mjs
```

La suite gateway compte **104 tests mesurés, 0 échec** (2026-11-21). Les compteurs
documentaires sont re-mesurés par `scripts/check-docs.mjs` ; aucun chiffre n'est recopié
à la main dans ce README.

## Licence

AGPL-3.0-or-later. Le socle est gratuit ; aucune publicité, aucun abonnement obligatoire.
