# Polygone — direction fondatrice confirmée

> **Décision du propriétaire — 2026-11-22.** Ce document définit l'identité et
> l'ambition de Polygone à long terme : réseau décentralisé, ressources
> hétérogènes, intelligence adaptative, calcul résiduel et Bibliothèque de Babel.
>
> Il complète la décision produit explicite du 2026-11-21, conservée dans
> `docs/POLYGONE_PRODUCT_RESET.md` et formalisée par
> `docs/adr/0003-premier-produit-et-evolution-du-reseau.md` : **le premier produit
> livré est Polygone Compute, dans un pool privé de confiance, pour des tâches
> batch indépendantes et redémarrables**. Ce n'est pas une réduction de la vision
> finale ; c'est le premier parcours concret à rendre réellement utilisable.
>
> Les capacités universelles et adaptatives décrites ici constituent la direction
> d'architecture et les étapes futures. Elles ne transforment pas la marketplace
> anonyme, le calcul GPU distribué, l'inférence LLM, Babel ou le calcul résiduel en
> exigences obligatoires du premier lancement. Le reset reste l'autorité de portée
> pour le MVP et conserve ses exigences de préservation, de preuve, de sécurité et
> de livraison de bout en bout.

## 1. Identité de Polygone

Polygone est une infrastructure décentralisée qui cherche à rendre les
ressources informatiques, le calcul et les services numériques plus accessibles,
privés et utilisables par tous, sans dépendre d'une plateforme centrale.

Sa vision réunit trois dimensions indissociables :

1. **Un réseau et un socle de confiance** : communication pair-à-pair,
   confidentialité, sécurité, identité, transport et coordination.
2. **Une infrastructure universelle de ressources** : chaque machine peut
   contribuer, selon ses capacités réelles et le consentement de son propriétaire,
   aux opérations utiles du réseau.
3. **Une intelligence collective de l'information et du calcul** : réutiliser
   les connaissances et résultats déjà disponibles, retrouver les données,
   les relier, les indexer et éviter les calculs redondants.

Le produit doit rester accessible aux non-techniciens. Le Portal est une vraie
interface de contrôle du système, pas une simple vitrine. Les outils en ligne
de commande restent complémentaires pour les usages avancés.

## 2. Daemon universel et ressources hétérogènes

Le daemon est un composant fondamental de Polygone. La cible est un daemon natif
sur Linux, macOS et Windows, avec un support déclaré uniquement après validation
réelle sur chaque système.

Il doit découvrir et exploiter, lorsque cela est techniquement possible :

- CPU et extensions d'instructions ;
- GPU et accélérateurs disponibles ;
- RAM et mémoire spécialisée ;
- stockage et capacités d'entrée/sortie ;
- réseau, latence, débit et stabilité ;
- pilotes, bibliothèques et runtimes adaptés au matériel.

Il ne doit pas traiter toutes les machines comme des workers identiques. Il doit
adapter les représentations, algorithmes, tailles de tâches, précision, mémoire,
instructions et délais aux capacités physiques du nœud. Il doit rechercher la
meilleure voie réellement disponible pour chaque matériel et ne retenir une
optimisation spécifique que si un benchmark reproductible montre un gain.

La vision inclut le matériel ancien ou très limité. Cela signifie rechercher des
modes de contribution et des tâches compatibles avec ses capacités, pas prétendre
qu'une puce non programmable ou dépourvue d'un runtime peut exécuter n'importe
quel calcul. Les limites physiques et logicielles doivent rester explicites.

Le réseau doit pouvoir regrouper et coordonner les nœuds selon leurs capacités,
leur proximité réseau, leur latence, leur disponibilité et les caractéristiques
de leurs composants. Cette coordination ne se réduit pas à un ordonnanceur de
jobs batch : le placement, le transport, la granularité, la représentation du
travail et la collaboration entre matériels font partie du problème.

### Priorité absolue à la machine hôte

La contribution est volontaire, réversible et subordonnée aux besoins de
l'utilisateur. Le daemon doit s'adapter en continu à la charge, à la température,
à la batterie, à la mémoire disponible, à l'activité, au réseau et aux règles
définies par le propriétaire. Il doit se mettre en retrait ou suspendre une
contribution lorsque la machine en a besoin.

Polygone ne doit pas rendre un ordinateur pénible à utiliser, provoquer une
dégradation perceptible, épuiser sa batterie ou empêcher arbitrairement sa mise
en veille. Une machine réellement en veille suspend normalement ses calculs :
aucune promesse de calcul capot fermé ne sera faite sans mode d'alimentation
autorisé et preuve sur le matériel concerné.

## 3. Calcul résiduel et réutilisation intelligente

Le calcul résiduel est une intelligence de réutilisation, pas simplement un
cache ordinaire ni une file de tâches.

Lorsqu'un calcul est demandé, Polygone doit d'abord rechercher si un résultat
équivalent, déjà produit, est disponible et peut être réutilisé. Si le résultat
est valide, il évite le recalcul. Sinon, il exécute le calcul par la voie la plus
appropriée, locale ou distribuée, puis peut enregistrer le résultat et le
contexte nécessaires à une réutilisation future.

