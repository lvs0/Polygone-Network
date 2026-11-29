# Polygone — réseau adaptatif, intelligence distribuée et capacités virtuelles

> **Direction fondatrice — 2026-11-22.** Ce document formalise la vision exprimée par le fondateur dans la conversation du 22 novembre. C'est une direction produit/architecture, pas une affirmation que ces capacités sont déjà implémentées. Les expériences doivent produire des preuves avant toute promesse de performance.

## 0. Place dans la livraison de Polygone

Ce document décrit l'évolution du **Polygone Network** à long terme. Il ne remplace
pas le périmètre du premier produit défini dans
[`POLYGONE_PRODUCT_RESET.md`](../POLYGONE_PRODUCT_RESET.md) et
[`adr/0003-premier-produit-et-evolution-du-reseau.md`](../adr/0003-premier-produit-et-evolution-du-reseau.md).

- **Compute Alpha d'abord :** pool privé de confiance, nœuds réellement appairés,
  limites hôte appliquées, tâches batch indépendantes, scheduler d'éligibilité
  déterministe, exécution isolée et résultat vérifiable.
- **Fondations à préparer dès maintenant :** télémétrie fiable, profils de capacités
  réels, contrats de workload versionnés, preuves de résultats et raisons de
  décision. Ces fondations ne doivent pas se transformer en chantier de recherche
  sans fin ni retarder le parcours Compute de bout en bout.
- **Après la preuve du parcours initial :** allocation adaptative, apprentissage de
  stratégies, work-stealing, checkpoints avancés, expérimentation concurrente,
  profils virtuels et adaptateurs GPU/framework, par incréments mesurés.

Le scheduler MVP peut être simple et déterministe. Il doit être conçu pour évoluer,
mais il ne doit pas prétendre apprendre, s'auto-optimiser ou fournir un profil
« RTX 4080 » tant que ces comportements ne sont pas démontrés par des benchmarks
reproductibles. La vision long terme est préservée ; le premier produit reste
livrable et vérifiable.

## 1. Intention

Polygone ne doit pas être un simple répartiteur de tâches entre machines. Le réseau doit devenir une **infrastructure adaptative qui apprend à mieux exécuter les travaux** à partir de ses propres observations, des contributions de ses nœuds et de ses expériences contrôlées.

À chaque demande, il doit pouvoir :

1. comprendre la nature du travail et les contraintes du résultat attendu ;
2. retrouver des données, résultats, noyaux et stratégies déjà connus ;
3. déterminer quelles parties sont parallélisables, lesquelles sont dépendantes et lesquelles ne peuvent pas être déplacées ;
4. choisir les nœuds et les capacités utiles ;
5. commencer avec une allocation raisonnable, puis augmenter, réduire ou réorganiser les ressources selon les résultats observés ;
6. comparer plusieurs stratégies lorsque le gain attendu justifie leur coût ;
7. vérifier les résultats et apprendre de la réussite, de l'échec, de la latence, de la consommation et de la qualité ;
8. réutiliser ces connaissances lors des travaux suivants.

Le réseau doit être capable de proposer des stratégies que le fondateur n'a pas explicitement décrites. Il ne doit pas attendre une instruction détaillée pour explorer les options, mais doit exposer ses hypothèses, ses mesures et les raisons de ses décisions.

### 1.1 Calcul symbiotique — concept explicite, mécanisme encore ouvert

Une note historique du fondateur (export Bear/iCloud du 2026-11-09, note
`le produ calcul c’est le temps alors prq pas crée.md`) conserve trois
corrections directes importantes :

- le temps est un **repère statistique**, pas le moteur conceptuel du calcul ;
- la piste est **architecturale**, pas une nouvelle théorie physique ;
- le CPU/GPU possède déjà les capacités matérielles de base ; le fondateur
  emploie explicitement le terme **« symbiotique »** comme indice de ce qu'il
  cherche.

