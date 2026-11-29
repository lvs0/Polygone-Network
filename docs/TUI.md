# Polygone TUI — console terminal

> Date : **2026-11-24**. Binaire : `polygone-tui` (crate `tui/`).
> Ce document décrit ce que la TUI fait réellement, route par route. Aucune
> capacité n'y est déclarée sans code et sans preuve exécutable.

La TUI est la console d'administration en terminal du plan de contrôle. Elle
partage les contrats de la gateway avec le Portal : mêmes routes, mêmes états,
mêmes messages d'erreur. Elle ne simule aucune donnée.

## 1. Lancement

```bash
polygone-tui                                  # http://127.0.0.1:8088
polygone-tui --gateway http://HOTE:8088 --token "$POLYGONE_GATEWAY_TOKEN"
polygone-tui --once                           # une frame sur stdout, puis sortie
polygone-tui --once --screen calcul           # frame de l'écran Calcul
polygone-tui --help
```

Variables d'environnement : `POLYGONE_GATEWAY_URL`, `POLYGONE_GATEWAY_TOKEN`.
Le mode interactif exige un vrai terminal ; `--once` fonctionne dans un pipe,
un journal de CI ou une session SSH sans TTY.

## 2. Écrans et sources réelles

| Écran | Ce qui est affiché | Route |
|---|---|---|
| **Vue** | version/plateforme/disponibilité du daemon, profil et plafonds, RAM mesurée/réservable, stockage, pairs, latence, identité publique | `/daemon`, `/resources`, `/network/status`, `/identity` |
| **Calcul** | pools (propriétaire, membres), jobs (état, famille, tâches réussies/total, pool, erreurs), résultats d'un job | `/pools`, `/jobs?limit=50`, `/jobs/{id}/results` |
| **Activité** | flux borné à curseur, capacité, pertes signalées | `/events?limit=50` |
| **Réglages** | identité, configuration en lecture seule, baux actifs, refus | `/identity`, `/settings`, `/usage` |
| **Aide** | touches, routes, limites | — |

Règles de vérité appliquées :

- un domaine en **503** est affiché « absent — *message du serveur* » ; il n'est
  jamais converti en `0` ni en valeur par défaut ;
- `latency_ms_median: null` s'affiche « aucune mesure » ;
- le stockage non mesuré s'affiche « non mesuré », pas « 0 o » ;
- les jobs terminaux ne peuvent pas être annulés, et la TUI le dit ;
- l'en-tête distingue « gateway joignable » de « daemon absent » : le plan de
  contrôle peut répondre alors que le daemon local est arrêté.

## 3. Touches

| Touche | Effet |
|---|---|
| `1`–`4`, `Tab`, `Maj+Tab` | changer d'écran |
| `j`/`k`, `↓`/`↑` | défiler la liste |
| `Entrée` | charger les résultats du job sélectionné |
| `Échap` | fermer les résultats / revenir |
| `x` | armer puis confirmer l'annulation d'un job non terminal |
| `r` | actualiser immédiatement |
| `?` | aide |
| `q`, `Ctrl+C` | quitter (terminal restauré) |

L'actualisation automatique a lieu toutes les 2 secondes. Chaque requête passe
par le client HTTP de la gateway : délais bornés, réponse maximale de 4 Mio,
jeton jamais journalisé.

## 4. Ce que la TUI ne fait pas

- **Elle ne soumet pas de job** : composer une entrée binaire dans un terminal
  n'est pas un parcours utilisateur honnête. La soumission reste au Portal et à
  `polygone-node submit`.
- **Elle n'exécute aucun calcul** : elle pilote le plan de contrôle ; le worker
  local ou distant exécute les tâches.
- **Pas de TLS** : HTTP en clair, boucle locale par défaut. Une gateway
  distante exige un jeton porteur de 32 caractères minimum et un réseau de
  confiance (tailnet ou LAN privé).
- **Pas de graphe réseau live** : le relais ne publie pas son routage ; seuls
  les pairs appairés et la latence mesurée sont affichés.

## 5. Preuves

```bash
cargo test -p polygone-tui          # 10 tests : rendu, touches, absence, gap
./scripts/tui-smoke.sh              # gateway réelle + pool + job + --once
```

`tui-smoke.sh` vérifie, sur une gateway réelle : un pool et un job créés par
l'API apparaissent dans la frame, le job atteint `succeeded`, le daemon absent
est nommé, et une gateway arrêtée donne « gateway injoignable » — sans panic et
avec un code de sortie 0 pour `--once`.

Limite de preuve : ces essais tournent sur **un seul hôte**. La TUI n'a pas été
validée sur un second hôte physique ni sur un terminal mobile.
