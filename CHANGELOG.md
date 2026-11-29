# CHANGELOG — Polygone

## [Unreleased] — 2026-11-29 — Artefact installable 2.2.0-beta.1

### Livraison
- L'archive `dist/polygone-linux-x86_64.tar.gz` est régénérée depuis les binaires
  `target/release` reconstruits : 6 binaires, `web/` complet, 40 membres,
  SHA-256 `50d448f919d9d0bb70d6261eeaf246009732b29c951de229a164a228e9fedc7d`.
  L'ancien artefact du 19 novembre reste sauvegardé sous `~/Ops/backups/`.
- `scripts/fresh-install-proof.sh` est exécutable et prouve le parcours complet
  artefact → `install.sh` dans un préfixe vierge → pool/job Compute avec worker
  séparé → empreintes recalculées → fausse empreinte refusée sans écriture.
- `scripts/compute-alpha.sh` clôt le job négatif avec le `worker` exigé par le
  contrat `FailRequest`; sans ce champ, la preuve s'arrêtait sur un HTTP 400.
- Nouvelle cible `make install-proof` pour rejouer cette preuve sans publication.
- Installateurs natifs non signés produits par le run `46258857026` : `.exe` Windows
  `84d56b03cbbd65aa8a6f0a549cdb97c0f6e465097a09d68986520fea8facade1`, DMG aarch64
  `8d8c32f03ba2b9c9f23fe3b4d9338f10ed1ecb78715633743c3fac9e26508286`, DMG x86_64
  `3fab37ec54ebe3842827b48762fa4021927b0de0fb1ed15a70fcf3100ce490c7`.

### Vérification
- Workspace : 794 tests réussis, Clippy strict et fmt à zéro ; cohérence des
  documents, matrice CI, installateur, relais deux processus et Portal Compute
  réellement vérifiés. CI finale run `46259882741` verte, canari Windows échec
  attendu non bloquant. Aucune release ni étiquette ; branche `mission/portal-v1`
  poussée sur `github`.

## [Unreleased] — 2026-11-24 — Polygone TUI : console terminal réelle

### Produit
- **`polygone-tui`** : console terminal des nœuds, pools, jobs, événements et
  réglages, branchée sur les neuf routes réelles de la gateway. Un daemon absent
  (503) est nommé avec son code et son détail, jamais rendu comme zéro ; les
  résultats d'un job se lisent à la demande et un job non terminal s'annule en
  deux presses. Mode `--once [--screen]` pour les environnements sans terminal.
- Le binaire est intégré à l'installateur et à l'archive de release (six
  binaires), documenté dans `docs/TUI.md` et prouvé par `scripts/tui-smoke.sh`.

## [Unreleased] — 2026-11-24 — Portal Compute : pools et jobs réels

### Produit
- **Portal Compute** : créer un pool privé, ajouter un membre, soumettre un job
  batch (`echo`/`blake3`), lire son état et ses tâches, consulter les résultats
  réellement stockés et annuler un job non terminal — depuis les routes réelles
  `/api/v1/pools` et `/api/v1/jobs`. Aucune donnée simulée, aucun pourcentage
  inventé.

### API
- `POST /api/v1/jobs` : `workload_digest` devient facultatif. Absent, il est
  dérivé par BLAKE3 des octets d'entrée ; fourni, il reste validé (64 hex).
  Contrat mis à jour dans `API-CONTRACTS.md` §2.7.

## [Unreleased] — 2026-11-21 — Polygone Portal et réglages bornés

### Produit
- **Polygone Portal** (`web/portal.html`, `web/portal/*`) : interface locale de
  référence avec quatre espaces (Accueil, Favoris, Services, Paramètres) et trois
  outils (Réseau, Activité, Compute). Branchée sur les routes réelles de la
  gateway, FR/EN, thèmes clair/sombre/système, responsive, clavier, lecteur
  d'écran, PWA. Aucune valeur inventée : une donnée absente s'écrit « — ».
- **Site public** (`web/index.html`) réécrit : états réels des services, limites
  assumées, installation Linux x86_64, accès au Portal. `web/landing.html`
  redirige vers la page canonique ; `web/offline.html` nomme l'absence de gateway.
- **PWA** : manifeste `start_url=./portal.html#/home`, coque `polygone-v5`,
  API jamais mise en cache, page hors-ligne honnête.

### API
- **`POST /api/v1/settings`** : écriture bornée du palier et des quatre plafonds.
  Champs inconnus refusés, plafonds fournis ensemble (`0..=100`), origine locale
  exigée (CSRF), écriture atomique `0600`, sauvegarde `daemon.toml.bak`,
  événement `settings_updated`. 7 tests ajoutés.
- Les en-têtes HTTP sont conservés dans `HttpRequest` (`header()`, insensible à
  la casse) ; aucune autre route ne change de comportement.

### Documentation
- `docs/PORTAL.md` : guide utilisateur, actions réelles, parcours restés en CLI,
  dépannage et limites.
- `README.md`, `ARCHITECTURE.md`, `STATE.md`, `docs/INDEX.md` et
  `docs/architecture/API-CONTRACTS.md` alignés sur le code livré.

### Vérifications
- Gateway : **104 tests, 0 échec** ; `cargo fmt --check` et Clippy strict RC=0.
- `node --check` sur les six modules JavaScript du Portal ; manifeste JSON valide.
- Limite : suite workspace complète non terminée dans la session (compilation des
  dépendances de test au-delà de 10 minutes) ; aucun second hôte physique.

## [Unreleased] — 2026-11-09 — Premier réseau authentifié (P0)

