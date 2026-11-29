# Récupération historique — Babel, calcul par connaissance et prototype PRIME

> **Instantané daté — 2026-11-22.** Ce document consigne des éléments retrouvés dans les sources historiques. Il distingue les demandes directes, les comptes rendus d'anciens agents et les propositions générées. Il ne certifie pas que le prototype historique existe encore ni qu'il est intégré à Polygone.

## Résultat principal

Le mécanisme recherché par le fondateur a déjà été décrit dans les conversations d'août 2026 et précisé dans des notes iCloud. Il ne s'agit pas seulement d'un espace d'adresses ou d'un cache : l'intention associe **reconstruction adressée de données**, **apprentissage distribué**, **réutilisation de connaissances/résultats déjà disponibles** et une **architecture de calcul symbiotique** où le temps sert de repère statistique plutôt que de principe organisateur du calcul.

La question posée précédemment sur un « mécanisme supplémentaire » ne doit donc plus être reposée comme si aucune trace n'existait. Les détails historiques ci-dessous doivent être intégrés à la conception, tout en laissant ouverts les contrats techniques non démontrés.

## 1. Demandes directes retrouvées

Les messages ont été retrouvés dans `/home/lvs0/Downloads/Data Graph/state.db.bak`, puis recoupés avec le corpus de reprise. Les identifiants de session permettent de retrouver le contexte complet dans la base.

| Date | Source | Intention exprimée | Statut |
|---|---|---|---|
| 2026-08-08 | session `20260808_124515_c3221a18` | Ne pas conserver deux copies ordinaires d'un fichier si une adresse dans une bibliothèque permet de retrouver/reconstruire le contenu ; appliquer une idée analogue au calcul, avec une base qui connaît déjà des réponses et évite de recalculer. | `EXPLICITE` |
| 2026-08-17 | session `20260817_171631_7283c2` | Garder le fichier original comme référence expérimentale, produire une URL/ID ou métadonnée permettant de le reconstruire, constituer une base initiale d'environ 500 à 1 000 réponses de calcul, tester des calculs lourds, puis évaluer un service cloud combinant stockage et calcul par rapport à un cloud classique. | `EXPLICITE` — protocole d'expérimentation souhaité, pas architecture validée |
| 2026-08-17 | même session | Prévoir une reconstruction séquentielle/partielle de gros fichiers, avec l'exemple d'un média remuxé. | `EXPLICITE` |
| 2026-08-21 | session `20260821_131840_551bc6` | Le réseau apprend des contributions et connaissances disponibles ; les données peuvent être fragmentées en plusieurs parties pour renforcer la confidentialité. | `EXPLICITE` |
| iCloud `Polygone-additions/le produ calcul c’est le temps alors prq pas crée.md` (Bear snapshot du 2026-11-09 ; 26 987 octets) | Questions brutes du fondateur conservées au début de chaque séquence, réponses Perplexity séparées | Le temps est un repère statistique, pas le moteur ; la piste est architecturale plutôt que physique ; CPU/GPU disposent déjà des capacités matérielles ; le fondateur emploie explicitement le terme « symbiotique » comme indice. | `EXPLICITE` pour les corrections et le terme ; la définition opérationnelle reste `OPEN` |
| iCloud `Polygone-additions/Le produit du temps c’est le calcul alors comment.md` (Bear snapshot du 2026-11-09 ; 109 478 octets) | Export Perplexity multi-séquences, avec titres/prompts et réponses générées | Relie la question du calcul sans temps à la Bibliothèque de Babel, au pré-calcul, à la reconstruction et à l'optimisation de machines ; contient des propositions d'IA qu'il faut garder séparées des questions du fondateur. | `MIXTE` : prompts `EXPLICITE`, réponses `AI_PROPOSAL` |

Le nom **Bevel** a été évoqué comme nom de code expérimental le 17 août ; il ne constitue pas un nom produit confirmé. Le projet historique **PRIME** est distinct et ne doit pas être renommé Polygone/Babel sans arbitrage.

## 2. Ce que cela implique pour Babel

### Couche données

