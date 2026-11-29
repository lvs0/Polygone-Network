# POLYGONE — Product Reset & Execution Constitution

> **Décision produit du 2026-11-21, portée clarifiée le 2026-11-22.** Ce document
> fixe le premier produit et son périmètre de lancement : Polygone Compute dans un
> pool privé de confiance. Il ne limite pas l'identité ni l'ambition à long terme
> de Polygone, définies dans
> [FOUNDER-DIRECTION-2026-11-22.md](FOUNDER-DIRECTION-2026-11-22.md).

Version : 1.1 · Date : 21 novembre 2026 · Statut : **PLAN DE TRANCHE MVP — subordonné à la direction fondatrice du 2026-11-22**
Public : tous les agents de code, de recherche, les designers, relecteurs et mainteneurs travaillant sur Polygone.
Propriétaire : le propriétaire du projet.
Résultat attendu : livrer **un** vrai produit utilisable au lieu de continuer à étendre un écosystème non validé.

> **Portée clarifiée le 2026-11-22 :** lire la direction fondatrice pour l'identité
> à long terme, puis appliquer ce document pour le premier produit. Le pool privé
> Compute n'est pas une simple option de validation : c'est le premier produit et
> le premier modèle de distribution explicitement décidés. Les capacités réseau
> adaptatives, Babel, le calcul résiduel et les autres services étendent cette base
> par étapes ; ils ne doivent pas retarder le parcours MVP. Les règles de
> préservation, de preuve, de sécurité et de livraison de ce document restent
> applicables.
>
> Transcrit dans le dépôt le 2026-11-21 ; portée clarifiée le 2026-11-22.

---

## 0. Instruction à chaque agent — à lire avant toute action

Ce document est l'autorité de portée et d'exécution pour le premier produit Polygone Compute. Lisez-le entièrement avant d'inspecter des tâches, de proposer un changement d'architecture MVP ou d'écrire du code. Pour l'identité et l'architecture à long terme, lisez aussi `FOUNDER-DIRECTION-2026-11-22.md`.

Le projet est délibérément réorienté. Ne traitez pas chaque ancien document de vision, manifeste, carte produit, plan de jeton, protocole spéculatif ou proposition d'agent comme une exigence. Le travail existant est un actif à inspecter et réutiliser, pas un mandat pour préserver chaque idée.

En cas de conflit, appliquez cette précédence en respectant le périmètre de chaque source :

1. Les décisions explicites les plus récentes du propriétaire : `FOUNDER-DIRECTION-2026-11-22.md` pour la vision à long terme ; ce document et l'ADR-0003 pour le périmètre du premier produit.
2. Les ADR explicitement acceptés après ces décisions, dans leur périmètre déclaré.
3. L'implémentation et les tests actuels, comme preuve de ce qui fonctionne réellement — jamais comme preuve qu'une ambition non implémentée a été abandonnée.
4. Les anciens documents canoniques, spécifications, manifestes, feuilles de route et brainstorms.
5. Les propositions générées par des agents et les rapports d'état non vérifiés.

Ne supprimez pas les anciens documents ou branches simplement parce qu'ils entrent en conflit. Marquez-les comme historiques ou supersédés, préservez leur travail technique utile, et mettez à jour l'index documentaire pour qu'il existe une seule source de vérité claire.

### Autorité sur la source du code — clarification importante du propriétaire

Le propriétaire du projet a clarifié que **Polygone Real est la dernière version de Polygone**, et qu'un **autre exemplaire de travail Polygone** existe aussi sur son PC. Le dépôt public `lvs0/Polygone` inspecté pendant la recherche pour ce document est un **instantané public plus ancien** ; ce n'est pas la source de vérité actuelle et il ne doit pas être traité comme l'implémentation la plus récente.

Appliquez ces règles avant de toucher au code :

1. Localisez et inspectez d'abord Polygone Real. Traitez-le comme la base d'implémentation la plus récente désignée par le propriétaire, tout en vérifiant son build, ses tests et son comportement runtime réels.
2. Localisez et inspectez l'autre exemplaire de travail Polygone sur le PC du propriétaire. Son chemin et son nom exacts doivent être découverts sur la machine ; ne les devinez pas. Il peut contenir du travail, des fonctionnalités ou des correctifs utiles qui n'ont pas été intégrés à Polygone Real.
3. Comparez les deux espaces de travail locaux, leurs historiques/remotes/branches Git, les modifications non commitées, les stashes, les tags et les sauvegardes. Préservez les deux avant toute intégration. Réconciliez le travail utile délibérément ; n'écrasez aucun des deux arbres et ne faites pas de fusion aveugle.
4. N'inspectez tout autre espace de travail Polygone privé ou archivé que pour récupérer une implémentation ou une documentation unique et utile. Ne laissez pas un projet plus ancien ou un rapport d'état généré supplanter la lignée la plus récente confirmée par le propriétaire.
5. Traitez le dépôt public `lvs0/Polygone` comme une référence publique historique uniquement, sauf si le propriétaire l'identifie plus tard explicitement comme cible active. Ne poussez pas, ne publiez pas, ne fusionnez pas dedans et ne remplacez pas son contenu dans le cadre de ce reset sans autorisation explicite.
6. Consignez les chemins absolus et les hashes de commit découverts pour Polygone Real et l'autre copie locale dans le rapport de baseline. Sélectionnez Polygone Real comme base d'intégration par défaut, sauf preuve directe que le propriétaire a depuis désigné une cible plus récente ; portez le travail utile de la seconde copie par changements contrôlés et testés.

C'est un fait fourni par le propriétaire sur ce qui est le plus récent, pas la preuve que chaque fonctionnalité de Polygone Real est terminée. Le comportement courant doit toujours être démontré par des builds propres, des tests et des exécutions réelles.

Ne lancez pas une autre boucle d'audit large. Faites **un** inventaire de baseline borné, choisissez la lignée d'implémentation la plus solide, puis construisez le premier parcours utilisateur complet. La recherche n'est utile que lorsqu'elle change une décision produit ou d'ingénierie. Ne continuez pas à chercher au lieu de livrer.

Le produit n'est pas terminé parce qu'un module existe, que le nombre de tests est élevé, qu'un tableau de bord est soigné ou qu'un document affirme qu'une fonctionnalité est implémentée. Une fonctionnalité n'est complète que lorsqu'un utilisateur peut l'utiliser de bout en bout et que le comportement est démontré par des tests reproductibles ou une exécution réelle.

---

## 1. La décision : ce que Polygone devient

### 1.1 Définition du produit

Polygone est un **pool de calcul pair-à-pair auto-hébergé** qui permet à des développeurs et à de petites équipes techniques d'exécuter des tâches batch indépendantes sur des ordinateurs qu'ils contrôlent ou auxquels ils font explicitement confiance.

Un utilisateur crée un pool privé, ajoute des machines, choisit exactement quelle part de chaque machine peut être partagée, soumet une charge de travail, la regarde s'exécuter sur un worker éligible, et récupère le résultat depuis une interface cohérente : **Polygone Portal**.

Le premier produit est **Polygone Compute**. Le premier modèle de distribution est un **pool privé de confiance**, pas un marché public anonyme.

Promesse produit :

> Transformez les ordinateurs que vous possédez déjà ou auxquels vous faites confiance en un seul pool simple et contrôlable pour exécuter du travail batch répétable.

Premier résultat utilisateur :

Un développeur peut ajouter une seconde machine Linux à un pool, soumettre un job batch d'exemple depuis Portal, faire exécuter ce job sur la seconde machine dans les limites de ressources fixées par le propriétaire, et récupérer un résultat vérifiable — sans avoir à se connecter manuellement au worker en SSH ni à comprendre la pile réseau interne.

C'est le premier produit. Tout le reste est secondaire jusqu'à ce que cela fonctionne de manière fiable.

### 1.2 À qui il s'adresse d'abord

Adopteur précoce principal : un développeur indépendant, une petite équipe logicielle, un chercheur technique ou un auto-hébergeur qui :