### Relais — handshake versionné et borné
- `AUTH_INIT` porte désormais une version de protocole explicite (`v1`).
  Une version inconnue est refusée par `AUTH_DENIED unsupported_version`,
  jamais interprétée au mieux : une évolution incompatible ne peut pas être
  confondue avec un message valide.
- Le client borne le handshake (10 s) et échoue avec une erreur nommant
  l'adresse et la durée au lieu de rester suspendu sur un relais muet.
- Reprise après coupure brutale vérifiée : le slot de routage est libéré et
  une nouvelle connexion de la même identité est acceptée, puis une troisième
  est refusée tant que la seconde vit.

### Preuves réseau
- `scripts/p0-two-process.sh` : relais + deux pairs, trois processus OS réels,
  identités distinctes, livraison authentifiée, rejet d'un `HELLO` non prouvé.
  Exécuté par la CI.
- `scripts/p0-two-host.sh` : deux hôtes L3 distincts (namespaces réseau + veth,
  sous-réseaux séparés, aucun loopback), relais sur un troisième. À lancer avec
  `sudo` ; non exécuté par la CI.

### Documentation et décisions
- `docs/PROTOCOL-RELAY-AUTH.md` : protocole réel, chaque propriété reliée au
  test qui la prouve, limites déclarées.
- `docs/P0-DEUX-MACHINES.md` : procédure de validation physique et tableau de
  preuve à remplir — non exécutée, une seule machine disponible.
- `docs/adr/0001-authentification-du-relais.md` : décision consignée.
- Déclaration corrigée : le relais **voit** les `node_id` de routage ; l'en-tête
  affirmait le contraire. `polygone id` ne dérive plus de la clé KEM.
- Cible `[[bench]] inference_bench` retirée : elle pointait un fichier absent
  et faisait échouer `cargo fmt --all` et `clippy --all-targets`.

## [Unreleased] — 2026-11-02 — IPC du daemon et retraits de bail vérifiables

### Gateway — appairage MVP
- Jetons d'appairage porteurs portés à 256 bits, expirés après cinq minutes ;
  file pendante plafonnée à 4 096 jetons et nettoyée lors des nouvelles demandes.
- `pair_accept` exige le token initial, le consomme atomiquement et refuse
  l'expiration, les tokens inconnus ou tout rejeu, y compris concurrent.
- `pair_qr` refuse et purge les tokens expirés ; le deep link n'est exposé que
  tant que le token reste valide. Cela ne fournit pas encore la preuve signée
  de possession de clé ni l'authentification mutuelle des deux appareils.

- Le Gateway est maintenant distribué lui aussi : quatrième binaire `polygone-gateway`
  et bundle complet `web/` (PWA, service worker, écrans et styles). Le Gateway
  retrouve ses ressources depuis le chemin d'installation, même lancé ailleurs.
- Le Gateway refuse les binds non-loopback jusqu'à livraison TLS + authentification
  mutuelle. `scripts/gateway-smoke.sh` vérifie le bundle installé, la page, l'API
  de statut et le refus d'une écoute publique.
### Distribution et installateur
- Les releases vérifient désormais `SHA256SUMS` avant extraction ; absence,
  empreinte incorrecte, chemins inattendus et liens symboliques font échouer
  la voie binaire et déclenchent le build source.
- L'archive ne contient que les trois vrais binaires Cargo (`polygone`,
  `polygone-relay`, `polygoned`) ; `polygone-client` est créé comme alias
  de compatibilité vers `polygone`, et le relay est vérifié à l'installation.
- Le Rust minimum de l'installateur passe à 1.85, requis pour que Cargo lise
  les manifests du workspace qui contiennent l'édition 2024. Les binaires
  précompilés sont essayés avant l'installation de Rust.
- Les fonctions de fetch/build ne mélangent plus les logs et le chemin retourné,
  les répertoires temporaires survivent jusqu'à la copie puis sont supprimés,
  et le build source respecte le tag `vX.Y.Z`.
- `polygoned --gen-config --config <path>` écrit désormais au chemin explicite.
- `scripts/test-installer.sh` couvre checksums absents/invalides, archive
  malformée, alias, build source et nettoyage temporaire.
- Le workflow crée la release une seule fois avant les quatre jobs d'upload
  parallèles, évitant une course sur la création de la release.
- Le job `SHA256SUMS` télécharge maintenant les assets avec `gh release download`
  (l'input `download_assets` n'existe pas dans softprops/action-gh-release v2),
  puis publie le manifeste sur le tag courant avec les permissions nécessaires.
- La CI épingle checkout/toolchain, réduit le token à `contents: read`, vérifie
  tous les scripts shell et exécute le smoke de l'installateur hors ligne.

### Compute, mesh et relay — durcissement
- L'historique de réputation utilise désormais un score sans débordement,
  borne/valide les entrées chargées et sauvegarde par renommage atomique en
  mode 0600. Les tests utilisent des chemins temporaires, jamais le HOME réel.
- Les empreintes TOFU visibles utilisent maintenant BLAKE3-256 complet (256 bits)
  calculé sur les octets ML-DSA décodés, au lieu des seuls 64 premiers bits.
- Les grants compute signés avec `ok=false` sont traités comme des échecs ; la
  CLI retourne un code non nul et la réputation enregistre le résultat réel.
- Une commande sandboxée qui sort avec un code non nul renvoie une erreur avec
  le code et stderr, au lieu de fournir une sortie de réussite.
- Les caches anti-rejeu compute et messages expirent leurs marqueurs avant la
  vérification de capacité et refusent les nouvelles sessions quand ils sont
  pleins : aucun marqueur encore valide n'est évincé. Le cache de messages est
  indexé par expéditeur + session et plafonné à 16 384 entrées.
