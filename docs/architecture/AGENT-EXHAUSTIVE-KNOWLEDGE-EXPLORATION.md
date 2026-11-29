# Polygone — exploration exhaustive des connaissances et autonomie des agents

> **Directive fondatrice — 2026-11-22.** Cette directive répond à une exigence du fondateur : exploiter réellement les données accumulées, sans échantillonnage arbitraire ni sélection manuelle préalable des seuls documents qui semblent pertinents. Elle décrit un système à construire ; elle ne prétend pas que l'ingestion exhaustive est déjà terminée.

## 1. Principe absolu : ne plus confondre recherche et ingestion

Une recherche par mots-clés, un top 8 de résultats, un résumé d'agent ou un filtre « contient Polygone » ne constitue pas une lecture exhaustive.

Le système doit d'abord inventorier et traiter **toutes les sources déclarées accessibles**, puis utiliser la recherche pour retrouver les passages utiles à une question. La recherche peut sélectionner les passages à présenter dans le contexte d'un agent ; elle ne doit pas décider quels fichiers seront ignorés lors de la constitution du corpus.

« Tout lire » ne signifie pas placer plusieurs gigaoctets dans la fenêtre de contexte d'un seul modèle. Cela signifie :

1. parcourir chaque source et chaque objet qu'elle contient ;
2. extraire tout le contenu exploitable, par flux et en lots ;
3. conserver les relations, l'ordre, les rôles, les dates, les versions et les pièces jointes ;
4. indexer tous les passages avec leur provenance ;
5. traiter les médias et formats non textuels avec des extracteurs adaptés ;
6. marquer explicitement chaque élément lu, non lu, inaccessible, corrompu ou non interprétable ;
7. pouvoir démontrer la couverture avec des compteurs et des empreintes.

Aucun agent ne peut déclarer une source « exploitée » si seules ses métadonnées, quelques extraits ou un échantillon ont été lus.

## 2. Registre universel des sources

Chaque volume, dossier, archive, base et export reçoit un `source_id` stable et les champs suivants :

- emplacement et identifiant du support ;
- chemin relatif et nom original ;
- taille, format, date observée et dates internes ;
- empreinte cryptographique lorsque cela est raisonnable ;
- archive parente, élément interne et relation de duplication ;
- méthode d'extraction et version de l'extracteur ;
- nombre d'objets annoncés, lus, extraits, indexés et en erreur ;
- état (`DISCOVERED`, `READING`, `EXTRACTED`, `INDEXED`, `VERIFIED`, `PARTIAL`, `UNREADABLE`, `EXCLUDED_WITH_REASON`) ;
- liens vers les objets normalisés et les passages indexés.

Les originaux restent immuables. Les réparations d'archives se font uniquement sur des copies. Les doublons ne sont pas supprimés : leurs chemins et leurs dates sont conservés et rattachés au même contenu si l'empreinte le confirme.

Le registre doit distinguer :

- **inventorié** : fichier découvert et métadonnées lues ;
- **contenu extrait** : tout le texte ou la structure a été parcouru ;
- **indexé** : chaque objet est consultable ;
- **analysé** : le contenu a reçu une classification ou une synthèse ;
- **vérifié** : les compteurs, empreintes et contrôles de complétude concordent.

Ces états ne sont jamais interchangeables.

## 3. Connecteurs et lecture intégrale

### Conversations et bases SQLite

- Lire toutes les sessions et tous les messages, pas uniquement ceux dont le texte contient le nom du projet.
- Préserver le rôle (fondateur, assistant, outil, système), l'ordre, les horodatages, le modèle, les branches, les appels d'outils, les résultats et les références de pièces jointes.
- Garder les conversations complètes comme unités de contexte ; les messages isolés servent à l'index, mais une conclusion doit pouvoir remonter à l'échange complet.
- Parcourir les bases SQLite en lecture seule, par curseurs et lots ; vérifier les tables, vues, FTS, WAL/SHM et intégrité sans modifier l'original.
- Dédupliquer les copies exactes sans perdre leurs origines. Ne pas fusionner deux messages simplement parce que leur texte se ressemble.

### Exports ChatGPT et autres plateformes

- Parcourir intégralement chaque conversation JSON et les autres fichiers de l'export.
- Préserver les branches de conversation et les messages non affichés dans la vue principale lorsque l'export les contient.
- Lier les pièces jointes locales, audio, images et fichiers aux messages qui les référencent.
- Extraire le texte HTML/JSON en évitant de compter deux fois une même conversation exportée dans plusieurs formats.
- Garder l'export source comme preuve et comparer les exports successifs par identifiant et empreinte.

### Bear et notes