- dispose déjà d'au moins deux machines Linux x86-64 (PC de bureau, stations de travail, mini PC ou serveurs) ;
- a du travail batch gourmand en CPU ou parallélisable de façon embarrassante, divisible en tâches indépendantes ;
- veut utiliser la capacité disponible sans exploiter Kubernetes ni écrire un ordonnanceur maison ;
- est à l'aise pour tester un logiciel précoce et fournir un retour direct ;
- peut d'abord travailler dans un groupe privé de machines dont les opérateurs se connaissent et se font confiance.

C'est un public de départ volontairement étroit. Ce n'est pas l'affirmation que ce groupe a déjà été validé. Les agents doivent le valider par de vraies conversations et un usage répété, pas en inventant des personas ou en supposant une demande large.

### 1.3 Le problème initial

Les petites équipes techniques ont souvent de la capacité de calcul répartie sur plusieurs machines, mais l'utiliser comme un seul pool exige des scripts manuels, du SSH, des files d'attente ad hoc, des transferts de fichiers fragiles et une logique de retry personnalisée. Les orchestrateurs généralistes existants peuvent être puissants mais apportent une complexité opérationnelle disproportionnée pour un petit pool de confiance.

Le travail initial de Polygone est de supprimer cette friction pour une classe précise de charges : **des tâches batch indépendantes et redémarrables**.

### 1.4 Pourquoi c'est le bon premier wedge

La vision large précédente combinait communications privées, cryptographie post-quantique, cloud décentralisé, inférence distribuée, orchestration d'agents, marketplace, économie de jetons, identité et un écosystème de produits. Ce sont peut-être des directions intéressantes, mais elles créent trop d'inconnues couplées pour un premier lancement.

Un pool de calcul batch de confiance est la tranche verticale la plus utile en premier parce que :

- elle démontre du travail réel circulant entre des machines physiques ;
- elle tolère des secondes ou des minutes de latence d'ordonnancement et de réseau ; elle n'a pas besoin de latence interactive, token par token ;
- les tâches indépendantes peuvent être retentées et ordonnancées séparément ;
- le premier pool peut fonctionner sans marché public, sans fournisseurs anonymes, sans jeton ni système de gouvernance complexe ;
- il est possible de valider le cœur du produit avec deux à dix machines avant de résoudre l'échelle d'un réseau global ;
- elle préserve un chemin crédible vers le calcul public, les charges GPU et l'inférence distribuée plus tard.

Le modèle de tâche de Golem décrit cette classe de travail comme du batch : l'application divise un problème en fragments indépendants, les ordonnance sur des fournisseurs et combine leurs résultats. Sa documentation fournisseur précise aussi qu'un fournisseur peut ne recevoir aucun travail s'il n'y a pas de demande correspondante. C'est pourquoi Polygone doit d'abord prouver un flux utile dans un pool connu au lieu de tenter de lancer une marketplace anonyme à deux faces dès le premier jour. [R1][R2]

### 1.5 Ce que Polygone n'est pas, pour cette version

Les éléments suivants ne sont explicitement pas des objectifs de première version :

- un cloud public anonyme généraliste ;
- un remplacement d'AWS, GCP, Azure, Akash ou Golem ;
- une marketplace GPU publique avec capacité ou disponibilité garanties ;
- de l'inférence LLM distribuée à faible latence ;
- la découpe d'un modèle 70B/176B sur des machines grand public via l'Internet public ;
- l'entraînement de grands modèles sur des ordinateurs domestiques peu fiables ;
- un système d'exploitation décentralisé universel ;
- un messager privé comme produit principal ;
- un jeton financier, une cotation en bourse, une DAO ou une tokenomics spéculative ;
- une promesse de sécurité de bout en bout résistante au quantique pour chaque composant ;
- l'exécution de code arbitraire non fiable sur les ordinateurs d'inconnus.

Ces idées ne sont ni déclarées impossibles ni abandonnées définitivement. Elles sont retirées du chemin critique jusqu'à ce que le premier produit soit démontrablement utile.

---

## 2. Structure produit et nommage

Polygone a une seule surface produit et un petit nombre de composants techniques nécessaires.

| Nom | Responsabilité | Statut première version |
|---|---|---|
| **Polygone Portal** | Interface utilisateur principale : créer des pools, ajouter des nœuds, soumettre des jobs, voir l'état et récupérer les résultats | Doit être livré |
| **Polygone Node** | Service local installé sur une machine participante ; rapporte les capacités et exécute le travail approuvé | Doit être livré |
| **Polygone Core** | Identité, appartenance au pool, types de protocole, cycle de vie et fondations partagées | Réutiliser et stabiliser |
| **Polygone Network** | Découverte, communication pair authentifiée, contrôle des tâches et transfert d'artefacts | Doit être livré pour les pools privés |
| **Polygone Scheduler** | Sélectionne un worker éligible, crée un bail et suit l'état de la tâche | Doit être livré |
| **Polygone Runner** | Démarre et supervise une charge isolée sous des limites définies par l'hôte | Doit être livré pour l'alpha de confiance |
| **Polygone Job SDK / CLI** | Permet aux développeurs de soumettre des jobs et d'inspecter les résultats sans Portal pour l'automatisation | Version minimale |
| **Polygone Ledger** | Registre durable de l'usage, de la comptabilité des ressources et de la contribution au pool | Comptabilité d'usage seulement ; pas de paiement |
| **Polygone Marketplace** | Mise en relation publique de la demande et de l'offre indépendante | Phase ultérieure |
| **Polygone Petals** | Inférence de modèles distribuée | Recherche / phase ultérieure |
| **Polygone Brain** | Orchestration de haut niveau et coordination d'agents | Phase ultérieure ; non requis pour Compute Alpha |
| **Polygone Msg** | Produit de communications privées | Produit futur séparé ; pas l'histoire de lancement |

Le Portal n'est pas une page marketing ni un tableau de bord décoratif. C'est la surface de contrôle réelle du produit qui fonctionne. Le site public peut expliquer le produit et pointer vers les téléchargements et la documentation, mais il ne doit pas être confondu avec Portal.

---

## 3. Le premier parcours utilisateur complet

La première version doit supporter ce flux complet sans intervention manuelle cachée.

### 3.1 Créer un pool

1. L'utilisateur ouvre Polygone Portal en local ou via le déploiement Portal auto-hébergé supporté.
2. L'utilisateur crée un nouveau pool privé.
3. Polygone crée ou charge une identité cryptographique locale.
4. L'utilisateur reçoit un lien d'invitation ou un code d'appairage à usage unique / QR code pour ajouter un autre appareil.
5. L'interface explique que les membres de ce pool sont des pairs de confiance et qu'un worker peut inspecter les données nécessaires à l'exécution d'une tâche.

Aucun système de compte public n'est requis pour la première alpha. Évitez d'introduire une identité hébergée, des comptes cloud ou des bases d'utilisateurs centrales sauf si le code existant rend un petit composant réellement nécessaire.

### 3.2 Ajouter un worker

1. L'utilisateur installe Polygone Node sur une seconde machine Linux supportée.
2. Le nœud rejoint le pool par appairage explicite.
3. Le nœud rapporte l'architecture CPU, le nombre de cœurs/threads, la mémoire disponible, le disque disponible, les capacités GPU optionnelles, la joignabilité réseau, le support runtime et la disponibilité courante.
4. L'opérateur fixe le budget de ressources autorisé et le planning.
5. Portal affiche le nœud en ligne seulement après qu'il s'est réellement connecté et a terminé le handshake de santé.

Un nœud simulé ne doit jamais être affiché comme un vrai nœud en ligne. Les fixtures de démonstration doivent être visiblement étiquetées comme données de démo.

### 3.3 Configurer les limites de contribution

Le propriétaire du nœud garde le contrôle. La première version doit supporter au minimum :