- Le récepteur purge ses sessions expirées avant d'appliquer le plafond de 1 024 ;
  un cache plein d'anciennes sessions ne bloque donc plus définitivement le nœud.
- Les clés de session wire sont bornées, l'ancrage TOFU et l'historique de
  réputation sont plafonnés à 4 096 pairs sans évincer une confiance existante.
- La découverte LAN rejette les annonces mal formées, les identifiants invalides,
  les endpoints relay incorrects et les paquets hors du port mesh. Les annonces
  périodiques sont espacées de 5 s et la RAM annoncée tient compte des limites
  `memory.max` cgroup v2 de tous les ancêtres (pas seulement de la RAM hôte).
- Le relay borne aussi l'écriture vers les pairs lents à dix secondes puis
  ferme la route bloquée, pour ne pas retenir un mutex d'écriture indéfiniment.
- Le relay réserve les slots de connexion par CAS atomique, impose un délai de
  handshake HELLO, borne les identifiants, lit les lignes par blocs, applique
  un recul sur erreurs d'acceptation et libère le slot sur tous les chemins
  de sortie (y compris limite de débit et erreur I/O).
- Le client et le relay bornent chaque trame reçue à 64 Kio et abandonnent une
  trame partielle qui ne se termine pas sous cinq secondes, sans fermer les
  connexions simplement inactives. Le client applique aussi une échéance absolue
  aux attentes de grants compute/hide et refuse localement
  les enveloppes sortantes dépassant la limite du protocole. Les huit trames
  d'un envoi sont pré-encodées avant connexion : aucun KEM orphelin n'est envoyé
  si un fragment de fichier dépasse la limite.
- Le relay utilise un verrou d'écriture par pair plutôt que de garder un verrou
  de shard pendant l'I/O ; le nettoyage compare l'identité de connexion pour
  qu'un ancien handler ne puisse pas supprimer la route d'un pair reconnecté.
- `scripts/compute-smoke.sh` exerce un aller-retour réel relay/prêteur/emprunteur,
  avec une tâche réussie, une tâche en échec, les deux réputations et TOFU.
- `scripts/mesh-smoke.sh` teste l'annonce UDP, le PING de découverte et la
  redécouverte du nœud sur le LAN avec un HOME temporaire.
- La RAM annoncée par le mesh est le minimum entre `MemAvailable` et la marge
  restante des limites cgroup v2 finies (leaf + ancêtres). L'annonce périodique
  est espacée de cinq secondes, sans retarder les réponses aux PING.

### Ajouté
- **IPC Unix activé dans le binaire `polygoned`** : le serveur v1 est maintenant
  réellement démarré hors `--dry-run`, publie le même état que `runtime::run_tick`,
  utilise un socket propriétaire (`0600`) et nettoie ce socket à l'arrêt propre.
- **`polygone node servir` / `polygone node status`** : le client obtient un bail
  avant d'ouvrir le port TCP, sert le magasin de blocs, écrit un état local,
  surveille la connexion au daemon et rend le bail à l'arrêt.
- **`polygone node servir --isoler` (Linux)** : relance le consommateur dans un
  scope systemd utilisateur sous `app.slice`, impose `MemoryMax` et `CPUQuota`,
  puis vérifie les fichiers cgroup v2 effectifs avant le bind et le bail. Test
  réel : 256 Mio et 100 % CPU, scope supprimé après SIGINT, groupe de session
  resté sans plafond (`memory.max=max`, `cpu.max=max 100000`).
- **Persistance isolée en tests** : le serveur IPC accepte un chemin de ledger
  explicite, sans mutation de variables d'environnement globales entre tests.
- **Allocation initiale bornée** : `GlowUpEngine::new` limite son état de départ
  à la mémoire mesurée et au plafond du palier/configuration personnalisée.

