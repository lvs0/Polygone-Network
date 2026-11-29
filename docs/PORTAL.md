# Polygone Portal — guide utilisateur

> Date : **2026-11-21**. Décrit le Portal livré dans `web/portal.html`.
> Une action qui n'existe pas est listée comme absente, pas comme « prévue ».

---

## 1. Ce que le Portal est

Polygone Portal est l'interface web locale de référence du produit. Il sert à :

- voir l'état réel du nœud, du daemon, des pairs et des services ;
- comprendre quelles ressources sont mesurées, réservées et réellement contraintes ;
- révoquer localement la confiance accordée à un appareil ;
- créer, suivre et annuler des tâches Compute locales ou distantes ;
- modifier le palier et les plafonds de partage ;
- lire les événements et les erreurs réellement émis.

Ce n'est ni une landing page, ni un tableau de bord de démonstration. Toutes les valeurs
viennent des routes de la gateway locale. Une valeur absente s'affiche « — » et son motif
est nommé ; elle n'est jamais remplacée par zéro.

## 2. Lancer le Portal

Prérequis : Linux x86_64, binaires `polygoned` et `polygone-gateway` installés.

```bash
polygoned              # daemon de ressources, socket ~/.polygone/daemon.sock
polygone-gateway       # API + site + Portal sur 127.0.0.1:8088
```

Ouvrir ensuite :

```
http://127.0.0.1:8088/portal.html
```

Depuis le dépôt, sans installation :

```bash
cargo build --workspace --release
./target/release/polygoned &
./target/release/polygone-gateway --site-dir ./web
```

La gateway écoute en loopback par défaut : elle n'a ni TLS ni authentification de
lecture. Une adresse non loopback n'est acceptée qu'avec `POLYGONE_GATEWAY_TOKEN`
(32 caractères minimum), ce qui ne fournit ni TLS ni authentification de lecture.
Ne pas l'exposer sur Internet en l'état.

## 3. Navigation

Quatre espaces principaux :

| Espace | Contenu |
|---|---|
| **Accueil** | état du nœud, alertes actionnables, ressources, réservations, services, activité récente |
| **Favoris** | pages et services épinglés dans ce navigateur |
| **Services** | Messages, Drive, Hide, Petals, Serverless, Mesh, Compute, Gateway |
| **Paramètres** | apparence, identité, réseau, contribution, confidentialité, sauvegarde, à propos |

Trois outils secondaires : **Réseau**, **Activité**, **Compute**.

Le Portal est responsive, utilisable au clavier, compatible lecteur d'écran et installable
comme PWA. Il propose un thème sombre, clair ou système, et une interface FR/EN.

## 4. Ce que chaque page lit réellement

| Page | Routes |
|---|---|
| Accueil | `GET /api/v1/network/status`, `/identity`, `/daemon`, `/resources`, `/usage`, `/services`, `/events`, `/nodes` |
| Réseau | `GET /api/v1/network/status`, `/nodes`, `/events` |
| Activité | `GET /api/v1/events`, `/tasks` |
| Compute | `GET /api/v1/resources`, `/usage`, `/tasks`, `/nodes`, `/pools`, `/jobs` |
| Paramètres | `GET /api/v1/identity`, `/settings`, `/nodes`, `/resources` |
| Diagnostic | `GET /api/v1/diagnostics` |

Une gateway antérieure qui ne sert pas une route laisse ce domaine en erreur nommée, sans
empêcher les autres de s'afficher.

## 5. Actions réellement disponibles

### 5.1 Enregistrer les limites

`Paramètres → Contribution et limites` écrit `POST /api/v1/settings`.

- Palier : `eco`, `balanced`, `performance`, `max`, `custom`.
- Palier `custom` : les quatre plafonds (CPU, RAM, bande passante, GPU) sont exigés ensemble,
  entiers de 0 à 100.
- Écriture atomique, permissions `0600`, sauvegarde `daemon.toml.bak`.
- Une requête portant une origine étrangère est refusée (`403 cross_origin_refused`).
- Un champ inconnu est refusé, jamais ignoré.
- La réponse est la configuration **relue**, pas l'intention de l'appelant.

Ces plafonds sont des limites de partage consenties. Le daemon indique `enforced = 0` tant
qu'aucune contrainte OS n'est posée ; le Portal l'écrit explicitement.

### 5.2 Révoquer un appareil

`Réseau → Appareils appairés → Révoquer` écrit `POST /api/v1/nodes/{id}/revoke`.

La révocation est **locale** : cet hôte n'approuve plus le pair, ses heartbeats et pings sont
refusés. Ce n'est pas une CRL distribuée. Un nouvel appairage explicite recrée l'ancre.

### 5.3 Tâches Compute

`Compute → Créer une tâche` écrit `POST /api/v1/tasks`.

- Types disponibles : `echo`, `blake3`.
- L'entrée texte est encodée en hexadécimal avant l'envoi.
- Sans `target_node`, l'exécuteur local traite la tâche s'il est attaché. Sinon la tâche
  reste `published` et le Portal le dit.
- Le parcours principal du MVP est le pool/job exécuté par `polygone-node worker` :
  la gateway recalcule BLAKE3 et exige le worker titulaire du bail.
- L'emprunt `target_node`/`relay` reste disponible en avancé pour un pair appairé ;
  le reçu indique `producer-signed` ou `recomputed-local`. Ce chemin n'est pas
  prouvé sur deux hôtes physiques et ne doit pas être présenté comme tel.
- Une tâche terminale ne change plus. L'annulation d'une tâche terminale répond `409`.

### 5.4 Créer un pool et soumettre un job