- activer / mettre en pause / arrêter le partage ;
- quota CPU maximum ou concurrence worker ;
- mémoire maximum par job et mémoire totale autorisée pour Polygone ;
- allocation de disque temporaire maximum ;
- fenêtre horaire quotidienne optionnelle ;
- nombre maximum de jobs concurrents ;
- nettoyage automatique après la fin d'un job.

L'interface doit clairement montrer la différence entre la capacité matérielle et la capacité réellement mise à disposition de Polygone. Ne jamais laisser entendre qu'une machine contribue alors que son nœud est arrêté ou en pause.

### 3.4 Soumettre un job

Un utilisateur soumet un job batch via Portal ou la CLI. Le job a :

- une image ou un paquet de charge nommé et immuable, identifié par un digest de contenu ;
- une spécification de job versionnée ;
- des fichiers d'entrée ou des références d'entrée immuables ;
- un ensemble de tâches ou shards indépendants ;
- des exigences CPU, mémoire, disque, timeout et concurrence ;
- une politique réseau explicite (désactivée par défaut) ;
- une politique de retry bornée par un nombre maximum de tentatives ;
- un contrat de sortie et des chemins de sortie attendus.

Pour la première version, livrez deux charges d'exemple maintenues :

1. transformation batch de fichiers/images avec des données d'exemple non sensibles ;
2. benchmark parallèle gourmand en CPU ou transformation de jeu de données avec chunks indépendants et une étape d'agrégation.

Au moins un exemple doit être assez réaliste pour qu'un développeur extérieur puisse l'adapter à une vraie tâche. Évitez de dépendre d'un faux benchmark qui n'existe que pour faire paraître un tableau de bord occupé.

### 3.5 Ordonnancer et exécuter

1. Le scheduler filtre les workers par appartenance au pool, compatibilité runtime, ressources disponibles et politique du propriétaire.
2. Le scheduler loue une tâche à un worker éligible.
3. Le worker acquitte le bail avant de commencer.
4. Le worker récupère la charge immuable et les entrées sur un canal authentifié et chiffré.
5. Le runner exécute sous des limites de ressources et une politique de sandbox explicites.
6. Le worker envoie des heartbeats et des événements de progression.
7. Le worker renvoie les fichiers de sortie, le code de sortie, des logs bornés et les mesures de ressources.
8. Le demandeur valide le contrat de sortie et les hashes de contenu.
9. Les états de tâche et de job sont persistés et visibles dans Portal.
10. Les données temporaires sont supprimées selon la politique de rétention configurée.

### 3.6 Récupérer et comprendre le résultat

Un utilisateur peut voir :

- quel worker a exécuté chaque tâche ;
- quand elle a été mise en file, assignée, démarrée et terminée ;
- si elle a réussi, échoué, expiré, été annulée ou retentée ;
- le code de sortie et une raison d'échec lisible ;
- le temps CPU, la mémoire pic, les octets transférés et la durée d'exécution lorsqu'ils sont disponibles ;
- les fichiers de résultat et leurs checksums ;
- si l'intégrité a été vérifiée et ce que cette vérification signifie réellement.

N'appelez pas un checksum une preuve de calcul correct. Il prouve que l'artefact reçu correspond au hash utilisé pour le transfert ou le stockage. La vérification de correction exige un mécanisme séparé, comme une exécution de référence déterministe, un calcul répliqué ou un vérificateur spécifique à la charge.

---

## 4. Modèle de charge de travail et d'exécution

### 4.1 Le batch d'abord

Le premier type de charge est le batch, pas un service de longue durée ni une requête d'inférence interactive.

Un job se compose d'une ou plusieurs tâches indépendantes. Chaque tâche devrait être :

- bornée en temps d'exécution ;
- indépendante des autres autant que possible ;
- redémarrable ou sûre à retenter ;
- explicite sur ses entrées et sorties ;
- reproductible à partir d'une charge et d'une référence d'entrée épinglées.

Cela rend l'ordonnancement, le retry et la gestion d'échec traitables. La documentation officielle de Golem utilise le même modèle de job découpé : des fragments indépendants sont ordonnancés vers des workers et le demandeur combine les résultats individuels. [R1]

N'implémentez pas d'orchestration DAG arbitraire sophistiquée dans la première version. Un batch plat plus une étape d'agrégation optionnelle suffit.

### 4.2 Machine à états du job

Persistez les transitions d'état. Machine à états minimale :

`CREATED → VALIDATING → QUEUED → LEASED → ACCEPTED → RUNNING → SUCCEEDED`

Alternatives terminales :

`FAILED`, `CANCELLED`, `EXPIRED`.

Chemin de retry :

`RUNNING → RETRY_WAIT → QUEUED`.

Chaque transition doit être validée. Une tâche ne doit pas devenir `SUCCEEDED` simplement parce que le worker s'est déconnecté après avoir envoyé une réponse partielle. Gardez l'historique des tentatives séparé de l'identité logique de la tâche.

### 4.3 Baux, heartbeats et reprise

- Chaque assignation a un identifiant de bail unique et une expiration.
- Un worker doit acquitter explicitement une assignation.
- Les heartbeats mettent à jour la liveness mais ne prouvent pas seuls une progression utile.
- À l'expiration du bail, le scheduler marque la tentative comme perdue et décide si un retry est sûr.
- Le propriétaire d'un job peut annuler du travail en file ou en cours.
- Une livraison en double ne doit pas créer de résultats logiques en double.
- Les délais de retry utilisent un backoff exponentiel borné avec jitter pour les seules défaillances transitoires.
- Le nombre de retries et les échéances totales de job sont finis.
- Les erreurs permanentes (charge invalide, ressources insuffisantes, permissions, entrée invalide) échouent vite au lieu d'être retentées indéfiniment.

Utilisez des clés d'idempotence pour les opérations mutantes et des identifiants de tâche stables. Les systèmes distribués ne peuvent pas promettre à la légère une exécution « exactement une fois » ; l'implémentation doit rendre les retries sûrs et les tentatives en double visibles. AWS décrit les jetons d'idempotence comme un moyen central de donner le même effet à des requêtes répétées, et recommande un backoff borné pour les défaillances transitoires. [R6][R7]

### 4.4 Intégrité du résultat

Minimum :

- hasher chaque artefact téléversé/téléchargé avec un digest moderne ;
- lier le résultat au pool ID, job ID, task ID, attempt ID et digest de charge ;
- authentifier l'identité du worker qui rapporte le résultat ;
- persister un manifeste des sorties et des checksums ;
- rejeter les chemins de sortie manquants, malformés ou inattendus.

Plus tard :

- exécuter des tâches déterministes sélectionnées sur deux workers indépendants et comparer ;
- ajouter des validateurs spécifiques à la charge ;
- explorer le calcul vérifiable seulement si un cas d'usage réel justifie le coût.

Ne vantez jamais une résistance byzantine ni une vérification de résultat sans confiance avant de l'avoir implémentée et testée indépendamment.

---

## 5. Confiance, sécurité et vie privée

La sécurité est une capacité produit, pas un adjectif marketing. Polygone doit énoncer ce qu'il protège, ce qu'il ne protège pas et quelles garanties de version sont actives.

### 5.1 Modèle de confiance de l'alpha

La première alpha est un pool privé de confiance. Un membre du pool est explicitement invité et accepté par son opérateur. C'est une frontière produit intentionnelle, pas un inconvénient temporaire d'interface.

L'alpha ne doit pas prétendre qu'un opérateur de machine ne peut pas inspecter les données calculées. Un worker reçoit nécessairement les entrées et exécute la logique de la charge ; il peut inspecter ces entrées pendant que la tâche tourne. Le chiffrement en transit protège le trajet, pas le calcul vis-à-vis du worker lui-même.

Consignes alpha :

- n'utilisez que des données publiques, synthétiques ou non sensibles ;
- n'envoyez pas de mots de passe, clés API, clés privées, données personnelles, données de santé, informations clients confidentielles ou secrets propriétaires aux workers ;
- ne promettez pas la confidentialité de bout en bout du calcul ;
- rendez la relation de confiance visible lors de la création du pool et de la soumission du job.