Ces formulations sont `FOUNDER_EXPLICIT`. Elles ne définissent pas encore
l'algorithme. Dans cette note, les réponses générées ensuite par Perplexity
proposent contraintes, mises à jour locales, relaxation et état stable ; ce sont
des `AI_PROPOSAL`, pas une définition confirmée par le fondateur. Voir
[`BABEL-HISTORICAL-RECOVERY-2026-11-22.md`](../prototypes/BABEL-HISTORICAL-RECOVERY-2026-11-22.md)
pour la provenance et les limites.

Hypothèse de recherche à tester, sans la figer comme décision : le problème,
sa représentation et les capacités matérielles pourraient être organisés dans
une relation symbiotique où chacun contraint et oriente l'autre, plutôt que de
traduire systématiquement tout travail en une séquence fixe d'instructions.
Le réseau devrait alors choisir et adapter les représentations, les noyaux,
les partitions et les interactions selon le problème et le matériel réellement
disponible. Les solveurs de contraintes, graphes de facteurs, dataflow,
optimisation parallèle et systèmes à points fixes sont des familles à comparer,
pas des réponses déjà acceptées.

Le temps reste mesurable comme durée, latence, convergence, disponibilité ou
cadence d'observation. La formulation « repère statistique » ne supprime ni la
latence physique, ni le coût d'exécution, ni le besoin de vérifier la solution.

**Question ouverte :** quelle relation symbiotique exacte le fondateur a-t-il en
tête entre le problème, les données, le calcul et les ressources ? Ne pas
remplacer cette question par l'interprétation de l'assistant historique.

## 2. Intelligence du réseau : une boucle d'apprentissage opérationnelle

Le terme « intelligence » désigne ici une capacité d'adaptation observable, mesurable et cumulative, pas une conscience ni une boîte noire inexplicable.

### 2.1 Représentation du travail

Chaque demande devient un contrat de travail :

- entrées, sorties et critères de validité ;
- famille de calcul et opérations nécessaires ;
- précision requise et tolérances numériques ;
- dépendances et possibilités de partition ;
- mémoire, bande passante, stockage et communication estimés ;
- contraintes de confidentialité, de localisation et de disponibilité ;
- priorité, délai et budget de ressources autorisé.

Le planificateur construit un graphe de tâches (DAG lorsque les dépendances sont acycliques), mais peut aussi représenter des boucles, itérations, flux et tâches persistantes. Chaque nœud du graphe porte ses dépendances, ses coûts estimés, ses préconditions et son protocole de validation.

### 2.2 Décomposition et allocation adaptatives

Le réseau ne doit pas imposer « un calcul = un nœud » ni « un calcul = cent nœuds ». Il choisit dynamiquement :

- tâches indépendantes exécutées en parallèle ;
- partitionnement de données ou de domaines ;
- pipeline lorsque les étapes sont séquentielles ;
- réplication de données ou de modèles lorsque cela réduit les transferts ;
- partage d'un calcul lorsque la communication entre nœuds reste rentable ;
- work-stealing et rééquilibrage lorsque les nœuds progressent à des vitesses différentes ;
- exécution spéculative limitée lorsqu'un nœud est lent ou qu'une stratégie alternative mérite un essai.

Le nombre de nœuds est une variable de décision. Le réseau peut en engager quelques-uns, plusieurs dizaines ou davantage lorsque le travail est suffisamment décomposable et que le gain attendu dépasse le coût de coordination. Il doit aussi savoir refuser le parallélisme inutile : une tâche séquentielle, très dépendante ou dominée par les transferts ne devient pas plus rapide parce qu'on lui ajoute des machines.

Quand le mesh est petit ou qu'un nœud est faible, Polygone ne doit pas lui envoyer aveuglément la tâche entière. Il estime d'abord la mémoire et le coût, puis découpe le travail en lots bornés avec checkpoints si la tâche le permet. Si elle ne peut pas être partitionnée efficacement, il l'exécute séquentiellement, la met en attente ou demande davantage de capacité plutôt que de saturer l'hôte.

L'augmentation des nœuds se fait par paliers : mesure d'une petite allocation, observation du débit utile, du temps de communication, des retards et des échecs, puis extension si le rendement marginal reste positif. Les sous-tâches peuvent être regroupées, subdivisées, migrées ou abandonnées avec reprise depuis un checkpoint.

