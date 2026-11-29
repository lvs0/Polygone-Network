# Complément de provenance — corpus fondateur Polygone depuis state.db.bak

> **Instantané daté du 2026-11-24.** Cette note consigne une première passe
> supplémentaire sur la base SQLite complète retrouvée dans Downloads. Elle
> n'affirme pas que l'intégralité du corpus a été lue.

## Source examinée

- Base : `/home/lvs0/Downloads/Data Graph/state.db.bak` (environ 2,1 Go).
- Ouverture SQLite avec `mode=ro` et `PRAGMA query_only=ON`.
- La base n'a pas été modifiée.
- Transcend était monté en lecture seule pendant cette exploration ; aucun
  fichier de sauvegarde n'a été déplacé, renommé ou réécrit.

Inventaire des tables/messages et sources relevé dans la base :

| Mesure | Nombre |
|---|---:|
| Messages | **179 273** |
| Sessions | **5 391** |
| Messages utilisateur | **10 896** |
| Messages assistant | **81 204** |
| Messages outil | **87 042** |
| Métadonnées de session | **131** |

Répartition des sessions par source (instantané du champ source) :

| Source | Sessions |
|---|---:|
| cron | 2 640 |
| CLI | 1 313 |
| Telegram | 1 282 |
| sous-agent | 153 |
| API | 1 |
| source absente/inconnue | 2 |

L'extraction Polygone déjà présente sous
`/home/lvs0/Downloads/Data Graph/extract-polygone` est une sélection filtrée,
pas une copie exhaustive : son fichier `messages.jsonl` contient environ
32 923 enregistrements dans l'index relevé, sur 3 696 sessions. Les deux
ensembles ne doivent pas être confondus. Les recherches FTS donnent des
candidats, pas des décisions : certains messages sont dupliqués, cités ou
contiennent des sorties d'anciens agents.

## Sources directes supplémentaires retrouvées

Les identifiants ci-dessous permettent de retrouver chaque message et sa
session exacte dans la base originale.

| Date | Message / session | Ce que la source établit | Qualification |
|---|---|---|---|
| 2026-05-10 | `8723`, session `20260510_084845_56e131` (CLI) | Brief d'écosystème : Drive, Msg, Hide, Mesh, IA/Petals, Gateway facultative, commande unifiée et TUI minimaliste. | Message en rôle utilisateur, mais texte structuré susceptible de reprendre des éléments antérieurs ; à comparer à la confirmation courte suivante. |
| 2026-05-10 | `8743`, session `20260510_084909_b3c8ec` (CLI) | « Transformer Polygone en un vrai produit simple et qui respecte la spec accessible à tout le monde. » | Confirmation directe et non ambiguë de simplicité/accessibilité. |
| 2026-06-18 | `85270`, session `20260618_220957_8d5614` (Telegram) | Écosystème plus large, retrait de Brain redondant avec Petals, Drive/streaming/liens sécurisés, Mesh choisi à l'installation, réseau sans sélection géographique exposée, Computer et Shell comme pistes, intégrations développeurs. | Direct ; plusieurs fonctions sont des souhaits, pas des livraisons. |
| 2026-06-18 | `85287`, même session | Server/Serverless pour publier un site/service via un client de nœud, domaine et navigateur standard ; mention distincte d'un protocole neuronal inter-IA. | Direct ; l'hébergement décentralisé est une direction, pas une preuve de disponibilité. |
| 2026-07-18 | `137560`, session `20260718_112302_9df55408` (Telegram) | Daemon universel Linux/macOS/Windows, limites de contribution réglables et recommandées, regroupement par latence, Petals distribué et SDK/intégrations. | Direct. Le second export `137739` dans `20260718_122625_e3ea78` reprend le même texte ; ce n'est pas une confirmation indépendante. |
| 2026-08-02 | `151972`, session `20260802_001823_ac35e4` (Telegram) | Formule fondatrice : réseau interconnecté, information qui n'existe pas partout, utilisation des ressources quand elles sont inutilisées. | Direct, formulation de vision — pas une propriété technique démontrée. |
| 2026-08-02 | `151974` et `151976`, même session | Daemon dynamique qui prend une marge de ressources réellement disponibles, s'adapte et peut être désactivé ; regroupement de nœuds selon latence ; calcul par connaissance/Babel ; Hide, Serverless, Petals, APIs et Mesh local. | Direct. Les algorithmes exacts, la sûreté et les niveaux de service restent à spécifier et mesurer. |

## Distinction de provenance importante : Babel et Cube

Le message `159377` dans la session
`20260808_124515_c3221a18` porte sur **Cube**, et non sur Polygone dans cette
session. Il décrit l'idée d'une adresse permettant de retrouver/reconstruire un
fichier sans conserver plusieurs copies, puis une analogie pour réutiliser des
résultats de calcul déjà connus.