- Lire tous les snapshots Bear, pas uniquement les notes marquées `#Projet/Polygone`.
- Extraire le texte, les tags, les dates, les pièces jointes et les métadonnées de chaque note.
- Construire l'historique des versions : une note modifiée entre mars, juin et août n'est ni un simple doublon ni une note indépendante sans relation.
- Relier les notes à des thèmes et projets après extraction complète ; ne jamais utiliser les tags existants comme seul filtre.

### Spotify et données structurées

- Parcourir les exports de compte, playlists, bibliothèques, recherches, historiques d'écoute, podcasts et fichiers techniques.
- Dédupliquer les copies identiques et conserver les périodes couvertes.
- Séparer les données de préférence musicale des journaux techniques ; elles ne doivent pas être mélangées aux exigences du produit Polygone.
- Toute source hors sujet ou sensible est cataloguée avec son périmètre et sa raison d'exclusion du corpus Polygone, sans être silencieusement ignorée.

### Médias et documents

- PDF : extraction du texte et inspection des pages contenant des scans ou figures lorsque le texte est incomplet.
- Images : OCR, légendes, métadonnées et références au document d'origine.
- Audio : transcription avec horodatage, identification de la langue et conservation du fichier original.
- Vidéo : métadonnées, pistes audio, transcription et index temporel lorsque pertinent.
- Code : analyse du dépôt, commits, branches, tests, configurations et relations d'appel ; distinguer code actif, historique, généré et abandonné.
- Formats inconnus : conserver, identifier et signaler ; ne pas les déclarer lus.

## 4. Modèle de données commun

Le système ne doit pas écraser des domaines différents dans une table de texte sans structure. Il conserve au minimum :

- `Source` : origine physique ou logique ;
- `Artifact` : fichier, archive, note, conversation, dépôt ou base ;
- `Record` : message, note, session, événement, entrée de playlist, résultat ou fichier interne ;
- `Chunk` : passage indexable, avec offsets et contexte ;
- `Attachment` : média ou fichier lié ;
- `Entity` : concept, composant, nœud, personne publique, projet ou service ;
- `Relation` : lien typé entre entités et objets ;
- `Claim` : affirmation extraite, avec statut épistémique ;
- `Decision` : arbitrage confirmé, date, auteur et conséquences ;
- `Experiment` : hypothèse, protocole, mesures et verdict ;
- `Evidence` : référence précise à la source, au message, au fichier ou aux lignes de code.

Les contenus originaux restent récupérables. La normalisation et les embeddings sont des vues dérivées, jamais des substituts à la source.

## 5. Traçabilité et vérité

Chaque affirmation utile à la vision ou à l'architecture doit porter une classe :

- `FOUNDER_EXPLICIT` : demande ou correction écrite par le fondateur ;
- `FOUNDER_CONFIRMED` : arbitrage explicitement confirmé ;
- `OBSERVED` : fait mesuré dans le code, un test ou une source ;
- `DERIVED` : déduction argumentée à partir de plusieurs preuves ;
- `AI_PROPOSAL` : proposition d'un assistant ou agent ;
- `EXTERNAL_REFERENCE` : information provenant d'une source extérieure ;
- `CONTRADICTED` : affirmation contredite par une source plus forte ou plus récente ;
- `OPEN` : question qui reste à arbitrer.

Une réponse d'IA ne devient jamais une décision du fondateur par simple répétition dans un export. Les citations reprises par un résumé ne deviennent pas des messages originaux. Une décision ancienne reste historique si une décision plus récente la remplace.

Toute conclusion importante doit fournir au moins un lien vers sa preuve. Les contradictions sont conservées, datées et présentées pour arbitrage ; elles ne sont pas effacées par un résumé.

## 6. Recherche et lecture par les agents

Après l'ingestion complète, les agents utilisent une recherche combinant :

- recherche lexicale/FTS ;
- recherche sémantique ;
- filtres de source, date, rôle, version, projet et type de preuve ;
- graphe de relations et recherche de chemins ;
- liens vers les conversations complètes et les objets parents.

Un agent ne doit pas s'arrêter après les premiers résultats. Pour toute mission de fond, il doit :

1. identifier les questions et sous-domaines nécessaires ;
2. explorer les résultats lexicaux, sémantiques et relationnels ;
3. suivre les références vers les sources originales ;
4. rechercher les contre-exemples et décisions contradictoires ;
5. lire le contexte complet des passages retenus ;
6. vérifier les sources historiques et les versions plus récentes ;
7. enregistrer ce qui reste introuvable ou non couvert.

Les limites de contexte d'un modèle sont gérées par des lots, des index et des résumés hiérarchiques reliés à leurs preuves, pas par l'omission silencieuse de documents.