La validité doit prendre en compte au minimum :
- les entrées exactes ou la règle d'équivalence retenue ;
- la version de l'algorithme et ses dépendances ;
- les paramètres, la précision et les contraintes de sortie ;
- l'environnement d'exécution lorsque celui-ci influence le résultat ;
- la provenance, l'intégrité et le niveau de confiance du résultat.

Une similarité sémantique ne doit jamais être présentée comme une égalité exacte.
Les résultats approchés, probabilistes ou générés doivent être étiquetés et
validés selon leur propre contrat.

La mémoire peut être hiérarchique (mémoire vive, stockage local persistant,
ressources distribuées), mais cette organisation reste une décision technique à
mesurer, pas une architecture déjà arrêtée. La réutilisation doit tenir compte
du coût de calcul, de recherche, de transfert, de stockage, de fraîcheur et de
confidentialité.

## 4. Bibliothèque de Babel

La Bibliothèque de Babel est une idée fondatrice distincte du calcul résiduel,
mais les deux doivent pouvoir coopérer.

L'intention confirmée combine :
- un espace universel dans lequel les informations peuvent être identifiées ;
- des adresses permettant de retrouver et de référencer les éléments ;
- des caractéristiques, métadonnées et relations permettant de les classer,
  rechercher et taguer ;
- un mécanisme permettant, selon le type d'information et les données
  disponibles, de retrouver ou reconstruire l'élément demandé.

L'ambition exprimée est que tout puisse être retrouvé et tagué dans cette
bibliothèque. L'analogie de l'adresse ordinale (par exemple un élément situé
« en deuxième ») fait partie des intuitions historiques.

Les conversations d'août 2026 retrouvées depuis `state.db.bak` précisent déjà
le mécanisme à haut niveau : reconstruire un fichier à partir d'une adresse ou
d'un identifiant, apprendre des résultats apportés par le réseau et éviter de
refaire un calcul lorsqu'une réponse valide est déjà connue. Le fondateur a
aussi demandé une expérience avec 500 à 1 000 réponses de référence, une
reconstruction séquentielle de gros fichiers et une comparaison économique
avec un cloud classique.

Une note iCloud ajoute la dimension du **calcul symbiotique** : le temps est un
repère statistique, pas le moteur conceptuel ; l'approche est architecturale et
s'appuie sur les capacités CPU/GPU déjà présentes. Le terme « symbiotique » est
explicite. Les interprétations proposées ensuite par Perplexity — contraintes,
relaxation, états stables — restent des hypothèses à vérifier, pas la définition
technique du fondateur. Ces sources et distinctions sont consignées dans
`docs/prototypes/BABEL-HISTORICAL-RECOVERY-2026-11-22.md`.

Le mécanisme est donc décrit à haut niveau ; l'algorithme d'adressage, la
reconstruction exacte, les règles d'équivalence du calcul et la validation des
connaissances distribuées restent à formaliser. Le prototype historique PRIME
est une preuve rapportée de CAS et de mémoïsation exacte, pas une implémentation
Babel disponible ou intégrée à Polygone.

**Ne pas réduire Babel à un simple hash, à un CAS, à un cache de calcul ou à un
stockage fragmenté.** Ces mécanismes peuvent être des composants, mais aucun
n'épuise à lui seul l'idée exprimée.

Règles de vérité technique :
- un hash identifie/vérifie des octets ; seul, il ne permet pas de reconstruire
  le contenu ;
- une adresse dans un espace combinatoire n'implique pas que toutes les données
  soient physiquement stockées ou retrouvables sans information supplémentaire ;
- une reconstruction générative peut être approximative et ne doit pas être
  confondue avec une restitution exacte ;
- l'indexation, le tagging, la recherche, la disponibilité des données et leur
  reconstruction sont des responsabilités à distinguer.

La recherche historique du 2026-11-14 (`docs/prototypes/BABEL-RESEARCH-2026-11-14.md`)
reste une source utile, mais sa décision ouverte `DEC-028` doit être réexaminée
à la lumière de cette clarification directe. Aucun prototype existant nommé
CAS/Fabric ne doit être rebaptisé Babel sans démontrer qu'il répond à cette
intention.

## 5. Confidentialité et sécurité transversales

La sécurité n'est pas une fonctionnalité ajoutée à la fin : elle traverse
l'identité, les données, le calcul, les échanges, le stockage, le Portal et les
services.

Polygone doit minimiser les données exposées, protéger les communications et
les ressources, limiter les métadonnées autant que possible et rendre les
frontières de confiance explicites. L'idée de filtrer ou d'interdire certains
contenus par empreintes cryptographiques sans inspecter leur contenu doit être
étudiée avec ses limites : un hash exact ne détecte pas automatiquement les
variantes ou contenus similaires, et les listes d'empreintes peuvent elles-mêmes
révéler des informations.

Aucune formule comme « zéro métadonnée », « anonyme » ou « inviolable » ne sera
utilisée sans modèle de menace et preuve correspondants.

## 6. Écosystème et économie