### 2.3 Expérimentation et amélioration

Le réseau maintient un laboratoire de stratégies : variantes d'algorithmes, tailles de partitions, placements, ordonnancements, granularités, niveaux de réplication et choix de noyaux matériels.

Pour chaque expérience, il enregistre :

- hypothèse et stratégie testée ;
- données de test et conditions matérielles ;
- versions de code, dépendances et paramètres ;
- résultat et validation indépendante ;
- temps utile, latence, débit, CPU/GPU, RAM/VRAM, réseau, stockage et énergie ;
- coût de coordination et taux de travail perdu ;
- incertitude, limites et conditions dans lesquelles la stratégie est valable.

L'apprentissage peut commencer par un portefeuille de stratégies et des méthodes de sélection en ligne (par exemple bandits contextuels ou optimisation bayésienne), puis évoluer vers des modèles plus riches si les données le justifient. Il apprend des résultats réels, pas des récompenses auto-déclarées par un nœud.

Une stratégie n'est promue que si elle bat une baseline sur des benchmarks reproductibles et reste correcte. Les nouvelles stratégies sont d'abord testées en sandbox, en mode shadow ou sur une petite fraction de tâches non critiques. L'échec est une observation utile, pas une preuve de progrès en soi.

### 2.4 Intelligence collective et mémoire du réseau

Chaque nœud peut contribuer des observations et des résultats. Le réseau agrège les connaissances utiles sans confondre :

- résultat exact et résultat approximatif ;
- calcul déterministe et calcul stochastique ;
- performance observée et performance estimée ;
- expérience réussie et hypothèse non vérifiée ;
- contribution déclarée et contribution validée.

Les résultats réutilisables sont liés à leur contrat d'équivalence (entrées, version d'algorithme, paramètres, précision, dépendances et environnement pertinent). Les connaissances de planification sont contextualisées par la famille de calcul et le profil matériel : une stratégie gagnante sur une machine ne devient pas automatiquement optimale partout.

## 3. Capacités virtuelles et accélérateur logique

### 3.1 Principe

L'utilisateur ne devrait pas avoir à raisonner en permanence sur la topologie physique du réseau. Il peut demander un niveau de service ou un profil logique de capacité, par exemple un profil d'accélérateur de classe « RTX 4080 ».

Ce profil représente un **contrat de capacité demandé**, pas la présence d'une carte RTX 4080 physique. Il décrit les opérations prises en charge, les limites de mémoire logique, la précision, les formats, les performances cibles mesurées et les garanties de service. Polygone peut alors fournir progressivement les ressources réellement nécessaires, sur un ou plusieurs nœuds, selon les opérations et le budget.

L'analogie avec une machine virtuelle est utile pour l'abstraction, mais le mécanisme n'est pas une simple VM : la ressource est élastique, distribuée, et peut être exécutée par différents backends physiques.

### 3.2 Contrat de capacité

Un profil virtuel doit annoncer explicitement :

- capacités d'opérations et formats réellement compatibles ;
- capacité logique disponible et capacité actuellement réservée ;
- précision et tolérances ;
- débit/latence cibles lorsqu'ils sont mesurés ;
- règles de dépassement, file d'attente et réduction de service ;
- garanties de confidentialité, d'isolation et de disponibilité.

La capacité logique ne peut pas être illimitée : chaque opération doit être admise selon les ressources physiques et les réservations réellement disponibles. Le runtime peut allouer au fil de l'eau, paginer, répartir, fusionner ou planifier, mais il ne doit jamais promettre de la VRAM, une bande passante ou une instruction matérielle qui n'existe pas.

### 3.3 Compatibilité logicielle

Il faut distinguer deux parcours :

1. **Applications intégrées au SDK Polygone :** elles utilisent une API de capacité logique et laissent le réseau choisir les backends.
2. **Applications existantes conçues pour un GPU spécifique :** elles ne peuvent être prises en charge que via une couche de compatibilité qui implémente les API/opérations nécessaires. Les appels non pris en charge doivent être détectés et signalés ; Polygone ne doit pas faire croire au système qu'un vrai périphérique ou pilote existe.