### 5.2 Protections du propriétaire de worker

L'opérateur du worker doit être protégé des charges soumises par ses pairs. Pour l'alpha de confiance :

- exécutez le service worker avec un utilisateur non privilégié ;
- n'exécutez jamais les charges avec les privilèges root de l'hôte ;
- ne montez pas le répertoire home de l'hôte, le socket Docker, l'agent SSH, le répertoire de secrets ou des chemins d'hôte arbitraires dans un job ;
- utilisez des quotas de ressources et appliquez-les au niveau du système d'exploitation lorsque c'est supporté ;
- utilisez un système de fichiers de base en lecture seule et un espace de travail temporaire dédié ;
- retirez les capacités Linux ; activez `no-new-privileges` ; gardez le profil seccomp du runtime actif ;
- refusez l'egress réseau externe par défaut ; n'exposez des allowlists explicites et relues que lorsqu'une charge supportée l'exige ;
- n'autorisez pas les conteneurs privilégiés, le réseau hôte, le namespace PID hôte ni l'accès arbitraire aux périphériques ;
- bornez la taille des logs, la taille des sorties, le nombre de processus, les fichiers ouverts, la durée d'exécution et le stockage temporaire ;
- nettoyez les répertoires de tâche après succès, annulation ou expiration.

Docker documente le mode rootless comme un moyen d'exécuter le démon et les conteneurs sans root, et seccomp comme un mécanisme noyau pour restreindre les appels système. Sa documentation avertit aussi que les conteneurs privilégiés ne sont pas des sandbox sûres. Utilisez ces contrôles comme base lorsque des conteneurs OCI sont choisis, pas comme preuve que l'isolation par conteneur suffit pour des charges hostiles. [R3][R4]

### 5.3 Les charges publiques non fiables sont bloquées

N'ouvrez pas Polygone au code d'inconnus arbitraires dans cette alpha.

Avant d'activer l'exécution publique non fiable, exigez une frontière d'exécution plus forte comme une microVM soigneusement configurée ou une conception d'isolation équivalente, un filtrage d'egress hôte, des quotas de ressources, une politique de patch, une revue de sécurité indépendante et un processus de réponse aux abus.

La conception de Firecracker utilise plusieurs couches : une frontière de virtualisation, seccomp, cgroups, namespaces et l'abandon de privilèges via son jailer. Ses consignes de production insistent aussi sur le filtrage réseau au niveau de l'hôte et les limites de ressources par charge. C'est une référence utile pour le modèle de menace, pas une instruction d'ajouter Firecracker immédiatement quelles que soient les contraintes matérielles. [R5]

Les agents ne doivent pas étiqueter un conteneur normal, un chroot ou un namespace de processus comme une frontière sûre contre un locataire malveillant. Si un runner isolé adapté n'est pas disponible, limitez l'alpha à des jobs explicitement de confiance et dites-le dans l'interface.

### 5.4 Réseau et identité

Pour le premier produit :

- chaque nœud a une identité cryptographique ;
- l'appartenance au pool est explicitement autorisée ;
- les messages de contrôle pair-à-pair sont authentifiés et chiffrés ;
- les manifestes de job et les assignations sont signés ou protégés en intégrité ;
- les messages rejoués ou en double sont rejetés ou rendus idempotents ;
- les clés sont générées de façon sûre, stockées avec des permissions restrictives et jamais imprimées dans les logs ;
- révoquer un nœud lui retire la capacité de recevoir de nouveaux jobs et invalide l'autorisation de pool en cours.

Ne sur-ingéniez pas un système d'identité décentralisée global avant que l'appartenance à un pool privé ne fonctionne.

### 5.5 Revendications cryptographiques

Utilisez des bibliothèques cryptographiques établies et maintenues. N'inventez pas de primitives ni de protocoles.

Maintenez une distinction claire entre :

- l'établissement de clé post-quantique ;
- les signatures classiques ;
- le chiffrement symétrique ;
- l'authentification des pairs ;
- la confidentialité des métadonnées ;
- la sécurité des points terminaux ;
- la confidentialité du calcul.

ML-KEM-1024 peut être utilisé pour l'établissement de clé post-quantique lorsque l'implémentation et les dépendances actuelles le supportent. Les signatures Ed25519 ne sont pas des signatures post-quantiques. Un système utilisant ML-KEM et Ed25519 ne doit pas être décrit comme ayant une couche d'authentification entièrement post-quantique.

Le dépôt public actuel inclut un prototype cryptographique antérieur et une release v1.0.0, mais ses notes d'architecture publiées reconnaissent des questions ouvertes comme la résistance Sybil, l'analyse de trafic et l'audit externe. Ne conservez des composants cryptographiques utiles qu'après vérification de leur implémentation actuelle, de leurs dépendances et de leur couverture de tests. N'héritez pas des revendications historiques comme preuve de sécurité actuelle.

---

## 6. Principes d'architecture

### 6.1 Garder la première architecture ennuyeuse et inspectable

Utilisez le code et les modules Rust existants lorsqu'ils sont sains. Le but n'est pas de réécrire le projet dans une pile à la mode. Préférez une architecture étroite et testable avec des interfaces explicites.

Composants logiques minimaux :

1. Portal — interface web utilisateur.
2. Contrôleur de pool / scheduler — file durable de jobs, matching, baux et cycle de vie.
3. Démon de nœud — identité locale, découverte de ressources, application de la politique, heartbeats et contrôle du worker.
4. Runner — adaptateur d'exécution isolé.
5. Transfert d'artefacts — mouvement authentifié des entrées et sorties.
6. Store de métadonnées — état durable pool/job/tâche, d'abord local et auto-hébergé.

Le contrôleur de pool peut d'abord être hébergé par une machine choisie par le propriétaire du pool. C'est une réduction délibérée de complexité, pas l'affirmation que tout le système est déjà décentralisé. Les machines workers restent opérées séparément, et le système doit éviter un plan de contrôle de calcul tiers obligatoire. Gardez les interfaces modulaires pour que les versions ultérieures puissent distribuer la coordination si les preuves le justifient.

Ne forcez pas un consensus décentralisé dans la première version. Un petit pool de confiance n'a pas besoin d'une blockchain personnalisée ni d'un algorithme de consensus pour ordonnancer un job batch.

### 6.2 Plan de contrôle et plan de données

Gardez la distinction explicite :

- **Plan de contrôle** : appartenance, annonces de capacités, descriptions de jobs, ordonnancement, baux, heartbeats, annulation et statut.
- **Plan de données** : images de charge, artefacts d'entrée, sorties et logs.

Le plan de données doit utiliser un transfert authentifié et chiffré. Préférez le transfert direct entre pairs lorsque le code réseau actuel le supporte de manière fiable ; ne bloquez pas le produit sur un schéma de traversée NAT maison. Fournissez une solution de repli testée pour l'alpha privée et indiquez quand un relais est utilisé.

### 6.3 Persistance

Persistez assez d'état pour récupérer après redémarrage :

- identités de pool et de nœuds ;
- appartenance et révocations ;
- manifestes de jobs ;
- états de tâches et tentatives ;
- baux et métadonnées d'expiration ;
- manifestes de sortie et checksums ;
- comptabilité des ressources ;
- événements d'audit nécessaires pour expliquer les changements.

Ne persistez pas indéfiniment les données d'entrée ou les sorties par défaut. Stockez-les selon des réglages de rétention explicites et nettoyez-les de manière fiable.

Utilisez des mises à jour transactionnelles pour les transitions d'état qui doivent rester cohérentes. Documentez la base de données choisie et la politique de migration. Évitez d'ajouter une base distribuée avant qu'un contrôleur unique ne récupère correctement après un crash.

### 6.4 L'observabilité est obligatoire

Chaque job doit être traçable de la soumission Portal à l'assignation par le scheduler, au démarrage worker, à la sortie du runner et à la livraison du résultat.