## 7. Autonomie des agents : boucle fermée

Les agents disposent d'une mission et d'un objectif vérifiable, pas d'une liste fermée de fichiers à lire. Ils peuvent découvrir les sous-tâches nécessaires et les exécuter sans solliciter le fondateur à chaque étape.

Boucle obligatoire :

1. **Découvrir** : lire les registres, le code, les données et les décisions pertinentes.
2. **Comprendre** : produire une carte de la situation et des inconnues.
3. **Formuler** : proposer plusieurs hypothèses et stratégies, avec leurs risques.
4. **Prioriser** : choisir l'expérience ou la modification au meilleur rapport valeur/risque/coût.
5. **Exécuter** : travailler dans une branche ou un environnement isolé, avec checkpoints.
6. **Mesurer** : tests, benchmarks, comportement réel et preuves.
7. **Contredire** : faire relire les résultats par un agent indépendant et chercher les échecs.
8. **Apprendre** : enregistrer le résultat, les limites et ce qui a été invalidé.
9. **Itérer** : choisir la prochaine action sur la base des preuves, pas de l'impression de progrès.
10. **Livrer** : mettre à jour le produit, la documentation, le backlog et l'interface fondateur.

Le fondateur ne doit pas être le gestionnaire manuel de chaque agent. Il fixe la vision, les limites et les arbitrages irréversibles ; le système organise le travail quotidien et lui remonte les décisions réellement nécessaires.

### Garde-fous d'autonomie

- Lecture et analyse : autonomes sur les sources déclarées accessibles.
- Écriture : dans des worktrees, branches et espaces de sortie isolés ; aucune suppression ou réécriture des sources originales.
- Réseau et exécution : sandbox, permissions minimales, quotas et journaux.
- Privilèges : aucun accès administrateur permanent ni capacité générale « faire ce que tu veux ». Élévation temporaire, limitée à une action précise, avec validation humaine pour les changements sensibles ou irréversibles.
- Coûts : aucun achat, abonnement, dépense ou utilisation payante non autorisée.
- Git : pas de reset destructif, push, merge de lignées ou publication sans règle d'autorisation explicite.
- Données : pas de partage de données privées ou d'entraînement externe implicite.
- Données personnelles : ne pas créer de dossier exhaustif sur la personne ni aspirer les catégories sensibles (santé, relations, finances, identifiants) dans la connaissance produit. Minimiser, cloisonner et exclure les données non nécessaires à Polygone ; les exports personnels restent dans leur domaine privé.
- Produit : une proposition ne modifie pas la vision fondatrice sans confirmation ; les détails techniques réversibles peuvent être choisis et testés par les agents.

## 8. Mesures de complétude

Un tableau de bord doit afficher par support et source :

- fichiers découverts / fichiers attendus ;
- octets inventoriés ;
- archives ouvertes et membres parcourus ;
- conversations, messages, notes et pièces jointes lus ;
- objets extraits, indexés et vérifiés ;
- doublons exacts et versions liées ;
- erreurs, sources inaccessibles et formats inconnus ;
- progression par connecteur et date du dernier passage ;
- couverture des références de preuve et des affirmations fondatrices.

Le statut global « exhaustif » est interdit tant qu'il reste des sources déclarées non lues, des erreurs inexpliquées ou des compteurs qui ne concordent pas. On peut annoncer un périmètre précis, par exemple « 100 % des 14 archives Bear accessibles traitées », mais pas « toutes les données du fondateur » si iCloud, un volume externe ou un export demeure incomplet.

## 9. État connu des sources au 2026-11-22

Les chemins et limites mesurés sont consignés dans `docs/prototypes/KNOWLEDGE-CORPUS-INVENTORY-2026-11-22.md`. Découvertes importantes :

- SSD interne : `~/Downloads/Data Graph/state.db.bak` (2,24 Go), `~/Downloads/Data Graph/extract-polygone/` (messages et sessions JSONL), base Hermes active `~/.hermes/state.db`, base spécialisée `~/polygone-resume/data/polygone_resume.db` ;
- export ChatGPT : `~/Downloads/Telegram Desktop/ChatExport_2026-11-22/files/ChatGPT.zip`, avec `conversations.json` de 162,6 Mo et médias ; quatre copies candidates ont la même empreinte SHA-256, donc une seule archive source distincte ;
- Bear : snapshots datés de mars à août 2026 dans le dossier Telegram, septembre dans `Data Graph`, et novembre via iCloud ; les versions doivent être comparées note par note ;
- Spotify : exports de compte, historiques d'écoute étendus et logs techniques dans le dossier Telegram ; plusieurs copies candidates ;
- SSD externe Transcend : volume monté, 386 Go libres lors de l'inventaire ; archive `polygone-archive/home-lvs-snapshot/` et autres sauvegardes à inventorier récursivement ;
- iCloud : remote rclone `l-vs:` et index `~/Ops/backups/icloud-index/`, copie de sélection partielle ;
- le SSD interne ne disposait que d'environ 29 Go libres lors de l'inventaire : les archives doivent être lues en flux, sans extraire en double plusieurs gigaoctets.