Une demande « RTX 4080 » peut donc être satisfaite pour un travail donné sans disposer d'une telle carte si les opérations sont compatibles et si le réseau fournit les performances/ressources nécessaires. Cela ne signifie pas que Polygone émule universellement une RTX 4080 ni qu'il peut garantir les mêmes performances sur tous les calculs.

## 4. CPU distribué face au GPU

Plusieurs CPU performants peuvent égaler ou dépasser un GPU sur certaines familles de calcul, notamment lorsque le travail est très parallèle, répartissable, peu dépendant de la mémoire à très haute bande passante et que la communication reste faible. Pour ces cas, une bonne décomposition, des noyaux optimisés et un placement judicieux peuvent rendre un parc de machines très efficace.

Ce n'est pas une équivalence générale. Les GPU modernes ont des unités spécialisées, une bande passante mémoire élevée et des chemins d'exécution qui ne sont pas recréés gratuitement par l'ajout de CPU. Les tâches très synchronisées, les petits lots, les opérations nécessitant une API propriétaire ou les calculs dominés par les transferts peuvent rester nettement plus lents sur un cluster CPU.

Polygone doit comparer les résultats par famille de tâches et annoncer la qualité réellement obtenue : exactitude, tolérance numérique, débit, latence, coût et disponibilité. « Même résultat » ne veut pas automatiquement dire « même temps d'exécution ».

## 5. Séparation des couches produit

### Polygone Network — l'infrastructure intelligente

- identité, découverte et réputation vérifiable des nœuds ;
- graphe de capacités et de topologie ;
- sécurité, sandbox, contrôle d'accès et confidentialité ;
- transport, orchestration, placement, équilibrage et reprise ;
- collecte de télémétrie et apprentissage de stratégies ;
- registre des expériences, résultats et preuves ;
- allocation et comptabilité des ressources réellement consommées.

### Polygone Compute — le produit de calcul

- interface/API où l'utilisateur soumet un travail ;
- sélection d'un objectif ou profil de capacité logique ;
- admission, suivi, progression et résultat ;
- explication du niveau de service fourni et de ses limites ;
- facturation/contribution selon le modèle hybride retenu.

### Frameworks et intégrations communautaires

Les frameworks, SDK, runtimes et adaptateurs sont des couches branchées sur le réseau. Ils traduisent les demandes d'un écosystème logiciel vers les contrats de capacité Polygone. Ils ne définissent pas le réseau lui-même. Les adaptateurs officiels du fondateur et les extensions communautaires doivent respecter les mêmes contrats et tests de conformité.

### Babel et calcul par connaissance

Babel (adressage, stockage et reconstruction), le calcul par connaissance (réutilisation de résultats valides) et le planificateur adaptatif sont complémentaires mais distincts :

- Babel rend les données adressables et reconstructibles ;
- le calcul par connaissance évite de refaire un travail déjà résolu de façon équivalente ;
- le planificateur adaptatif décide comment exécuter le travail qui reste.

## 6. Garde-fous non négociables

- La machine hôte garde la priorité : aucun travail ne doit compromettre son usage normal, sa batterie, sa température, sa mémoire ou sa stabilité.
- Les optimisations système de l'hôte (gouverneur CPU, ZRAM, ordonnanceur disque, etc.) sont proposées pendant la configuration, expliquées et activées uniquement avec opt-in ; elles restent réversibles.
- L'utilisateur contrôle le partage, ses limites, les plages d'activité et la révocation ; la veille réelle suspend les calculs du nœud.
- Les expériences sont isolées, bornées en durée, ressources et permissions ; aucun code non fiable ne s'exécute avec les droits de l'hôte.
- Les données privées ne sont pas utilisées pour entraîner ou partager un modèle sans autorisation explicite et contrat adapté.
- Chaque décision de scheduling et chaque promotion de stratégie sont auditables et réversibles.
- Les résultats sont vérifiés selon le niveau de confiance requis ; les nœuds ne peuvent pas se valider eux-mêmes.
- Le réseau privilégie le rendement utile net, pas le nombre de nœuds, le nombre d'agents ou la quantité de tâches lancées.
- Aucune promesse d'équivalence GPU, de performance ou de sécurité sans benchmark et preuve correspondants.