Télémétrie minimale :

- logs structurés avec identifiants de corrélation ;
- identifiants job/tâche/tentative/bail ;
- horodatages de cycle de vie ;
- santé et heartbeats des workers ;
- profondeur de file et temps d'attente en file ;
- latence dispatch/démarrage/complétion ;
- catégories d'échec et nombres de retries ;
- temps CPU, pic mémoire et tailles de transfert lorsqu'ils sont disponibles.

Ne collectez pas le contenu des messages ni l'activité utilisateur sans rapport. N'ajoutez pas de télémétrie qui viole la promesse de vie privée. Préférez une observabilité locale pour l'alpha, avec une option d'export contrôlée par l'utilisateur.

Le modèle de traçage distribué d'OpenTelemetry est une bonne référence : une trace peut montrer le chemin d'une opération à travers des producteurs et consommateurs asynchrones, tandis que les métriques capturent la disponibilité, la latence et le comportement des ressources agrégés. [R8]

---

## 7. Portal : l'interface produit requise

Portal doit se sentir comme un outil fini et cohérent, même si la première version est limitée. Ne construisez pas une console cloud générique avec quinze sections vides.

### 7.1 Navigation

Limitez la première navigation à :

- **Vue d'ensemble** — santé du pool, workers en ligne, jobs actifs et résultats récents.
- **Nœuds** — machines enregistrées, statut, capacités, limites du propriétaire et contrôles de pause.
- **Jobs** — soumettre, inspecter, annuler, retenter lorsque c'est sûr, et récupérer les résultats.
- **Usage** — temps de ressource consommé et contribué ; pas de solde monétaire.
- **Réglages** — appartenance au pool, clés, rétention des données, mises à jour et diagnostics.

Une zone de documentation séparée peut expliquer l'installation et l'usage du SDK.

### 7.2 Exigences de la vue d'ensemble

La vue d'ensemble doit répondre immédiatement à ces questions :

- Mon pool est-il connecté ?
- Quels nœuds sont réellement en ligne ?
- Quels jobs sont en cours ou en file ?
- Un worker est-il en pause ou contraint en ressources ?
- Quel a été le dernier job réussi ?
- Une action est-elle requise de ma part ?

N'affichez que des mesures adossées au système local. Aucun nombre global de nœuds fabriqué, aucun débit réseau estimé, aucune demande de marketplace fictive, aucune métrique live décorative.

### 7.3 Exigences du détail d'un nœud

Affichez :

- le nom et l'identifiant stable du nœud (parties sensibles masquées par défaut) ;
- le statut en ligne / hors ligne / en pause / dégradé ;
- le dernier heartbeat et la version logicielle ;
- les capacités CPU, mémoire, stockage et GPU optionnel ;
- les limites configurées par le propriétaire face à l'usage courant ;
- les jobs actuellement assignés et l'historique récent ;
- une action claire de pause / arrêt / révocation.

### 7.4 Exigences du détail d'un job

Affichez :

- le nom lisible du job et le digest immuable de la charge ;
- le nombre de tâches et leurs états ;
- par tâche, le worker, la tentative et le cycle de vie ;
- la progression seulement lorsqu'elle est rapportée par la charge ou mesurée par un vrai compteur d'étapes ;
- l'usage des ressources, les sorties et les logs bornés ;
- des messages d'erreur actionnables et des conseils de reprise.

N'affichez pas de pourcentage inventé quand aucun signal de progression fiable n'existe. Utilisez des libellés d'étape ou une progression indéterminée.

### 7.5 Direction visuelle

Utilisez une interface technique sobre et premium : typographie claire, espacement excellent, surfaces calmes, contraste accessible, retour rapide et interactions prévisibles. Le Portal doit inspirer le calme et la confiance, pas un tableau de bord crypto spéculatif.

Pas de ticker de jeton, de pièce lumineuse, de carte de pseudo-réseau animée, de visualisation de décentralisation factice, de crédits façon casino ni de compteurs live exagérés.

Priorisez l'utilisabilité sur la nouveauté visuelle. Toutes les actions critiques doivent avoir une confirmation claire, des valeurs par défaut réversibles lorsque possible, et des états d'erreur visibles.

---

## 8. Crédits, économie et politique de marketplace

### 8.1 Pas de jeton dans le premier produit

N'implémentez pas de jeton POLY négociable, d'intégration de wallet, de staking, de rendement, d'échange de jetons, de vote DAO ni de flux de paiement blockchain pour Compute Alpha.

La première alpha n'a aucune récompense financière. C'est une phase de validation produit, pas un lancement d'économie.

### 8.2 Comptabilité d'usage seulement

Suivez les faits qui aideront plus tard à concevoir un système de contribution juste :

- temps CPU utilisé ;
- temps-mémoire lorsqu'il est mesurable ;
- consommation de stockage et de transfert de données ;
- disponibilité des workers ;
- tentatives réussies face aux tentatives échouées ;
- limites de ressources fournies par chaque opérateur.

Étiquetez ces informations comme **usage** ou **contribution**, pas comme argent, gains ou crédits échangeables.

Un modèle de crédit non transférable peut être évalué plus tard si une demande réelle de requérants et une offre de fournisseurs émergent. Ne promettez pas qu'un utilisateur gagnera des crédits simplement en gardant un nœud en ligne. Les récompenses doivent correspondre à du travail utile réellement accepté et terminé, avec des contrôles anti-abus et de qualité.

### 8.3 La marketplace vient après un pool fonctionnel

Une marketplace publique ajoute des problèmes difficiles : déséquilibre offre/demande, fiabilité des fournisseurs, abus, isolation des charges, sélection des fournisseurs, gestion des litiges, tarification, paiements, fraude et résistance Sybil.

Le premier jalon de marketplace n'est pas un échange public. C'est un tableau de jobs local au pool qui rend le travail et la capacité visibles aux membres d'un pool de confiance.

Ne commencez une marketplace publique que lorsque toutes ces conditions sont vraies :

- l'ordonnancement dans un pool privé fonctionne sur plusieurs machines physiques ;
- des utilisateurs extérieurs soumettent répétitivement de vrais jobs ;
- il existe une preuve de demande que les machines d'un seul utilisateur ne peuvent satisfaire ;
- les fournisseurs peuvent fixer et appliquer leurs politiques de ressources ;
- les charges non fiables disposent d'une conception d'isolation défendable ;
- les échecs, litiges et abus ont un traitement observable et documenté ;
- les mesures de coût et d'utilisation montrent une proposition de valeur crédible.

---

## 9. Portée de version : Must / Should / Later / Won't

### MUST — Compute Alpha ne peut pas être livré sans ces éléments

1. Un build canonique unique et un graphe de dépendances unique.
2. Création de pool privé et appairage explicite des nœuds.
3. Démon de nœud Linux x86-64 avec identité stable.
4. Rapport réel des capacités et limites de ressources appliquées par le propriétaire.
5. Un scheduler persistant et une machine à états de job.
6. Soumission de job depuis Portal ou la CLI.
7. Acceptation par le worker, exécution et retour de résultat entre deux machines physiques.
8. Retries bornés, timeouts, annulation et récupération après redémarrage.
9. Isolation d'exécution de base pour les charges de l'alpha de confiance.
10. Statut visible par job, raisons d'erreur, logs et checksums de résultat.
11. Documentation d'installation propre et de quickstart.
12. Tests reproductibles plus un rapport de test sur machines physiques.

### SHOULD — à ajouter seulement quand MUST est stable

- SDK simple pour définir et soumettre des jobs batch.
- Mise à jour en un clic ou instructions de mise à jour fiables pour le démon de nœud.
- Ordonnancement des workers selon CPU/mémoire et historique de disponibilité.
- Découverte optionnelle des capacités GPU, sans promettre l'exécution GPU générale.
- Bundle de diagnostics local avec secrets et valeurs sensibles masqués.
- Modèles de jobs pour les charges batch courantes.
- Onboarding Portal réalisable sans instructions terminal.