- Une représentation/adresse doit permettre de localiser les éléments, leurs fragments ou le procédé déterministe nécessaire à leur reconstruction.
- L'expérience initiale devait conserver l'original comme référence, afin de comparer l'original et la reconstruction avant toute substitution.
- Les gros objets doivent pouvoir être reconstruits par morceaux et dans l'ordre utile, sans exiger le téléchargement/recalcul intégral avant le premier usage.
- L'index doit distinguer identifiant, adresse, métadonnées, fragments, disponibilité, provenance, intégrité et procédé de reconstruction.

### Couche calcul par connaissance

- À une demande de calcul, chercher d'abord les résultats et sous-résultats déjà connus.
- Réutiliser un résultat seulement si son contrat d'équivalence est satisfait : entrées, algorithme et version, paramètres, précision, dépendances, environnement pertinent et format de sortie.
- Conserver la provenance et un niveau de confiance ; une similarité sémantique ne vaut pas égalité exacte.
- Si aucun résultat valide n'existe, calculer, puis enregistrer le résultat et le contexte réutilisable.
- La dimension distribuée signifie que les nœuds peuvent contribuer des résultats/expériences validés ; elle ne signifie pas que chaque donnée ou chaque réponse existe déjà physiquement dans chaque nœud.

### Architecture de calcul symbiotique — mécanisme supplémentaire

Les corrections directes retrouvées dans la note iCloud précisent que le temps doit être traité comme un **repère statistique**, non comme le moteur conceptuel du calcul ; que la piste est **architecturale**, pas une nouvelle théorie physique ; et que CPU/GPU possèdent déjà les capacités matérielles de base. Le terme « symbiotique » est explicitement employé par le fondateur.

Cela ajoute une couche distincte au calcul par connaissance : l'architecture doit organiser la relation entre le problème et le matériel de façon à ce que la structure du problème, les capacités de calcul et leurs interactions contribuent ensemble à trouver une solution. Le temps reste mesurable — latence, convergence, disponibilité, évolution des états — mais il n'est pas le modèle conceptuel principal.

**À ne pas confondre avec une définition déjà acquise :** la note contient ensuite des réponses Perplexity qui interprètent la symbiose comme un réseau de contraintes, des mises à jour locales, une relaxation et la recherche d'un état stable. C'est une hypothèse technique à étudier, pas une spécification confirmée par le fondateur. De même, les affirmations de « temps zéro », de calcul quantique instantané ou de table exhaustive sont des formulations générées, pas des propriétés démontrées.

La note se termine par une extraction des entrées brutes du fondateur. Les formulations « CPU/GPU déjà tout ce qu'il faut », « architectural » et « symbiotique » viennent bien de ces entrées ; la description détaillée de la relaxation vient de la réponse Perplexity. Aucune réponse ultérieure dans cette note ne confirme explicitement que cette interprétation est la bonne.

La couche symbiotique doit donc être prototypée et comparée à des familles d'architecture existantes (solveurs de contraintes, graphes de facteurs, optimisation parallèle, systèmes à états/points fixes), sans présumer que l'une d'elles correspond déjà à l'idée complète.

### Confidentialité

La fragmentation est une piste explicite, mais elle ne suffit pas à elle seule à garantir la confidentialité. Il faut également définir chiffrement, contrôle d'accès, réplication, métadonnées exposées, révocation et vérification de reconstruction.

## 3. Prototype historique PRIME — preuve rapportée, non revalidée

Les fichiers historiques `Polygone-Atlas/_work/corpus/user-91.md` et `user-92.md` conservent des comptes rendus d'une première implémentation dans `~/Projets/PRIME` :

- `prime/babel/address.py` : adresse SHA-256 dérivée du contenu ;
- `prime/babel/store.py` : stockage SQLite avec opérations de dépôt/récupération ;
- `prime/babel/compute.py` : clé canonique et mémoïsation persistante des calculs ; les exceptions n'étaient pas mémorisées ;
- tests rapportés : 30 tests verts ; démonstration 4/4 ; deux fichiers identiques d'environ 240 Ko dédupliqués en une seule copie ; reconstruction rapportée identique ; second calcul rapporté autour de 0,0001 s contre 0,30 s au premier passage ;
- `user-92.md` rapporte un autre essai de 54 atomes et 3 818 octets reconstruits à l'identique.