## 7. Plan de recherche et de réalisation

### NI-0 — Contrats et observabilité

Définir `WorkloadContract`, `CapabilityProfile`, `TaskGraph`, `ExecutionPlan`, `NodeObservation`, `ResultEvidence` et `StrategyRecord`. Instrumenter les mesures utiles et les raisons de décision.

### NI-1 — Scheduler adaptatif CPU

Sur un ensemble de tâches déterministes et parallélisables, comparer 1, 2, 4, 8 et davantage de workers ; mesurer l'efficacité parallèle, les communications, le coût de coordination et les points de saturation. Inclure des tâches volontairement non parallélisables pour apprendre à ne pas distribuer inutilement.

### NI-2 — Réallocation et stratégies concurrentes

Ajouter work-stealing, checkpoints, rebalancement et exécution spéculative bornée. Vérifier que le coût des stratégies alternatives ne dépasse pas le gain attendu.

### NI-3 — Laboratoire d'apprentissage

Construire une baseline, une sélection contextuelle de stratégies, une mémoire d'expériences et une promotion par preuve. Tester sur des benchmarks tenus à l'écart de l'apprentissage pour éviter le surajustement.

### NI-4 — Profils de capacité virtuelle

Exposer les profils logiques par SDK ; implémenter un premier backend CPU distribué et un backend GPU réel lorsqu'il existe. Définir le contrat de compatibilité avant de prétendre prendre en charge un framework existant.

### NI-5 — Adaptateurs et Compute

Brancher les premiers frameworks communautaires et l'expérience Compute/Portal, avec affichage clair du profil demandé, du profil servi, de la progression, de la précision et des limites.

### NI-6 — Réseau hétérogène et ouverture

Ajouter progressivement GPU, accélérateurs, architectures CPU différentes, stockage et réseau ; valider les profils de capacité sur plusieurs machines physiques et systèmes d'exploitation.

## 8. Critères de réussite

Le réseau est réellement adaptatif quand les tests démontrent qu'il sait :

- choisir une allocation plus petite lorsqu'elle est optimale ;
- augmenter les workers uniquement lorsque le gain net est mesuré ;
- détecter un calcul non parallélisable et ne pas le surdistribuer ;
- changer de stratégie après une dégradation ou un échec ;
- reprendre sans perdre les résultats déjà validés ;
- choisir des profils CPU/GPU différents selon le workload ;
- améliorer durablement ses résultats sur un benchmark indépendant ;
- expliquer les décisions et fournir des traces reproductibles.

Le réseau n'a pas besoin d'être une boîte noire pour être léger ou intelligent. Le moteur de décision peut rester compact ; la complexité se trouve dans les contrats, les observations, les tests et la mémoire des stratégies, pas dans un modèle gigantesque obligatoire.

## 9. Décisions encore ouvertes

- Quelles familles de calcul constituent les premiers benchmarks ?
- Quel niveau de précision et d'équivalence le contrat autorise-t-il selon les workloads ?
- Quel runtime virtuel cibler en premier : SDK Polygone natif ou compatibilité d'un framework existant ?
- Quelles informations d'expérience peuvent être partagées entre nœuds sans révéler les données du workload ?
- Quel niveau de réplication est rentable pour les modèles et les jeux de données ?

Aucune de ces questions ne bloque la réalisation de NI-0 et NI-1 sur des workloads de test contrôlés.

## Preuve fondatrice : pas de nœuds cachés

Une note du 5 avril 2026 explore brièvement des agents « fantômes » utilisant des ressources libres sur d'autres PC, puis le fondateur rejette explicitement cette piste comme irrespectueuse et « un peu trop ». Cette auto-correction est une contrainte, pas une approbation.

En conséquence, Network ne doit jamais enrôler, masquer ou exploiter un appareil sans opt-in explicite de son propriétaire. Le service doit annoncer sa présence, ses ressources partagées, ses limites, son activité et un arrêt immédiat. Voir docs/knowledge/FOUNDER-EVIDENCE-BATCH-003.md, E-010.