### LATER — à préserver comme feuille de route, pas comme bloqueur

- Support de workers Windows et macOS.
- Découverte publique de pairs et marketplace publique.
- Enchères de fournisseurs et tarification dynamique.
- Crédits transférables ou paiements.
- Exécution de jobs GPU et marketplace GPU.
- Inférence distribuée / Petals.
- Workflows DAG multi-étapes et services de longue durée.
- Technologies de vie privée avancées et calcul confidentiel.
- Contrôleur distribué, consensus et gouvernance décentralisée.
- Produit de messagerie privée.
- Orchestration d'agents Brain.

### WON'T — explicitement exclu de ce cycle

- Un lancement de jeton ou une cotation en bourse.
- Une blockchain personnalisée.
- Un service d'exécution public généraliste pour du code arbitraire.
- Des affirmations de correction mathématiquement garantie pour des charges arbitraires.
- Des affirmations d'anonymat total du trafic ou de sécurité entièrement résistante au quantique.
- Une réécriture complète pour l'esthétique ou la mode architecturale.
- Davantage de sous-systèmes juste pour faire paraître la carte de l'écosystème complète.

---

## 10. Métriques de succès et portes de lancement

La métrique principale n'est ni les étoiles, ni les téléchargements, ni le nombre de nœuds affichés sur une carte.

**Métrique étoile polaire** : nombre hebdomadaire de vrais jobs réussis terminés par des pools actifs indépendants, avec au moins un pool qui revient soumettre un autre job une semaine plus tard.

Suivez un petit ensemble honnête de métriques :

| Métrique | Définition | Pourquoi c'est important |
|---|---|---|
| Temps jusqu'au premier job réussi | Temps entre installation fraîche/création du pool et premier job d'exemple terminé | Friction d'onboarding |
| Taux de complétion des jobs | Tâches réussies / tentatives de tâches acceptées, ventilé par cause d'échec | Fiabilité |
| Taux de retour des pools | Pools qui soumettent un second job réel une période de 7 jours plus tard | Valeur produit |
| Disponibilité des workers | Temps worker éligible en ligne / temps de partage configuré | Fiabilité de l'offre |
| Temps d'attente en file | Temps entre soumission valide et acceptation par un worker | Qualité de l'ordonnancement |
| Durée d'exécution des tâches | Durée par charge et machine | Performance |
| Surcoût de ressources | CPU/mémoire du démon et du runner hors charge de travail | Coût de participation |
| Nombre de pertes silencieuses | Jobs/tâches qui disparaissent sans état terminal ni enregistrement récupérable | Doit rester zéro |

Ne collectez pas plus que ce que l'équipe peut traiter. Chaque métrique doit avoir un propriétaire, une définition et une source de données.

### Porte A — Preuve interne de bout en bout

Ne recrutez pas d'utilisateurs alpha externes avant que :

- deux machines physiques installées indépendamment rejoignent un pool ;
- un job soit soumis sur une machine et exécuté sur l'autre ;
- la sortie soit renvoyée et validée ;
- les limites du worker soient appliquées ;
- un redémarrage de nœud et une interruption réseau ne perdent pas silencieusement le job ;
- chaque échec ait un état et une raison visibles ;
- le test soit répétable depuis une installation propre.

### Porte B — Preuve de fiabilité

Avant une Developer Preview publique :

- exécuter au moins 100 tentatives de tâches de bout en bout sur des machines physiques ;
- atteindre au moins 95 % de complétion dans le profil de test réseau stable défini ;
- zéro perte silencieuse de job ;
- tester déconnexion worker, redémarrage du contrôleur, message en double, timeout, annulation, disque plein, mémoire insuffisante et charge invalide ;
- documenter les échecs connus restants ;
- vérifier toutes les sorties et tous les manifestes ;
- fermer les bloqueurs critiques de CI et de sécurité des dépendances.

Le seuil de 95 % ne s'applique qu'au profil de test contrôlé énoncé ; ne le présentez pas comme un SLA à l'échelle d'Internet.

### Porte C — Preuve d'usabilité et de demande

Avant de qualifier le produit de bêta publique :

- recruter au moins trois groupes design-partner indépendants, pas seulement le propriétaire du projet ou des proches collaborateurs ;
- au moins trois groupes terminent le premier job utile ;
- au moins deux groupes utilisent Polygone de manière répétée sur plusieurs semaines ;
- observer l'onboarding sans coacher et consigner chaque point de confusion ;
- documenter la vraie tâche qui a fait revenir chaque groupe ;
- demander ce qu'ils utilisent à la place aujourd'hui et ce qui les ferait arrêter Polygone.

Ne comptez pas une inscription comme une activation. Ne comptez pas un compliment comme une demande. Un job répété un autre jour est une preuve plus forte.

### Porte D — Préparation d'une marketplace publique

Cette porte est séparée et ultérieure. Elle exige un vrai signal demande/offre, une isolation publique des charges, des contrôles de politique fournisseur, une revue de sécurité, une mécanique de comptabilité/litige et une réponse aux abus documentée.

---

## 11. Plan d'exécution pour les agents

Le travail suivant doit procéder dans cet ordre. La séquence est intentionnelle.

### Phase 0 — Baseline unique et sélection de lignée

**But** : arrêter la fragmentation et savoir ce qui est réel. Cette phase doit commencer par Polygone Real, pas par l'ancien snapshot GitHub public.

Actions de l'agent :

1. Localiser Polygone Real sur le PC du propriétaire et l'inspecter en premier. Consigner son chemin absolu, sa branche active, son commit HEAD, ses URLs de remote, son état sale et ses points d'entrée build/test.
2. Localiser l'autre exemplaire de travail Polygone sur le PC du propriétaire en cherchant dans les répertoires de projets locaux et les racines de projets connues. Ne pas supposer son chemin ni le renommer. Consigner les mêmes preuves et le préserver.
3. Inspecter les remotes Git, branches actives, modifications non commitées, stashes, tags, sauvegardes et tout espace Polygone-v2, Atlas ou Platform réellement présent.
4. Inventorier les lignées d'implémentation utiles et le travail produit existant. Le dépôt public `lvs0/Polygone` est un contexte historique uniquement, pas la base d'intégration par défaut.
5. Identifier l'implémentation runnable la plus solide de : démon de nœud, transport réseau, scheduler/ledger, runner de jobs, Portal et persistance. Partir de Polygone Real ; n'intégrer le travail unique de l'autre copie locale qu'après comparaison.
6. Comparer les branches/espaces concurrents par comportement au travail et tests reproductibles, pas par nombre de commits, nombre de fichiers, affirmations de README ou rapports générés par des agents.
7. Préserver tout travail potentiellement utile avant toute fusion ou nettoyage. Ne jamais écraser l'un ou l'autre espace de travail local.
8. Sélectionner Polygone Real comme base d'intégration canonique par défaut, sauf si le propriétaire a explicitement désigné une cible plus récente ou si une preuve directe révèle une lignée plus récente sans ambiguïté approuvée par le propriétaire. Consigner la décision et la carte de migration dans `docs/ADR/0001-canonical-lineage.md`.
9. Créer un rapport de baseline listant : ce qui fonctionne, ce qui est partiel, cassé, dupliqué, spéculatif et manquant, avec chemins et preuves.
10. Marquer les anciens documents de vision comme historiques/supersédés dans l'index documentaire. Ne pas les supprimer.

**Condition de sortie** : un arbre/branche de travail canonique et un inventaire court fondé sur des preuves. Ne pas étendre cette phase en un autre audit sans fin.

> **Application du 2026-11-21** : décision dans `docs/adr/0002-canonical-lineage.md`
> (le répertoire `docs/adr/` existait ; `0001` y était déjà pris), inventaire dans
> `docs/BASELINE-2026-11-21.md`. Arbre de travail retenu : `~/Polygone-canonical`,
> descendant direct de `Polygone-real/main` (`f3d09c0`, +147 commits) ;
> `~/Projects/Polygone-real` reste la base de référence intacte.