C'est une source inter-projets utile pour retracer l'origine de l'intuition
Babel, mais il serait incorrect de la présenter comme une décision Polygone de
cette journée. Les sources Polygone de novembre 2026 et
`docs/prototypes/BABEL-HISTORICAL-RECOVERY-2026-11-22.md` établissent que cette
idée a ensuite été réintroduite explicitement dans la direction de Polygone.
L'algorithme d'adressage/reconstruction reste ouvert.

Le protocole neuronal inter-IA mentionné dans `85287` doit rester séparé :
les messages de mai 2026 le nomment NEP et le rattachent à
`~/nep/specs/NEP-NETWORK.md`. Rien dans ces sources ne demande de le fusionner
dans le cœur de Polygone.

## Consolidation de la vision et de l'implémentation

Ces sources renforcent les décisions déjà consignées dans
`docs/FOUNDER-DIRECTION-2026-11-22.md` et
`docs/adr/0003-premier-produit-et-evolution-du-reseau.md` :

1. **Polygone reste un réseau/une infrastructure**, pas un unique moteur de jobs
   batch. Le pool privé Compute est une tranche vérifiable pour livrer le
   transport, le résultat, le Portal et les frontières de confiance.
2. **Le daemon universel et le calcul résiduel sont des axes centraux** : il
   faut détecter, mesurer, consentir, contraindre réellement, puis planifier.
   Une suggestion de capacité ou un champ fourni par un pair n'est pas une
   ressource garantie.
3. **Le réseau ne doit pas voler les ressources de l'utilisateur** : marge
   configurable, plafonds, suspension sur activité/chaleur/batterie et arrêt
   réversible sont des prérequis. Le capot fermé ne doit pas neutraliser
   arbitrairement la veille normale.
4. **Hide, Drive, Mesh, Petals, Server/Serverless et SDK** restent les services
   visés, avec une interface simple et commune. Leur ordre de livraison doit
   suivre les primitives de confiance, stockage et ressources.
5. **NEP est séparé** et le modèle économique reste ouvert ; les messages
   retrouvés ne valident pas un token financier ni un système de récompense
   obligatoire.

Écart technique immédiatement visible :

- Le daemon décrit dans `docs/RESOURCE-FABRIC-IMPLEMENTATION.md` reste
  incomplet : mesures thermiques/activité/batterie non fiables, GPU Linux
  surtout NVIDIA, Windows placeholder, macOS partiel, plafonds de ressources
  largement non appliqués au noyau.
- Gateway/Compute Alpha prouve une boucle batch et un worker séparé sur un
  même hôte ; il ne prouve pas la contribution adaptative de ressources ni le
  placement sur deux machines physiques.
- `polygone-fabric` a un planificateur de coût et un modèle de consentement,
  mais demeure laboratoire : capacités fournies par l'appelant, transport TCP
  sans TLS/auth/rejeu et aucune sandbox OS. La politique de bind est durcie
  dans `docs/security/FABRIC-LAB-BIND-POLICY-2026-11-24.md`.
- Babel n'est pas un CAS ni un cache renommé ; sa reconstruction exacte,
  ses métadonnées, ses preuves, ses équivalences et ses garanties de
  disponibilité ne sont pas encore implémentées.

## Prochaine séquence de travail recommandée

| Ordre | Travail | Critère de sortie |
|---|---|---|
| 1 | Obtenir l'accès normal autorisé à `cue-sandbox` via la politique Tailscale | Session SSH autorisée ; aucun contournement ACL |
| 2 | Réaliser un worker réel sur le second hôte | Job exécuté à distance, identité distincte, résultat vérifié et preuves persistées |
| 3 | Relier le daemon au worker avec capacités mesurées et consentement | CPU/RAM/température/batterie/activité mesurés, états inconnus explicites, limites réellement appliquées |
| 4 | Mesurer RTT/débit et construire un placement basé sur les coûts réels | Benchmark reproductible et comparaison local/distant |
| 5 | Ajouter découverte LAN/Mesh et révocation | Consentement explicite, découverte vérifiée, arrêt/révocation effectifs |
| 6 | Définir Drive/Serverless/Petals et les SDK sur les primitives sûres | Parcours utilisateur complet par service, avec tests d'intégration |
| 7 | Prototyper Babel séparément | Baselines classiques, reconstruction exacte, provenance et économies mesurées |

Ce document est un complément de provenance, pas une nouvelle spécification qui
annule les ADR existants. Il distingue la destination, les souhaits exprimés et
les capacités effectivement testées.
