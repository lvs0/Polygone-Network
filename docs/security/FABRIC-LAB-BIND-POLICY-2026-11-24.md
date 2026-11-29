# Fabric Lab — politique de bind réseau

> **Instantané daté du 2026-11-24.** Cette règle protège le laboratoire opt-in ; elle ne transforme pas Fabric en transport de production.

## Contexte

`polygone-fabric` est un prototype isolé, compilé uniquement avec
`--features lab`. Son transport est TCP/NDJSON. Il n'a pas de TLS, pas
d'authentification des demandes, pas d'anti-rejeu, pas de sandbox OS et ne
consomme pas encore les mesures réelles du daemon.

Le résultat est signé ML-DSA-65 et vérifié par le moteur, mais cela prouve
l'identité du producteur de la réponse et son intégrité — pas l'identité ni le
droit du demandeur, pas la confidentialité du contenu et pas la correction du
calcul.

## Politique appliquée au binaire

Le sous-commande `polygone-fabric serve` applique maintenant les règles suivantes
avant d'ouvrir le socket :

| Adresse demandée | Comportement |
|---|---|
| `127.0.0.1`, `::1` | Acceptée sans option supplémentaire |
| IPv4 privée RFC1918 | Refusée par défaut ; acceptée uniquement avec `--allow-insecure-remote` |
| Tailscale IPv4 partagé `100.64.0.0/10` | Refusée par défaut ; acceptée uniquement avec `--allow-insecure-remote` |
| IPv6 ULA `fc00::/7` | Refusée par défaut ; acceptée uniquement avec `--allow-insecure-remote` |
| `0.0.0.0`, `::` ou toute adresse wildcard | Toujours refusée |
| Adresse IP publique | Toujours refusée, même avec l'option |
| Nom d'hôte (ex. `localhost`) | Refusé ; fournir une IP numérique explicite |

Lorsque l'option distante est utilisée, le programme affiche un avertissement
explicite : les données transitent en clair, la requête n'est pas authentifiée
et il n'y a pas d'anti-rejeu. L'option est volontairement longue et nommée
`--allow-insecure-remote` pour rendre le risque visible au moment de l'appel.

Exemple local :

```bash
polygone-fabric serve --bind 127.0.0.1:7650
```

Exemple réservé à un test sur LAN privé ou tailnet de confiance :

```bash
polygone-fabric serve \
  --bind 100.99.15.112:7650 \
  --allow-insecure-remote
```

Ce deuxième exemple ne doit pas être interprété comme un mode de production.
Ne pas publier le port ni l'exposer à Internet.

## Implémentation et tests

- `crates/fabric/src/main.rs` : validation de l'adresse avant `TcpListener::bind`.
- `validate_bind_address` : parsing numérique, loopback, opt-in distant et
  refus des adresses publiques/wildcard.
- `is_private_lab_address` : RFC1918, bloc partagé Tailscale 100.64/10 et
  IPv6 ULA fc00/7 uniquement.
- Six tests CLI couvrent loopback IPv4/IPv6, LAN, Tailscale, IPv6 ULA,
  wildcard, IP publique et noms d'hôtes.

| Contrôle | Résultat |
|---|---|
| `cargo test -p polygone-fabric --features lab -j 1` | **38 réussis, 0 échec** : 32 tests bibliothèque + 6 tests binaires |
| `cargo clippy -p polygone-fabric --features lab --all-targets -j 1 -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `git diff --check` | exit 0 |

## Limites qui restent ouvertes

1. Le demandeur n'est toujours pas authentifié ; un nœud accessible sur un
   tailnet privé ne doit pas être considéré comme sûr par défaut.
2. Pas de TLS/Noise ni de confidentialité du contenu en transit.
3. Pas de nonce, fenêtre anti-rejeu ou révocation de nœud.
4. Le serveur exécute uniquement les familles de tâches déterministes
   `echo` et `blake3`, mais dans son propre processus : aucun cgroup, Job
   Object, bac à sable WASM ou limite de ressources noyau.
5. Les capacités CPU/RAM/charge fournies à la CLI sont déclarées, non mesurées.
   Batterie, activité et température ne sont pas reliées à des capteurs réels.
6. Le laboratoire n'est pas intégré à `polygone`, au daemon ni au chemin
   d'installation/release standard.

## Décision de périmètre

Le crate reste un laboratoire isolé. La prochaine étape sûre n'est pas d'activer
Fabric sur un second hôte, mais de concevoir une frontière d'exécution/authentification
compatible avec le daemon et le modèle de confiance du produit, puis de valider
les mesures et limites OS sur chaque plateforme. Le test à deux machines reste
une porte distincte et doit être réalisé uniquement après accord du réseau et
de l'accès distant.