### Phase 1 — Faire tourner une tâche sur deux vraies machines

**But** : prouver la valeur centrale du produit avant d'étendre l'interface.

Ordre de priorité :

1. Stabiliser l'identité de nœud et l'appairage de pool privé.
2. Stabiliser la connexion pair, les heartbeats et les annonces de capacités.
3. Implémenter la machine à états durable minimale job/tâche/bail.
4. Implémenter l'assignation sûre des tâches et l'acquittement worker.
5. Implémenter un adaptateur runtime existant s'il est déjà sain ; sinon choisir le plus petit runtime adapté et documenter la décision.
6. Transférer une charge épinglée et un petit artefact d'entrée.
7. Exécuter une tâche d'exemple bornée sous les limites du worker.
8. Renvoyer la sortie, le manifeste, les checksums, le code de sortie et les données de ressources.
9. Gérer la perte d'un worker et le redémarrage du contrôleur.
10. Automatiser le test à deux machines physiques.

Ne commencez pas la marketplace, le jeton, Petals ou Brain pendant cette phase.

### Phase 2 — Finir Portal autour du chemin fonctionnel

**But** : transformer la preuve technique en quelque chose qu'un utilisateur peut opérer.

Construisez seulement les écrans du §7. Portal doit se connecter à de vraies API et à l'état réel des nœuds. Supprimez les cartes factices, la navigation morte, les métriques simulées et les boutons sans action.

Le premier flux UI complet est : créer un pool → appairer un worker → fixer les limites → soumettre un job d'exemple → observer le job → récupérer la sortie.

L'opérateur du nœud doit pouvoir mettre en pause ou arrêter la contribution à tout moment.

### Phase 3 — Durcissement et developer preview

**But** : rendre le produit répétable et assez sûr pour des tests externes de confiance.

- Compléter la matrice de tests et les portes de fiabilité.
- Résoudre les échecs CI, lint, build, audit de dépendances et packaging Docker/runtime.
- Relire les avis de dépendances et mettre à jour ou atténuer les paquets concernés.
- Vérifier qu'aucun secret ni donnée privée n'est dans les logs, artefacts ou données de télémétrie.
- Tester l'installation depuis une machine propre avec les seules instructions écrites.
- Publier une matrice de compatibilité véridique.
- Publier une page de limitations connues et de modèle de menace.
- Préparer un template d'issue et un canal de retour privé.

### Phase 4 — Validation alpha et itération

**But** : apprendre de l'usage, pas de la spéculation interne.

- Recruter 3 à 5 groupes design-partner avec des environnements multi-machines.
- Observer la première installation et le premier job.
- Consigner les workflows échoués et les contournements.
- Livrer chaque semaine des correctifs pour les principales causes d'échec.
- Suivre l'usage répété et les jobs qui le provoquent.
- Ne réexaminer le public initial que lorsque les preuves disent que le choix est mauvais.

### Phase 5 — Choisir l'expansion suivante à partir des preuves

Ne pré-engagez pas automatiquement une marketplace publique ou de l'inférence distribuée. Choisissez le prochain investissement produit à partir du goulot réel trouvé en alpha :

- si les groupes ont des workers mais pas de jobs : améliorer les modèles de charges, le SDK et la découverte de demande ;
- si les groupes ont des jobs mais pas assez de machines éligibles : améliorer l'onboarding et la fiabilité des nœuds ;
- si les tâches sont trop lentes : profiler le transfert et le surcoût runtime, puis évaluer le support GPU ;
- si les utilisateurs ont besoin de machines hors de leur pool : concevoir une phase de fournisseurs publics contrôlée ;
- si les utilisateurs ont répétitivement besoin d'inférence de modèles : valider un petit cas d'usage d'inférence mono-worker avant Petals multi-nœuds.

---

## 12. Règles d'ingénierie et politique de décision

### 12.1 Réutiliser avant de réécrire

- Lisez le code existant avant d'ajouter un crate ou un service.
- Gardez les implémentations qui fonctionnent sauf si un test ou un défaut concret justifie leur remplacement.
- Ne retirez des abstractions dupliquées qu'après avoir cartographié leurs appelants et leurs tests.
- Ne migrez pas de langage ou de framework uniquement pour le style.
- Ne construisez pas un second scheduler, ledger ou portal en parallèle.

### 12.2 Des preuves avant les affirmations de statut

Chaque rapport d'implémentation doit séparer :

- **Implémenté** : le code existe.
- **Testé** : des tests automatisés passent.
- **Démontré** : le comportement a été exécuté de bout en bout.
- **Validé** : un utilisateur indépendant l'a utilisé et confirmé le résultat.

Ne fusionnez jamais ces étiquettes. Un test unitaire qui passe ne prouve pas un déploiement multi-machines. Une capture d'écran de tableau de bord ne prouve pas un réseau opérationnel.

### 12.3 Attentes de test

Pour les composants étatiques critiques, ajoutez :

- des tests unitaires pour les invariants et les transitions ;
- des tests d'intégration pour les frontières réseau et stockage ;
- des tests d'injection de panne pour timeout, livraison en double, redémarrage et déconnexion ;
- des tests de concurrence autour des baux et des réservations de ressources ;
- des preuves de test sur machines physiques pour le réseau et le comportement du runner.

Aucune suppression large de tests, annotation d'allow ou affaiblissement de CI juste pour obtenir des coches vertes. Chaque exception exige une raison écrite et un propriétaire.

### 12.4 Sécurité et gestion des dépendances

- Lancez des audits de dépendances à chaque release candidate.
- Priorisez les vulnérabilités activement exploitables et atteignables, mais tenez compte de tous les avis et documentez le risque accepté.
- Épinglez les artefacts de release et les images de charge par digest.
- Produisez des checksums pour les binaires et artefacts de release.
- Ne stockez jamais de secrets dans le code source, les specs de job ou les logs.
- N'exposez jamais l'API de gestion d'un nœud à l'Internet public sans authentification et revue de sécurité.
- Pas de runner privilégié ni de socket de conteneur monté depuis l'hôte.
- Pas d'exécution publique de charges non fiables avant que la porte d'isolation du §5.3 ne passe.

### 12.5 Politique documentaire

Les documents doivent décrire le produit qui existe, pas le produit imaginé pour 2030.

Documents requis avant la Developer Preview :

- `README.md` — valeur en une phrase, ce qui marche, installation, quickstart en cinq minutes, limitations.
- `docs/PRODUCT.md` — cette définition produit et la portée de version.
- `docs/ARCHITECTURE.md` — composants, plan de contrôle/données, modèle d'état et déploiement.
- `docs/THREAT_MODEL.md` — frontières de confiance, menaces, atténuations et exclusions.
- `docs/JOB_SPEC.md` — contrat versionné de charge et de tâche.
- `docs/OPERATIONS.md` — installation, mise à jour, pause, désinstallation, diagnostics et récupération.
- `docs/ROADMAP.md` — Must/Should/Later/Won't et portes de version.
- `docs/adr/` — décisions durables avec alternatives et conséquences.
- `docs/KNOWN_LIMITATIONS.md` — limitations honnêtes de la version.

Évitez plusieurs documents revendiquant être la vision produit canonique.

---

## 13. Ce que les agents doivent faire quand la spécification laisse un vide

Le propriétaire du projet autorise explicitement les agents à prendre des décisions produit et d'implémentation raisonnables dans le cadre de cette spécification, sans demander confirmation à chaque ambiguïté.

Ordre de décision :

1. Préserver les données utilisateur, le travail existant et la sécurité.
2. Préférer la plus petite implémentation qui complète le premier parcours utilisateur.
3. Préférer les composants existants et testés aux nouvelles dépendances.
4. Préférer une décision réversible quand les preuves sont faibles.
5. Préférer un échec explicite à un repli silencieux ou à un faux succès.
6. Consigner la décision et ses compromis dans un ADR si elle touche l'architecture, le protocole, la sécurité ou la compatibilité des données.
7. Continuer l'implémentation ; ne pas s'arrêter parce qu'un détail non critique n'est pas spécifié.