`Compute → Pools privés` écrit `POST /api/v1/pools` (nom, propriétaire) et
`POST /api/v1/pools/{id}/members` (identifiant de nœud). L'appartenance est
**explicite** : un membre est un pair de confiance qui peut recevoir les entrées
des tâches qu'il exécute. Aucune découverte publique n'est simulée.

`Compute → Jobs batch` écrit `POST /api/v1/jobs`. Le formulaire envoie le pool,
le propriétaire, le nom, la famille (`echo` ou `blake3`), le nombre de tâches,
l'entrée en hexadécimal et la taille de sortie maximale.

- Le Portal n'envoie **pas** de `workload_digest` : la gateway dérive l'empreinte
  BLAKE3 des octets réellement soumis. Le navigateur n'annonce donc jamais une
  empreinte qu'il n'a pas calculée.
- Un job non terminal s'annule (`POST /api/v1/jobs/{id}/cancel`), avec
  confirmation. Un job terminal ne change plus.
- `Résultats` lit `GET /api/v1/jobs/{id}/results` et affiche la sortie réelle,
  son empreinte BLAKE3 et sa longueur. Un job sans sortie stockée le dit.
- La liste des jobs relit la route réelle toutes les `pollMs` ; aucun compteur
  n'est inventé et aucune progression en pourcentage n'est affichée.

### 5.5 Préférences locales

Thème, langue, intervalle de rafraîchissement et favoris restent dans `localStorage`, sous le
préfixe `polygone.portal.`. Aucune requête n'est envoyée hors de l'origine locale.

## 6. Ce qui reste en CLI

Ces parcours ne sont pas exposés par la gateway. Le Portal affiche la commande exacte et ne
simule pas l'action :

| Parcours | Commande |
|---|---|
| Créer l'identité locale | lancer `polygone` une fois |
| Voir sa clé publique | `polygone clef` |
| Voir son identifiant de nœud | `polygone id` |
| Tourner la clé de signature | `polygone clef-tourner` |
| Pause bornée | `polygone pause --duree 30m` |
| Reprise | `polygone reprendre` |
| Profil d'usage | `polygone profil equilibre` |
| Diagnostic | `polygone doctor` |
| Écosystème local | `polygone ecosysteme` |
| Désinstallation | `polygone desinstaller` puis `--confirmer` |

L'appairage se fait via l'API (`/api/v1/pair/request` puis `/api/v1/pair/accept`) depuis
l'appareil à ajouter. Le Portal ne génère pas de clés ML-KEM/ML-DSA dans le navigateur.

## 7. PWA et hors ligne

Le Portal est installable depuis un navigateur compatible. Le service worker met en cache la
coque (HTML, CSS, modules) et **jamais** les réponses de l'API. Hors ligne :

- la coque s'affiche ;
- la page `offline.html` nomme l'absence de gateway ;
- aucune donnée périmée n'est présentée comme vivante.

## 8. Accessibilité et petits écrans

- lien d'évitement vers le contenu ;
- navigation au clavier, `aria-current` sur l'espace actif ;
- dialogues natifs `<dialog>` avec focus géré ;
- `aria-live` pour les confirmations ;
- contrastes et tailles lisibles en thème clair et sombre ;
- animations désactivées avec `prefers-reduced-motion` ;
- tableaux défilants horizontalement sur petit écran, jamais tronqués sans accès.

Le téléphone reste une interface : il n'est pas un nœud de calcul.

## 9. Dépannage

| Symptôme | Cause probable | Action |
|---|---|---|
| « Gateway injoignable » partout | gateway arrêtée ou mauvais port | `polygone-gateway`, vérifier `POLYGONE_GATEWAY_ADDR` |
| Ressources « non mesuré » | daemon absent | `polygoned`, vérifier `~/.polygone/daemon.sock` |
| Identité absente (404) | aucune identité locale | lancer `polygone` une fois |
| Limites non enregistrées (403) | origine différente de la gateway | ouvrir le Portal via l'URL servie, pas un fichier local |
| Limites non enregistrées (400) | champ inconnu, plafond hors 0–100, plafonds incomplets | corriger le formulaire |
| Limites non enregistrées (409) | `daemon.toml` invalide | corriger le fichier ; la sauvegarde `daemon.toml.bak` existe |
| `501 ledger_unsupported` | daemon antérieur sans capacité `ledger` | mettre à jour le daemon ; le Portal n'affiche pas un ledger vide |
| Tâche bloquée en `published` | aucun exécuteur local attaché | configurer un fichier de tâches pour la gateway |
| PWA non installable | navigateur sans `beforeinstallprompt` | utiliser le menu du navigateur ; l'application reste utilisable en ligne |

## 10. Limites assumées

- Pas d'envoi de message ni d'upload Drive depuis le Portal.
- Pas de génération ni de restauration d'identité dans le navigateur.
- Pas de pause/reprise de contribution dans le Portal : l'état `pause.json` n'est pas exposé.
- Pas d'historique de consommation : le ledger ne conserve que les baux actifs.
- Pas de métriques mesh : la gateway n'expose pas la table de découverte LAN.
- La gateway reste loopback dans cet usage local ; un worker distant exige une
  écoute non locale et un jeton de 32 caractères minimum, hors du parcours Portal.
- Le Portal ne modifie pas la politique de retry ni ne choisit un worker
  destinataire pour un job : le bail revient au premier worker éligible.
- Le Portal n'édite pas encore la charge au-delà d'une entrée texte bornée.

Ces limites sont visibles dans l'interface aux endroits concernés. Elles ne sont pas des
tâches cachées.