### Corrigé
- **Hystérésis de retrait RAM** : la tendance de l'allocation lissée ne pouvait
  jamais déclencher un premier retrait (l'historique restait plat). Le moteur
  compte maintenant les cycles consécutifs de pression, puis maintient le signal
  `shrinking` durant toute la contraction progressive.
- **Pas de nouveaux baux pendant un retrait** : `alloc_request` reçoit
  `policy_shrinking` tant que le daemon ramène l'allocation vers sa cible.
- **Gateway et tests d'intégration** : `Gateway::serve` accepte un listener déjà
  lié ; les tests ne libèrent plus puis ne reprennent plus le même port éphémère,
  ce qui supprimait une course intermittente.

### Limites inchangées
- Le bail reste une licence ; le consommateur reste auto-limité sans `--isoler`.
  Sous Linux, le mode explicite `--isoler` ajoute les limites OS cgroup v2 vérifiées.
- `UserActivity` reste `Unknown` sur Linux/macOS faute de source de vérité fiable.
- Windows n'est pas validé ; le test de processus réel a été exécuté sur Linux.

### Vérification
- `cargo test --workspace` : **333 tests réussis** ; daemon : 95 tests.
- Tests de processus réels : status, alloc, release, permissions du socket,
  nettoyage SIGINT, service de blocs et retrait piloté de bout en bout.
- `cargo fmt --all -- --check`, `cargo test --workspace`, `cargo clippy --workspace
  --all-targets -- -D warnings` et `git diff --check` : voir la dernière sortie de
  vérification avant toute intégration Git.

---

## [2.1.0-dev] — 2026-10-30 — Platform, serverless, planner Petals, circuit Hide

### Ajouté
- **`crates/serverless`** — nouveau crate `polygone-serverless` : split Shamir 4-of-7 réel de la charge utile (transit), reconstitution vérifiée par hash BLAKE3, quorum de `threshold` nœuds **distincts** sur le hash de sortie, verdicts explicites `Agreed` / `Disagreement` / `Insufficient`. Chaque `NodeOutcome` porte un reçu ML-DSA-65 optionnel, mais `tally` ne le vérifie pas : la vérification reste à la charge de l'appelant. La commande `polygone serverless` s'y branche. Le dispatch sur le relay n'est pas fait.
- **`docs/SERVERLESS-SPEC.md`** — sémantique du quorum, raison pour laquelle Shamir ne s'applique pas au calcul, modes d'échec, non-objectifs.
- **Platform** — la gateway sert réellement le site `web/` (MIME, index, refus des chemins hors racine), répond 404/405/OPTIONS au lieu de 200 partout, expose `/api/v1/services` et garde les endpoints d'appairage.
- **PWA** — `web/manifest.webmanifest`, `web/sw.js` (coquille en cache, API jamais mise en cache, repli hors-ligne), `web/pwa.js` (bouton d'installation sur `beforeinstallprompt` seulement), `web/offline.html`, `web/icon.svg`.
- **Petals distribué (planner)** — `crates/petals/src/pipeline.rs` : affectation de plages de couches contiguës à des pairs, sans doublon, couvrant le modèle exactement, avec débit estimé et refus explicites. Aucun transfert de poids.
- **Hide** — type de circuit (1 à 3 sauts, sans doublon) et cible SOCKS5 conservée sous forme de nom : la résolution DNS appartient à l'exit node, pas au client.

### Corrigé
- **La gateway ne ment plus sur l'état du réseau** : `latency_ms_median` est calculée à partir des latences mesurées et vaut `null` sans mesure (au lieu de `42` en dur) ; `active` compte les nœuds vus dans les 5 dernières minutes au lieu de la taille de la table.
- **README** — le tableau « ce que ça ne fait pas » ne prétend plus qu'il n'y a pas d'interface web, et l'état ne recopie plus un nombre de tests qui change à chaque commit.

### Vérification
- `cargo test --workspace` — voir la sortie de la commande, pas un chiffre recopié ici.
- `cargo clippy --workspace --all-targets -- -D warnings` — 0 warning attendu.

---

## [Unreleased] — 2026-10-22 — Le client Petals parle enfin le protocole du daemon

### Fixed
- **Le client Petals ne pouvait pas parler au daemon.** Il envoyait `AllocateResources`, `GetSystemResources` et `RegisterModel` — trois types que le protocole v1 ne connaît pas — sans le champ `v` que chaque message doit porter, vers `/tmp/polygoned.sock` alors que le daemon écoute `~/.polygone/daemon.sock`. Le daemon répondait `UnknownType` à chaque message. Le client utilise désormais **le protocole du serveur** (`polygoned::socket`) : même chemin, même encodage — donc même champ `v` — mêmes types.
- **`get_system_resources()` ne pouvait pas être honnête** : le daemon expose l'allocation courante, pas un état de la machine (ni RAM totale, ni cœurs libres, ni liste des GPU). La méthode devient `allocation_status()` et ne rapporte que ce que le daemon dit.
- **`register_model()` envoyait un message mort** : le protocole v1 n'a pas de requête d'enregistrement de modèle. La méthode le dit explicitement au lieu d'envoyer une requête que personne ne lirait.
- **Le chemin du socket** : deux règles pour un seul socket. Le client et le daemon utilisent désormais `socket_path()` du daemon.

### Added
- **`crates/petals` entre dans le workspace.** 1 478 lignes — dont `daemon.rs`, citée dans `daemon/src/socket.rs` comme implémentation de référence du protocole — n'étaient ni compilées ni testées : le CI ne les voyait pas. Elles sont maintenant sous `cargo test --workspace` et `clippy -D warnings`.
- **Test de contrat** (`crates/petals/tests/protocol_contract.rs`, 5 tests) : chaque requête du client passe par le **décodeur réel du daemon**, chaque réponse réelle du daemon est traduite par le client. La dérive ne peut plus revenir sans casser un test.
- **`polygoned` devient une dépendance de `polygone-petals`** : le client dépend du protocole du serveur au lieu d'en garder une copie.

### Changed
- 10 warnings et 6 lints clippy de `polygone-petals` corrigés — invisibles tant que le crate n'était pas dans le workspace.

### Verification
- `cargo test --workspace` → 195 tests verts (189 avant, +5 de contrat, +1 doc-test)
- `cargo clippy --workspace --all-targets -- -D warnings` → 0 warning

---
## [Unreleased] — 2026-09-02 — Polygone Hide (Phase 1 MVP) livré

### Added
- **`polygone hide`** — SOCKS5 listener sur `127.0.0.1:9050`, négociation RFC 1928 (no-auth, CONNECT), encapsulation dans le pipeline crypto existant (ML-KEM-1024 + AES-256-GCM + ML-DSA).
- **`polygone ecouter --hide`** — exit node : reçoit la demande CONNECT chiffrée, établit la connexion TCP réelle vers la destination, renvoie le flux bidirectionnel via le relay.
- **Tests d'intégration réels** — `scripts/hide-smoke.sh` : 2 nœuds locaux (exit node + client), `curl --socks5` à travers le proxy → réponse reçue ; audit relay : zéro contenu en clair.
- **Documentation** — `docs/HIDE-SPEC.md` (spécification complète), `THREAT_MODEL.md` section Hide (tradeoffs vs Tor honnêtes), `STAGING.md` statut 🟢 Live.
- **README mis à jour** — commande `hide` documentée, exemple `ecouter --hide`, statut Hide 🟢.

### Changed
- **STAGING.md** : `hide` promu de ⚪ Staging à 🟢 Live (Phase 1 MVP).
- **THREAT_MODEL.md** : section Hide ajoutée (adversaire type, ce qui est protégé, ce qui ne l'est pas, table tradeoffs vs Tor).

### Verification
- `cargo test --workspace` → 113 tests verts
- `cargo clippy --workspace --all-targets -- -D warnings` → 0 warning
- `./scripts/smoke-commands.sh` → TOUT VERT
- `./scripts/hide-smoke.sh` → TOUT VERT

---

## [1.0.0-rc2] — 2026-08-12 — branding unifié, décisions tranchées

### Changed
- **Version alignée sur SPEC 1.0.0** : `2.0.0-rc2` → `1.0.0-rc2` (Cargo.toml, README, docs). La notion « V2 » est retirée du branding visible — le code est le produit, pas le numéro.
- **Décisions D1/D2/D4/D7/D9 tranchées** (voir DECISIONS.md).
- **Archivage `time_sync/`** (1 019 LOC, 0 consommateur) → `archive/2026-08-time_sync/`.

---

# CHANGELOG — Polygone

> *Style : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/).*
> *Semver : voir `Cargo.toml`.*
> *Dernier format : 2026-08-08.*

---

## [Unreleased] — 2026-08-08 — déterminisme, preuves système, D8

### Added

- **`polygone envoyer --stdin`** — le message passe par le stdin (symétrique
  de `recevoir -`) : il n'apparaît jamais dans l'historique shell.
  Recommandé par `docs/kill-switch.md`, désormais réel — round-trip
  prouvé en CI (zéro argument en clair).
- **Quickstart corrigé** — `envoyer … > wire.txt` : la forme FICHIER du
  transport (`recevoir wire.txt`) était documentée sans la redirection
  qui la produit ; round-trip fichier désormais prouvé en CI (16e gate
  smoke).
- **Mesh prouvé** — `annoncer` + `voisins` (découverte LAN, UDP 7642) :
  la promesse README « Live » n'avait aucune preuve système. 17e gate
  smoke : fatal si crash, découverte réelle vérifiée localement
  (3/3 déterministe), avertissement documenté si réseau isolé (jamais
  un faux rouge CI).
- **`docs/observation-premier-soir.md`** — le carnet d'observation du
  Premier Soir : le modèle complet (identité du soir, grille des 5
  questions, 3 preuves, verdict collectif, résidu social, 4 métriques),
  zéro résultat fictif, prêt à remplir et commiter.
- **Preuves système en CI** — chaque promesse du README tourne sur les
  binaires du commit :
  - `scripts/forensic-drive.sh` — relay + 2 clients RÉELS, fichier
    chiffré + fragmenté Shamir 4/7, comparaison octet à octet, relay
    stateless (job CI `drive`).
  - `scripts/smoke-commands.sh` — test 7/7, verite, carte, premier-soir,
    demo, round-trip stdin, duress 4→0, versions ×3, doctor, config
    legacy (job CI `smoke`).

### Changed

- **La CI ne ment plus (Phase 3.1)** — `-A clippy::all` retiré (le gate
  clippy ne pouvait jamais rougir), mode parallèle `cargo test --workspace`
  (celui exact de la CI), check MIT réparé, ~26 lints corrigés, garde
  Axiome 4 honnête (D6 — le produit reste mesuré, la rigueur sort du
  compteur).
- **Supply-chain** — actions tierces épinglées au SHA (dtolnay,
  Swatinem/rust-cache, softprops/action-gh-release, upload-artifact) +
  commentaire de traçabilité (tag + date) : plus de tag mobile.
- **Axiomes exécutables en CI** — Axiome 2 (`parse_known_commands` : le
  TUI tient ses deux tons), Axiome 5 (duress détruit réellement 4 → 0
  fichiers dans le smoke).
- **Le 4ᵉ binaire prouvé** — `polygoned doctor` (diagnostics, exit 0,
  HOME éphémère) rejoint le smoke + job CI.
- **Versions honnêtes** — les 4 binaires affichent
  `env!("CARGO_PKG_VERSION")` (fini relay 0.1.0 / daemon 0.3.0 en dur) ;
  gate de version dans le smoke — il a attrapé un binaire stale qui
  mentait encore.
- **Compteurs alignés sur la réalité** — 109 tests partout (README,
  PREMIER-SOIR, ARCHITECTURE, threat-commodity, threat-high-value).
- **README TTL précisé** (audit des promesses) — les fragments meurent
  immédiatement au relay (stateless, drop) ; le TTL 30 s appartient au
  scénario `premier-soir`. Aligné dans `verite` et threat-high-value.

### Fixed

- **Config daemon lisible (D8)** — `polygoned --gen-config` écrit ce qu'il
  lit (sérialisation serde), ET les configs legacy (`[tier]` en table,
  `[platform]` ignoré) se lisent avec les defaults PRODUIT (planchers
  réels, toggles activés — jamais de zéros silencieux). `polygoned
  status` fonctionne sur la config réelle de la machine (avant : TOML
  parse error).

### Security

- **Duress étendu (Phase 2.5)** — `peers.json` (ancres TOFU : la trace
  relationnelle, qui on a contacté) détruit avec l'identité ; 4 cibles,
  test HOME éphémère, couverture documentée dans THREAT_MODEL.md +
  threat-high-value.md.

### Known (attente Lévy)

- **D7** — première CI réelle sur GitHub : `main` jamais poussé
  (53 commits post-rc2), en attente de décision + credentials.
- **Premier Soir réel** — 3 personnes de confiance, un soir, un carnet
  commité : le seul chiffre qui compte.

---

## [Unreleased] — 2026-08-07 — produit++ (la promesse devient une commande)

### Added
- **`polygone verite`** — forensique locale : énumère tout ce que le nœud
  garde (identité, ancres peers.json, fichiers reçus, scores), le classe,
  puis rend le verdict « voici ce que j'ai de toi : rien ». La confiance
  devient une interaction, pas une lecture de README.
- **`polygone premier-soir`** — le scénario guidé de 5 minutes : carte →
  7 fragments naissent → TTL réel qui tourne (défaut 30 s, `--ttl` pour
  réduire) → 4/7 reconstruisent → `verite` → carnet d'observation. La
  promesse « Le message meurt. Regarde. » devient une commande.
- **`polygone carte`** — la clé comme objet social : identité encadrée
  (pseudo, empreintes ML-KEM/ML-DSA, adresse ⬡), à échanger en personne.
- **`docs/BUDGET.md`** — la soutenabilité du relay noir sur blanc
  (€/mois réel, sources : poche, grants NLnet/Prototype Fund, lettres D3,
  donate-free sans tracker, plan d'arrêt propre).

### Changed
- **README réécrit autour de la promesse unique** — « Le message meurt.
  Regarde. » en tête, règle produit++ énoncée (toute promesse = test CI ou
  commande `polygone *`), statut honnête mis à jour (109 tests uniques,
  ML-DSA branché, relay durci, anti-rejeu).
- **`docs/cli.md`** — les 3 nouvelles commandes + `peers.json` documentés.
- **`docs/PREMIER-SOIR.md`** — pointe vers `premier-soir` comme répétition
  solo du protocole, checklist alignée sur 109 tests.

---

## [Unreleased] — 2026-08-07 — produit++ (Phase 0 : la vérité des docs)

### Added
- **RES — exécution WASM** (`:wasm <fichier>`) — module wasm32-wasi exécuté
  dans le sandbox `wasmi` natif, sortie capturée (Phase 8 de la SPEC livrée).
- **RES — couche de réputation** — le ledger de confiance des nœuds
  fantômes : `grant_for()` verrouillé par test, routage des grants.
- **`:executer` / `compute --executer`** — exécution shell sandboxée du
  nœud fantôme (`systemd-run --user`, MemoryMax/CPUQuota/PrivateNetwork).

### Changed
- **`src/` monolithe archivé** → `archive/2026-07-src/` (11 356 LOC mortes :
  libp2p, relay HTTP, ledger POLY, vieille TUI). Le workspace ne le compile
  plus. Rien n'est perdu — README d'archive inclus.
- **`ARCHITECTURE.md` réécrit** sur l'architecture réelle (4 crates) avec
  ses lacunes honnêtes (ML-DSA non branché, relay métadonnées, daemon.sock
  sans lecteur, time_sync sans consommateur).
- **Axiomes exécutables** — PHILOSOPHY.md : Axiome 2 → `cargo test
  parse_known_commands` ; Axiome 3 → `grep -ci` insensible à la casse ;
  Axiome 4 → coupe documentée + garde `wc -l crates/client ≤ 5000`.
- **Licence unifiée : AGPL-3.0** (README, PHILOSOPHY, docs alignés sur
  `Cargo.toml`). MIT supprimé des docs.

### Security (Phase 1 — le transport)
- **ML-DSA-65 branché au réseau** : chaque message est signé
  (`session‖from‖to‖kem_ct‖ciphertext`), vérifié avant déchiffrement,
  fail-closed. Ancre `known_peers` : une clé connue ne peut pas être
  usurpée (TOFU documenté au premier contact).
- **Nom de fichier hors-bande** : chiffré avec la clé de session
  (`name_ct`) — le relay ne voit plus les noms.
- **Relay durci** : cap 64 KiB/ligne, rate-limit 200 env/s, `from` doit
  égaler le HELLO (anti-usurpation), table shardée 16×.
- `process_line` : vérifie `to`, drop les idx dupliqués, session OsRng.

### Security (Phase 2 — la machine)
- **Sandbox RES verrouillée** : `ProtectHome`, `InaccessiblePaths=
  ~/.polygone` (identité illisible), `PrivateDevices`, `SystemCallFilter`,
  2 exécutions max en parallèle.
- **WASM fuel metering** : une boucle infinie trappe au lieu de geler le
  nœud.
- **Timeout réel** : l'unité transitoire `systemd-run` est arrêtée
  (`systemctl --user stop`) — plus d'orphelins.
- **Duress étendu** : détruit aussi `reputation.json` (traces RES).
- **Portillon de réputation** au ghost : refuse les demandeurs à mauvaise
  réputation locale.
- Zeroize : limitation pqcrypto documentée honnêtement (bytes non
  mutables), l'effacement réel passe par `duress`.

### Security (Phase 4 — contre-attaque : 6 failles trouvées par le loop)
- **Ancre de confiance réelle** : `~/.polygone/peers.json` chargé une
  fois, TOFU appris après le premier message vérifié, empreinte affichée
  pour vérification hors-ligne, clé différente pour un `from` connu =
  rejet. (known_peers n'était plus du code mort.)
- **combinations4 borné** : idx de fragment validé 1..=7, ≤7 fragments
  bufferisés → C(7,4)=35 max (fini les 8,8 Md de vérifs ML-DSA).
- **Sessions bornées** : MAX_SESSIONS=1024 fail-closed + purge TTL 300 s.
- **Grant vérifié** : to/session/from contrôlés avant d'accepter un grant
  (fini l'empoisonnement des résultats RES).
- **Anti-replay** : horodatage signé (canonical v2), fenêtre ±300 s,
  cache des sessions complétées.
- **Anti-confusion** : clé de session `from|session`, second KEM
  d'identité différente rejeté, fragments liés au `from` du KEM.
- **Relay anti-squatting** : un node_id déjà connecté n'est pas écrasé,
  ack `HELLO_OK`/`HELLO_DENIED`, plafond MAX_CONNECTIONS=1024.

### Security (Phase 4 — contre-attaque, 2e vague : findings exec perdus)
- **WASM ne gèle plus** : fuel réduit (1e8), `EnforcedLimits::strict`,
  sortie bornée à 8 Ko pendant l'écriture (CappedWriter), exécution hors
  de l'event loop (`spawn_blocking`), garde de concurrence partagée.
- **Canal RES authentifié** : requêtes signées ML-DSA + vérifiées par le
  fantôme (fraîcheur, ancre, TOFU) ; **grants signés** + vérifiés par
  l'emprunteur (un relay malveillant ne forge plus de grant) ;
  **réputation réellement enregistrée** côté fantôme (échec sur requête
  non authentifiée) — le portillon n'est plus du code mort.
- **Pas d'orphelins** : `RuntimeMaxSec` posé sur l'unité transitoire +
  `systemctl stop --wait` — même si le client meurt (SIGKILL, duress),
  la tâche non fiable est tuée par le manager.
- **Canal RES documenté non confidentiel** : les tâches/sorties RES
  transitent en clair sur le relay (contrairement aux messages).
- **README rc2** — version, statuts services, test count (89), commandes
  réelles.

### Known (assumé, documenté)
- ML-DSA-65 généré mais **pas encore signé/vérifié** au chemin réseau.
- Relay : voit les métadonnées de routage (from/to/tailles/name), HELLO
  non authentifié, pas de limites — Phase 1.
- CI GitHub : à valider (51 commits post-rc2 jamais vus par la CI).

---

## [2.0.0-rc2] — 2026-08-06 — le produit

### Highlights

La reconstruction v2 passe du workspace technique au **produit** :
une commande unique `polygone`, une TUI à deux commandes (D1 GO),
une démo E2E post-quantique qui *prouve* « on voit rien », un
installateur 1-clic et une landing page. Le core tient enfin la
promesse du SPEC : crypto post-quantique complète et testée.

### Added (produit)

- **D1 GO** — TUI 2 onglets (`:envoyer` / `:quitter`), style vim,
  événementielle (aucun polling), écran d'accueil avec identité/uptime.
- **`polygone`** — binaire produit unifié (TUI par défaut ; sous-commandes
  `demo`, `envoyer`, `recevoir`, `clef`, `ecouter`, `id`).
- **Réseau réel (plane 2)** — relay TCP aveugle qui route les fragments
  (`HELLO <node_id>`, NDJSON, ne lit que kind/to/session) + client
  `ecouter` / `envoyer --via <relay> --a <node>`. Validé en conditions
  réelles : Alice → relay → Bob, déchiffré avec 4/7 fragments.
- **Drive** (2ᵉ service livré) — `envoyer --fichier` : un fichier chiffré,
  fragmenté 4/7, traverse le relay ; le destinataire le reçoit dans
  `~/.polygone/received/` (contenu vérifié identique).
- **Kill-switch réel (Axiome 5)** — `polygone duress [--confirmer]` :
  détruit identité + fichiers reçus, régénération au prochain lancement.
- **Petals (D4 pilot)** — `polygone petals status/models/ask` : IA locale
  via Ollama (défaut 127.0.0.1:11434, `POLYGONE_OLLAMA_URL`), client HTTP
  minimal sans dépendance (décodage chunked), zéro cloud.
- **`polygone test`** — self-test crypto réel (7/7 : ML-KEM, AES-GCM,
  BLAKE3 KDF, Shamir 4/7 + 3/7, ML-DSA sign/verify + tamper), exit 0
  uniquement si tout est vert.
- **Mesh (Phase 4)** — `polygone voisins` / `annoncer` : découverte LAN par
  UDP broadcast (7642), PING avec port de réponse, zéro dépendance.
- **Envoi zéro configuration** — `ecouter --annoncer` + `envoyer --a <node>`
  sans `--via` : le relay du destinataire est trouvé sur le LAN.
- **RES — nœuds fantômes** — `polygone compute` : RAM libre locale + carte
  des nœuds du LAN qui annoncent leur compute (l'idée « coup de génie »
  des notes Bear, socle du prêt P2P).
- **RES — prêt de compute** — `compute --emprunter <node> --via <relay>` :
  requête via le relay aveugle, le fantôme (`ecouter --compute`) répond
  par un grant (RAM disponible). Protocole live, exécution staging.
- **TUI complète** — `:envoyer :recevoir :voisins :compute :ia :demo
  :clef :statut :quitter` — tout le produit est dans les 2 commandes
  + le `:` (Axiome 2).
- **Messagerie E2E réelle** (`crates/client/src/msg.rs`) — ML-KEM-1024 →
  BLAKE3 KDF → AES-256-GCM → Shamir 4/7 ; format filaire
  `KEM_CT/SENDER_PK/FRAG` interopérable.
- **Identité persistante** (`~/.polygone/identity.json`, chmod 600) —
  clés ML-KEM + ML-DSA générées au premier lancement, pseudo 3 syllabes.
- **Démo E2E** (`polygone demo`) — relay aveugle, audit « on voit rien »,
  simulation d'adversaire (3/7 et 7/7 sans clé).
- **Installateur 1-clic** (`scripts/install.sh`) — SPEC §5, détection
  OS/arch, binaire précompilé (GitHub release) + fallback build source.
- **Landing page** (`site/index.html`) — DESIGN_SYSTEM : slate + ambre,
  hexagone, suspense typographique, contraste honnête.
- **Workflow release** (`.github/workflows/release.yml`) — tarballs
  `polygone-<os>-<arch>.tar.gz` publiés par tag `v*`.

### Added (crypto — polygone-core)

- `crypto/kem.rs` — ML-KEM-1024 (FIPS 203) ; `crypto/shamir.rs` —
  4-of-7 ; `crypto/symmetric.rs` — AES-256-GCM ; `SharedSecret` + KDF
  BLAKE3 domain-séparée. Le SPEC §2 est enfin réel dans le workspace v2.
- `sign.rs` (ML-DSA-65) réparé — le build était rouge, il est vert.

### Added (docs / décisions)

- `docs/threat-commodity.md` + `docs/threat-high-value.md` — livrables S2.
- `docs/kill-switch.md` v1.0 — runbook opérateur (avant/pendant/après).
- `DECISIONS.md` D2 — données du bench enregistrées : sign ~265 µs
  (goulot), verify ~79 µs, ~2900 handshakes/sec/cœur ; gate 200 µs non
  atteint, capacité non-bloquante ; décision finale à Lévy.

### Internal

- Workspace version synchronisée sur `2.0.0-rc2`.
- 0 warning sur tout le workspace (`cargo check --all-targets`).
- `cargo test --workspace` → **71 tests**.

### Verification

- Boucle E2E vérifiée entre deux identités distinctes : Alice envoie à
  la clé publique de Bob, Bob reconstruit (4/7) et déchiffre.
- TUI testée en pseudo-TTY : démarre, rend l'accueil, sort sur `:q`.

---

### Highlights

Premier **release candidate** de Polygone. La liste de features promise
est coupée de 8 à 2 (`msg` + `drive`), le langage visuel devient
ambre-tactile (Ive), la tagline poétique reçoit sa footnote technique côte
à côte (Orwell), et **6 services sont archivés publiquement** avec
conditions explicites de ré-introduction (Musk + Gödel).

### Added

- `PHILOSOPHY.md` — 5 axiomes appliqués (poétique + technique côte à côte).
- `DESIGN_SYSTEM.md` — couleurs/typo/tactilité/suspense typographique.
- `THREAT_MODEL.md` — split commodity vs high-value (Assange × 2).
- `COUNCIL_DECISIONS.md` — synthèse des 22 recommandations du Conseil des Sages 2026-06-29.
- `STAGING.md` — 6 services archivés (compute, hide, mesh, brain, petals, shell) avec conditions de ré-introduction.
- `DECISIONS.md` — 3 points Lévy-blocking (D1 refonte UI, D2 bench Sybil, D3 lettre État).
- `README.md` — manifesto revisé : 2 services, posture `honesty-first`.
- `web/index.html` — tagline poétique + footnote technique côte à côte ; badge version v2.0.0-rc1.
- `Cargo.toml` — version bump 1.0.1 → 1.0.0-rc1.

### Internal

- Aucune modification structurelle du code dans cette release.
- Tous les changements structurels sont des *documents*.
- Modèle hub-and-spoke : `README.md` → `PHILOSOPHY.md` + `THREAT_MODEL.md` + `LEGAL.md` + `COUNCIL_DECISIONS.md` + `DESIGN_SYSTEM.md` + `STAGING.md` + `DECISIONS.md`.

### Verification

- `cargo check --offline` (à exécuter après édition) — 0 warning, 0 erreur attendu.

### Cross-référence

- Conseil des Sages 2026-06-29 (3 comités) — voir `COUNCIL_DECISIONS.md`.
- Roadmap 8 semaines — voir `POLYGONE_ROADMAP_v2.md` (à la racine `/home/l-vs/`).

---

## [0.2.0] — 2026-06-29 — quick-win S1

### ⚠ BREAKING CHANGES

- **ML-DSA-87 → ML-DSA-65.** Le module `polygone::crypto::sign`
  utilise désormais ML-DSA-65 (signature post-quantique FIPS 204) au lieu
  de ML-DSA-87, sur l'ensemble du projet.
  - **Toutes les clés de signature et tous les *workvouchers* karma
    persistés sur disque avant cette version seront INVALIDES.**
    Le chargement d'une identité pré-0.2.0 échouera avec
    `PolygoneError::Serialization("Invalid Sign PK")`.
  - **Tailles :** pk 2592→1952 B ; sk 4896→4032 B ; signature 4627→3309 B.
  - **Mitigation :** régénérer une identité via `polygone keygen` après upgrade.
  - **Justification :** ML-DSA-65 est le sweet spot Galois (Comité 2
    Conseil des Sages 2026-06-29) — handshake P2P-friendly, signatures
    plus courtes, vérification plus rapide, marge de sécurité pourtant
    adaptée à 2031+.

### Added

- `LEGAL.md` — posture légale de Polygone (subpoena, mode duress, disclosure).
- `.well-known/security.txt` — RFC 9116 (contact PGP-signed pour disclosure).
- `docs/kill-switch.md` — mode duress (Mitnick framing, sans détail d'implémentation).
- `CHANGELOG.md` — ce fichier.

### Internal

- `src/crypto/sign.rs` — toutes les références `mldsa87::` passent à
  `mldsa65::` (11 sites via str_replace).
- `src/crypto/karma.rs` — docstring L18 mise à jour.
- `Cargo.toml` — commentaire L35 mis à jour, dépendance inchangée.

### Verification

- `cargo check --offline` — 0 warning, 0 erreur (env. 1 min).
- `cargo test --lib` — tests existants + nouvelle assertion
  `#[test] signature_size_mldsa65()` (3309 B attendu).

---

## [0.1.x] — antérieurs

Versions pré-0.2.0. ML-DSA-87. Identités et workvouchers **incompatibles**
avec 0.2.0+.