Ne demandez au propriétaire que lorsqu'une action est destructive ou irréversible, expose de vrais utilisateurs à un risque matériel de sécurité/vie privée, publie une release publique, dépense de l'argent, utilise un credential, ou exige une décision produit hors de l'autorité de ce document.

Ne jamais écraser des données utilisateur, retirer d'anciennes branches, faire tourner ou jeter des clés, publier des releases, déployer une marketplace publique, ni activer l'exécution publique non fiable sans l'autorisation explicite appropriée.

---

## 14. Définition de DOIT pour le prochain jalon produit

Le prochain jalon majeur est **Polygone Compute Alpha — Pool privé, deux nœuds physiques**.

Il est TERMINÉ seulement quand tout ce qui suit est vrai :

- [ ] Une branche/build canonique est sélectionnée et documentée.
- [ ] Deux machines Linux x86-64 physiques indépendantes s'appairent dans un pool privé.
- [ ] Les deux nœuds apparaissent dans Portal à partir de vrais heartbeats.
- [ ] L'opérateur peut fixer des limites et mettre un nœud en pause.
- [ ] Un vrai job batch peut être soumis via Portal ou la CLI.
- [ ] Le scheduler assigne le travail à la seconde machine selon les capacités et la politique.
- [ ] Le worker accepte un bail et exécute le job selon le modèle de confiance documenté.
- [ ] Le résultat revient et son manifeste/checksum est validé.
- [ ] L'état du job survit au redémarrage du contrôleur.
- [ ] Une interruption worker produit un état récupérable correct et visible.
- [ ] Les messages en double ne produisent pas de résultats logiques en double.
- [ ] L'annulation, le timeout et le nettoyage fonctionnent.
- [ ] Les logs sont bornés et n'exposent ni clés ni secrets.
- [ ] Le quickstart fonctionne sur une installation propre.
- [ ] Les tests automatisés et les preuves sur machines physiques sont stockés dans le dépôt.
- [ ] Toutes les limitations connues sont visibles par l'utilisateur.

Une démo qui ne fonctionne que dans un processus, sur une machine ou avec des nœuds simulés n'est pas ce jalon.

---

## 15. Snapshot public GitHub historique — 21 novembre 2026

Cette section ne consigne que l'ancien snapshot GitHub public inspecté pendant la préparation de ce reset. Ce n'est pas Polygone Real, ce n'est pas la dernière version de travail et ce n'est pas la base de code canonique. Le propriétaire a identifié Polygone Real comme la dernière version et confirmé qu'un autre exemplaire de travail Polygone existe sur son PC. Ces copies locales doivent être inspectées directement avant toute décision d'implémentation.

Dépôt : `github.com/lvs0/Polygone`

Baseline publique observée :

- une release publique v1.0.0 existe, publiée le 17 juin 2026 ;
- le dernier commit de la branche publique `main` visible via l'API GitHub date du 9 août 2026 ;
- le README public décrit Polygone principalement comme un protocole éphémère de transit de messages post-quantique et présente les composants locaux du protocole comme livrés, tandis que Petals, Brain et Shell sont décrits comme en cours ;
- les branches publiques visibles pendant cette revue incluent `main`, `fix/ci-rust-toolchain` et `release-v1.0.0-crypto` ;
- la PR #1, ouverte le 15 octobre 2026, restait ouverte dans l'état public inspecté. Elle propose des correctifs CI et touche 36 fichiers ;
- le dernier run inspecté de cette PR montrait formatting, documentation, tests et builds Linux/macOS/Windows réussis, mais Clippy, l'audit de dépendances et le build Docker en échec. Le log d'audit rapportait 19 vulnérabilités ; le log Docker rapportait un mismatch de type `.cargo/config.toml` pour les paquets vendored.

Liens de preuve utiles : README public, changelog public, décisions d'architecture publiques, PR CI ouverte, run CI du 16 octobre 2026.

Implication : ce dépôt public n'est utile que comme référence historique du prototype antérieur de messagerie/cryptographie et de son état CI public. Il ne doit pas servir à juger la maturité actuelle de Polygone Real, et sa branche ne doit pas être sélectionnée comme cible d'intégration par défaut. La Phase 0 doit inspecter Polygone Real d'abord, puis comparer l'autre copie locale de Polygone, en préservant le travail utile des deux. Ne déclarez aucune fonctionnalité livrée avant qu'elle ne soit reproduite et testée dans l'espace de travail canonique sélectionné.

---

## 16. Recherche et références

Les décisions de ce document utilisent des pratiques établies de découverte produit et d'ingénierie, sans prétendre qu'un produit concurrent doive être copié en bloc.

**Découverte produit et périmètre MVP**

- [R9] VMware Tanzu Labs — Design Guide : prioriser un problème précieux et faisable ; livrer une tranche verticale fine de bout en bout ; poursuivre la découverte pendant la livraison.
  https://labspractices.com/topics/design-guide/

**Mécanique des produits de réseau de calcul**

- [R1] Golem Network — Optimize Batch Computing with the Task API : fragments de tâches indépendants, sélection des workers, exécution batch et agrégation.
  https://docs.golem.network/docs/creators/python/guides/task-model
- [R2] Golem Network — Provider FAQ : demande de travail, matching matériel, sélection des fournisseurs et le fait qu'un fournisseur peut ne pas recevoir de jobs automatiquement.
  https://docs.golem.network/docs/providers/provider-faq
- [R10] Golem Network — Requestor / Provider Interactions : demande, offres, propositions, accords, activités d'exécution et comptabilité.
  https://docs.golem.network/docs/creators/common/requestor-provider-interaction
- [R11] Akash Network — Providers & Leases : capacités des fournisseurs, enchères, baux, fiabilité et critères de sélection.
  https://akash.network/docs/learn/core-concepts/providers-leases/

**Isolation et sécurité**

- [R3] Docker — Rootless mode : exécuter le démon Docker et les conteneurs comme utilisateur non privilégié.
  https://docs.docker.com/engine/security/rootless/
- [R4] Docker — Seccomp security profiles : restreindre les appels système et appliquer le moindre privilège.
  https://docs.docker.com/engine/security/seccomp/
- [R5] Firecracker — Design and production host setup : isolation en couches avec KVM, seccomp, cgroups, namespaces, abandon de privilèges, limites de ressources et filtrage réseau hôte.
  https://github.com/firecracker-microvm/firecracker/blob/main/docs/design.md
  https://github.com/firecracker-microvm/firecracker/blob/main/docs/prod-host-setup.md

**Fiabilité et observabilité des systèmes distribués**

- [R6] AWS Well-Architected — Idempotent operations : jetons d'idempotence et traitement sûr des mutations répétées.
  https://docs.aws.amazon.com/wellarchitected/latest/reliability-pillar/rel_prevent_interaction_failure_idempotent.html
- [R7] AWS Prescriptive Guidance — Retry with backoff : retenter les défaillances transitoires avec un backoff exponentiel borné ; éviter les tempêtes de retries et les retries non idempotents.
  https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/retry-backoff.html
- [R8] OpenTelemetry — Traces and metrics : tracer du travail asynchrone à travers producteurs/consommateurs et mesurer la latence, l'usage des ressources et la disponibilité agrégés.
  https://opentelemetry.io/docs/concepts/signals/traces/
  https://opentelemetry.io/docs/concepts/signals/metrics/

---

## Instruction finale

Arrêtez d'étendre l'idée. Commencez à terminer le produit.

Le prochain résultat visible doit être simple à expliquer et impossible à contrefaire :

> **Deux vraies machines. Un pool Polygone privé. Un vrai job batch. Un résultat renvoyé. Un propriétaire aux commandes.**

Une fois que cela fonctionne de manière fiable et que quelqu'un d'autre que le propriétaire du projet revient l'utiliser, Polygone a gagné le droit de devenir plus grand.