**Limite majeure :** ces chiffres sont des résultats historiques rapportés par un agent, pas des mesures reproduites aujourd'hui. Le chemin source `~/Projets/PRIME` n'a pas été retrouvé dans les espaces de travail accessibles lors de l'inventaire du 2026-11-22. Aucun code PRIME n'a été retrouvé dans le checkout canonique. Le volume externe `Cine` est actuellement inaccessible ; son contenu n'a pas été inspecté ni réparé. Le prototype doit donc être considéré comme une preuve historique à récupérer, pas comme un composant disponible.

Ce prototype couvrait surtout le CAS/dédoublonnage exact et la mémoïsation exacte. Il ne prouve pas encore la bibliothèque universelle, la reconstruction arbitraire sans données, le calcul résiduel généralisant, l'apprentissage distribué, ni l'architecture symbiotique décrite séparément dans les notes. Il ne prouve pas non plus le cloud combiné demandé ensuite.

## 4. Proposition générée à ne pas confondre avec une décision

`Polygone-Atlas/_work/vision-long.md` contient aussi une proposition d'agent appelée **Babel Memory Engine** : coordonnées sémantiques latentes, encodeur/décodeur, recherche de proximité et reconstruction générative. C'est une piste de recherche `PROPOSITION`, pas une décision explicite du fondateur. Une reconstruction générative peut être approximative ; elle ne remplace pas une restitution binaire exacte sans preuve de fidélité.

## 5. Traduction en décisions de conception

1. Garder Babel et le calcul par connaissance comme deux capacités distinctes mais interopérables.
2. Ne pas rebaptiser le CAS BLAKE3 actuel « Babel » : un hash seul vérifie/identifie, il ne reconstruit pas.
3. Concevoir un prototype comparatif : stockage classique, CAS/dédoublonnage, reconstruction par adresse/fragments, puis calcul par mémoïsation exacte et réutilisation de sous-résultats.
4. Utiliser le corpus initial de 500–1 000 cas comme expérimentation souhaitée, en définissant des familles de calcul, des résultats de référence et des tests de collision/équivalence.
5. Mesurer séparément exactitude, fidélité, latence, CPU, RAM, réseau, stockage, énergie et coût de vérification.
6. N'annoncer aucune économie avant comparaison reproductible avec une baseline classique.

## 6. Questions techniques restantes

- Quelle fonction transforme un objet arbitraire en adresse et permet sa reconstruction exacte ?
- Quelle part des données doit réellement être stockée (fragments, dictionnaires, graines, modèles, tables) ?
- Comment garantir l'accès si les fragments ou nœuds disparaissent ?
- Quels calculs sont déterministes et réutilisables, et comment traiter les calculs dépendants de l'environnement ou probabilistes ?
- Comment représenter et valider les sous-résultats ?
- Quel protocole de contribution, de validation, de révocation et de confidentialité protège le réseau ?
- Où se trouve le code PRIME historique, ou faut-il reconstruire un prototype équivalent à partir des traces ?

## Sources

- Hermes `state.db.bak`, sessions `20260808_124515_c3221a18`, `20260817_171631_7283c2`, `20260821_131840_551bc6` ; corpus dérivé `polygone-resume/data/polygone_resume.db`.
- `Polygone-Atlas/_work/corpus/user-91.md` et `user-92.md` : compte rendu historique du prototype PRIME.
- `Polygone-Atlas/_work/vision-long.md` : proposition Babel Memory Engine du 2026-07-15.
- iCloud `Le produit du temps c’est le calcul alors comment.md` et `le produ calcul c’est le temps alors prq pas crée.md` : exports Perplexity contenant des messages bruts du fondateur et des réponses générées ; les corrections brutes sont source, les interprétations de l'IA restent des propositions.
- Bear `Bear Notes 2026-11-09`, note `# MISSION — POLYGONE` (2026-11-07) : obligation d'étudier Babel sans lui attribuer de propriétés non démontrées.
- `docs/prototypes/BABEL-RESEARCH-2026-11-14.md` et `docs/prototypes/TRACEABILITY-2026-11-14.md` : instantanés de recherche antérieurs, à relire avec ces sources retrouvées.