La vision historique comprend des services complémentaires accessibles depuis
un même environnement : stockage/Drive, communications/Msg, Hide, Mesh,
inférence distribuée/Petals, capacités Serverless/Compute, Gateway et API/SDK.
Leur ordre de livraison dépendra des fondations communes et de preuves réelles ;
leur présence dans la vision ne signifie pas qu'ils sont déjà livrés.

L'économie envisagée est hybride et fondée sur la contribution et l'accès aux
ressources, sans transformer le produit en plateforme spéculative. Le modèle
doit rester simple, compréhensible, soutenable et ne pas créer de barrière
artificielle à l'adoption. Aucun jeton financier ni mécanisme de paiement ne
doit être inventé par un agent.

## 7. Réseau intelligent, calcul adaptatif et capacités virtuelles

Le fondateur veut que le réseau lui-même apprenne à mieux calculer : décomposer un travail lorsque c'est utile, mobiliser quelques nœuds ou des dizaines/centaines selon le gain réel, essayer des stratégies alternatives, mesurer les résultats, abandonner les stratégies inefficaces et conserver les connaissances acquises. L'intelligence doit être légère, cumulative, expérimentale et autonome ; elle ne doit pas être une boîte noire sans preuves.

Il souhaite aussi exposer des capacités logiques à l'utilisateur, par exemple demander un profil de calcul de classe « RTX 4080 » sans exiger qu'une carte de ce modèle existe physiquement. Le réseau fournit progressivement les opérations et ressources nécessaires via ses nœuds. Ce profil est un contrat de capacité virtuelle, pas une fausse déclaration matérielle : seules les opérations prises en charge et les performances mesurées peuvent être promises. Les applications SDK Polygone peuvent utiliser directement cette abstraction ; les applications GPU existantes exigent une couche de compatibilité explicite.

La séparation est essentielle : **Polygone Network** fournit la découverte, la sécurité, l'orchestration, l'apprentissage et la mémoire des stratégies ; **Polygone Compute** est le produit/API qui soumet et suit les travaux ; les frameworks et adaptateurs communautaires se branchent ensuite sur le réseau. Cette direction est formalisée dans `docs/architecture/ADAPTIVE-NETWORK-INTELLIGENCE.md`.

## 8. Comment utiliser les premières versions

Un MVP ou une tranche verticale est un moyen de prouver une partie de la vision,
pas une redéfinition de Polygone. Le parcours de pool privé et de calcul batch
peut servir à valider l'identité, le réseau, les limites de ressources, le
transport, l'exécution et le Portal. Il ne doit pas exclure du modèle cible le
calcul hétérogène, la réutilisation résiduelle, Babel, les services de
confidentialité ou l'accessibilité grand public.

Chaque incrément doit donc :
1. identifier la capacité de la vision qu'il fait progresser ;
2. réutiliser les composants existants lorsqu'ils sont adaptés ;
3. séparer clairement prototype, fonctionnalité intégrée et capacité validée ;
4. préserver les autres lignées et modifications locales ;
5. produire des preuves reproductibles et mettre à jour les supports concernés.

## 9. Points encore ouverts — ne pas inventer

- L'algorithme exact d'adressage/encodage et les garanties de reconstruction de Babel.
- Les règles formelles d'équivalence, de validation et de provenance des résultats réutilisés par le calcul par connaissance.
- La définition opérationnelle de la symbiose entre le problème et le matériel, et la manière dont le temps devient une mesure statistique plutôt que le principe organisateur.
- La récupération ou la reconstruction du prototype historique PRIME ; son code n'a pas été retrouvé dans les espaces accessibles.
- La répartition précise entre calcul local, coopération LAN et réseau étendu.
- Les algorithmes et formats réellement utiles aux matériels très anciens.
- Les politiques de stockage, réplication, expiration et reconstruction de Babel.
- La forme définitive du modèle économique hybride.
- Le périmètre et l'ordre exacts des services de l'écosystème.

Ces points doivent être clarifiés un par un avec le fondateur ou résolus par des
prototypes mesurés. Ils ne justifient pas de réduire silencieusement la vision.

## 10. Sources et traçabilité

- Clarifications directes du fondateur dans la conversation du 2026-11-22.
- `Polygone-Atlas/_work/vision-long.md` et le corpus historique associé.
- `state.db.bak`, sessions `20260808_124515_c3221a18`, `20260817_171631_7283c2` et `20260821_131840_551bc6` ; voir `docs/prototypes/BABEL-HISTORICAL-RECOVERY-2026-11-22.md`.
- Bear Notes 2026-11-09 : missions fondatrice, architecture produit et UX du 2026-11-07 ; index/extraction locale dans `~/Ops/backups/icloud-selection/Polygone-additions/`.
- `docs/FOUNDER_VISION.md` et `VISION.md` des lignées antérieures.
- `docs/prototypes/BABEL-RESEARCH-2026-11-14.md` (instantané de recherche,
  à réinterpréter avec la clarification du fondateur).
- `docs/prototypes/TRACEABILITY-2026-11-14.md` (état historique des prototypes,
  pas preuve de capacités livrées).