Ces sources ne sont pas toutes intégrées. Les étapes suivantes sont l'inventaire complet des supports, la lecture intégrale des exports ChatGPT/Bear/Spotify, la réconciliation des sessions Hermes et la vérification des snapshots externes/iCloud.

## 10. Critère de réussite

Un agent qui reçoit « termine Polygone » doit pouvoir découvrir et lire le corpus entier, reconstituer la vision à partir des preuves, vérifier l'état réel du code, repérer les travaux dispersés, décider de la meilleure séquence d'exécution, produire les changements et les tests, puis continuer à améliorer le résultat jusqu'aux critères de livraison. Il ne doit ni attendre que le fondateur lui donne les bons fichiers, ni inventer ce qu'il n'a pas retrouvé, ni déclarer fini ce qu'il n'a pas vérifié.


## Correctif de provenance — vérification sémantique obligatoire (2026-11-22)

Le champ `project=polygone` de l'ancien export est une étiquette d'import, **pas une preuve que toute la session concerne Polygone**. La première session relue intégralement dans cette file portait sur SOE / super-intelligence symbiotique ; elle a donc été reclassée `other_project_soe`, sans extraire de décision Polygone.

Règles désormais obligatoires :

- Toute session issue de ce lot commence comme `candidate_polygone_history`. La revue doit confirmer Polygone ou la reclasser vers le projet réel avant extraction.
- Rapprocher l'historique par la clé composite `(project, session_id)`. Des messages HomeTV partagent des identifiants avec des sessions étiquetées Polygone ; les rattacher par `session_id` seul mélange les projets.
- Le lot d'historique contient 85 469 messages étiquetés Polygone. Une séparation du registre a identifié 2 182 sessions cron (19 541 messages) qui relèvent du workflow d'agent, et non des exigences fondatrices. Il reste 1 522 sessions non planifiées candidates (65 466 messages dans la file de couverture), à lire et confirmer ; 129 messages sont orphelins dans 64 groupes sans session correspondante. Le lot contient aussi 900 messages DeepSeek et 36 829 messages HomeTV, à garder dans leurs domaines respectifs.
- 1 234 entrées de session étiquetées Polygone n'ont aucun message correspondant au même projet. Les conserver dans le registre, sans les interpréter comme des conversations vides confirmées.
- 19 221 lignes sont des copies exactes entre origines avec même projet, session, rôle, horodatage et empreinte. Préserver chaque provenance ; ne pas supprimer les répétitions réelles à des horodatages différents.
- Un message `user` peut être une citation externe, un bloc de compaction ou contenir un bloc mémoire injecté. Segmenter le texte avant de classer une déclaration comme fondatrice.
- Les conversations DeepSeek récupérées le 4 novembre sont partielles : 143 conversations complètes, fin tronquée. Voir le rapport de récupération dans le corpus local.

Les preuves fondatrices déjà examinées sont regroupées dans `docs/knowledge/FOUNDER-EVIDENCE-BATCH-001.md`. Le statut d'extraction et les anomalies chiffrées sont dans `/home/lvs0/Ops/knowledge-corpus-v2/CORPUS-STATUS.md`.

## Charte d'exécution autonome du fondateur

Une instruction explicite du 2 mai 2026 demande à l'agent de travailler en boucle fermée :

1. Avant chaque action, évaluer brièvement l'efficacité attendue, le risque pour l'intégrité des données et le coût en ressources.
2. Après chaque action, vérifier le résultat concret. En cas d'échec, lire les logs, identifier la cause probable et essayer une correction bornée avant de solliciter l'utilisateur.
3. Explorer l'environnement, les fichiers et les documentations disponibles lorsqu'un obstacle survient.
4. Simuler ou sauvegarder avant toute opération irréversible ; tenir un journal de bord des changements.
5. Réutiliser et archiver les méthodes qui ont réussi.

Cette charte doit accélérer l'exécution sans encourager les modifications aveugles : les permissions, la confidentialité, les sauvegardes et les garde-fous de la machine restent prioritaires. L'agent expose un plan court, les décisions, les risques et les preuves ; il ne publie pas de raisonnement privé. Voir docs/knowledge/FOUNDER-EVIDENCE-BATCH-004.md, E-018.
