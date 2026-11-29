# Inventaire du corpus Polygone — sources internes, externes et iCloud

> **Instantané daté — 2026-11-22.** Premier inventaire ciblé, pas une déclaration de lecture exhaustive. Les sources originales ont été consultées en lecture seule. Les copies et extractions nouvelles sont placées sous `~/Ops/backups/icloud-selection/Polygone-additions/`. Aucun dépôt n'a été fusionné, réinitialisé, commité ou poussé.

## Conclusion opérationnelle

Les données existent déjà en plusieurs corpus utiles, mais ils ne sont pas reliés par une couche de recherche et de provenance commune. Le problème principal n'est pas l'absence de données : c'est la fragmentation des index, leur fraîcheur inégale, les doublons, les étiquettes de projet trop rigides et des extractions parfois limitées à des mots-clés.

**Ne pas créer une troisième base générale.** Réutiliser `polygone-resume` comme corpus conversationnel spécialisé, `Knowledge-Central` comme inventaire global des fichiers/sources, puis construire leur raccordement avec des identifiants stables et des liens trans-projets.

## 1. Sources conversationnelles

| Source | Mesure observée | Couverture / état | Action |
|---|---|---|---|
| `~/.hermes/state.db` | 80 146 messages, 1 497 sessions | Base courante ; recherche FTS : 14 514 résultats contenant « Polygone » dans 716 sessions, dont 733 messages utilisateur dans 453 sessions. Ce sont des candidats FTS, pas 14 514 exigences distinctes. | À intégrer par sessions pertinentes, avec le contexte complet et les rôles. |
| `~/Downloads/Data Graph/state.db.bak` | 169 154 messages, 5 391 sessions | Archive historique vérifiée en lecture seule ; elle contient notamment les explications d'août sur Babel et le calcul par connaissance. | Déjà partiellement ingérée dans `polygone-resume`; garder la base originale comme preuve. |
| `~/Ops/conversations-2026-11-16/hermes.jsonl` | 74 978 lignes, environ 131 Mo | Export Hermes récent, snapshot au 16 novembre ; recoupe en partie la base courante. | Comparer par hash et date avant toute importation ; ne pas compter deux fois. |
| `~/polygone-resume/data/polygone_resume.db` | 123 198 messages, 4 626 documents, 3 840 sessions | Meilleur corpus Polygone déjà interrogeable ; dernière ingestion complète observée le 18 octobre. Seulement 129 messages de l'état live plus récent étaient déjà enregistrés. | Base de travail existante à sauvegarder avant extension. |
| `~/Projects/Polygone-recovery/01-ingestion/corpus_polygone.jsonl` | 20 825 lignes, 2 230 sessions, 1 252 user / 5 674 assistant / 13 899 tool | Comparaison SHA-1 : 100 % des contenus distincts existent déjà dans `polygone-resume`. | Ne pas réimporter ; garder comme artefact dérivé/trace de récupération. |
| `~/Polygone-Atlas/_work/full-pass-20261107/founder-direct-unique.jsonl` | Corpus filtré de messages fondateur ; l'Atlas indique 1 165 messages directs uniques | Utile pour les intentions directes, mais certains éléments sont des résumés de compaction contenant des citations historiques. | Préserver la distinction message original / résumé / citation rapportée. |

### Limite de l'extraction actuelle

`polygone-resume` contient environ 59 207 `signal_quotes`. L'implémentation historique de `evidence.py` repose sur des règles et comptages de mots-clés. Ces lignes sont des **candidats à vérifier**, pas 59 207 décisions ou vérités validées. Le rôle, la date, la source et le contexte doivent être conservés.

Une recherche FTS restreinte à un projet ou limitée aux huit résultats les plus récents a déjà masqué des messages fondateurs pourtant présents dans la base. La catégorie `project` doit rester distincte d'un lien sémantique vers Polygone : une idée exprimée dans un échange HomeTV ou général peut aussi concerner Polygone. Le nouvel export ChatGPT et les snapshots Bear du SSD interne n'étaient pas dans le pipeline précédent : l'affirmation « toutes les données ont été lues » serait donc fausse à ce stade.

## 2. Index et graphes existants

### Knowledge-Central

Mesures consignées dans son inventaire : 107 256 fichiers, 20 400 empreintes, 3 912 doublons candidats, 16 bases de données, 958 entités, 3 499 relations et 4 019 sessions indexées. Le registre d'audit annonce 212 253 entrées découvertes, 33 976 lues, 4 925 analysées et 3 970 liées ; ces compteurs ont des périmètres différents et ne doivent pas être additionnés.

Test de recherche effectué le 2026-11-22 : `kc.py search 'Babel'` et la recherche de `polygone_discovery.md` n'ont pas retrouvé les sources attendues ; la recherche sur le calcul a renvoyé surtout d'anciennes conversations ChatGPT sans rapport. Le système reste utile pour l'inventaire global, mais sa recherche actuelle n'est pas une preuve de couverture sémantique du corpus Polygone.

### Bases de graphes sur Transcend

Plusieurs bases historiques sont présentes dans l'archive externe (notamment `hermes_kg.db`, `kg.db`, `kg_optimized.db` et `hermes_polygone.db`, tailles rapportées d'environ 375, 921, 225 et 51 Mo). Leur fraîcheur, leur provenance, les schémas et les relations doivent être vérifiés avant de les traiter comme une source fiable. Ne pas fusionner leurs graphes sans dédoublonnage et traçabilité.

## 3. iCloud — inventaire et récupération ciblée

Une copie de sélection iCloud avait déjà été réalisée : environ 18,533 Go et 14 258 fichiers copiés sur 14 269 attendus, avec 11 erreurs et environ 0,496 Go non copiés selon le rapport du 18 novembre. Le répertoire `~/Ops/backups/icloud-index/` contient un index de fichiers (dont `all.tsv`, environ 2,7 Mo) et des inventaires par dossier. Le remote `l-vs:` reste configuré ; l'outil utilisé est **rclone** (rsync ne se connecte pas directement au fournisseur iCloud).

Récupération ciblée du 22 novembre, sans synchronisation destructive :

- sauvegarde Bear Notes du 9 novembre, environ 188 Mo ;
- export DeepSeek du 4 novembre, environ 4,18 Mo ;
- deux notes iCloud sur le calcul et la connaissance.

Les copies et leurs empreintes sont conservées dans `~/Ops/backups/icloud-selection/Polygone-additions/` avec `SOURCE-MANIFEST.tsv`.

### Bear Notes 2026-11-09

L'archive contient 848 notes. Un premier filtre par titres, tags et concepts a identifié 58 candidates ; 46 ont un hash déjà présent dans `polygone-resume`, 12 sont nouvelles. Les nouvelles notes ont été extraites dans `bear_polygone_new.jsonl` et dans `bear-notes/` : elles comprennent quatre missions Polygone, une mission fondatrice, une mission système, trois prompts de rôles d'agents, une idée d'intégration réseau et une conversation Freebuff mixte de 4,3 Mo. La conversation mixte n'a pas été importée comme exigence Polygone sans filtrage message par message.

Les notes de mission du 7 novembre demandent explicitement de reconstruire la vision à partir des sources originales, de garder la provenance, de distinguer demande/confirmation/inférence/proposition/arbitrage et de ne pas refaire un audit général déjà effectué. La note architecture demande notamment d'étudier Babel sans lui attribuer de propriétés non démontrées.

### Autres sources iCloud

- `Polygone_R1_fichiers_et_parties` : 132 nœuds et 8 parties ; environ 129 messages ont déjà été importés dans `polygone-resume`.
- `Export Gafam/Deepseek/deepseek_data-2026-11-04.zip` : copié localement, mais l'archive n'est pas reconnue comme ZIP valide (`zipfile.is_zipfile=False`, central directory absent selon `unzip`). Aucune réparation n'a été faite sur l'original ; une récupération éventuelle doit se faire sur une copie.
- `Export Gafam/Bear Note/Bear Notes 2026-11-09` : nouvelle sauvegarde traitée ci-dessus.
- Deux notes iCloud sur le calcul et la connaissance ont été copiées localement. Ce sont des exports Perplexity mêlant réponses générées et messages bruts du fondateur : les corrections brutes indiquent que le temps est un repère statistique, que l'approche est architecturale et que le terme « symbiotique » est central ; les explications Perplexity sur la relaxation/les états stables restent des hypothèses. Une note sur les capacités de puces et une note sur Drive/Cloud/Petals étaient déjà dans la sélection locale.
- **Export ChatGPT retrouvé sur le SSD interne** : `/home/lvs0/Downloads/Telegram Desktop/ChatExport_2026-11-22/files/ChatGPT.zip` (70 190 160 octets), avec `ChatGPT/conversations.json` (162 606 413 octets), `chat.html` (165 092 729 octets), pièces jointes image/audio et métadonnées. Quatre copies dans deux dossiers Telegram ont été comparées : elles ont toutes la même empreinte SHA-256 `2dc4ae3f277bfa358ab05502237678210149d1fbc4e1cd114f01924f14571f9f` ; il s'agit d'une seule archive source dupliquée quatre fois. **La conclusion antérieure selon laquelle l'export ChatGPT n'était pas localisé est donc remplacée : il est bien présent, mais pas encore ingéré dans le corpus Polygone.**
- **Bear sur le SSD interne** : 14 fichiers snapshots visibles dans le dossier Telegram, datés du 16 mars, 23 mars, 6 avril, 8 avril, 17 avril (deux copies candidates), 27 avril, 1er mai (deux copies candidates), 16 mai, 1er juin, 13 juin, 15 juillet et 20 août 2026. Tailles observées d'environ 6 Mo à 144 Mo. S'y ajoutent l'archive du 17 septembre dans `Data Graph` et celle du 9 novembre récupérée via iCloud. Les snapshots se recouvrent ; il faut extraire chaque version, dédupliquer les contenus et préserver l'historique des modifications, sans ne lire que les notes déjà étiquetées Polygone.
- **Spotify sur le SSD interne** : `my_spotify_data.zip` (export de compte, dont playlists, recherches et historiques d'écoute), `my_spotify_data 2.zip` (Extended Streaming History 2020–2026) et `my_spotify_data 3.zip` (journaux techniques volumineux), avec des copies suffixées. Ces archives doivent être cataloguées et dédoublonnées ; séparer données musicales utiles au profil/préférences et journaux techniques, sans les mélanger aux exigences produit Polygone.
- `export.zip` dans ce dossier est un export Apple Health (XML et routes GPX), pas un export ChatGPT. Il est hors périmètre de la conception Polygone et contient des données personnelles de santé ; il n'a pas été ouvert ni importé dans le corpus Polygone.
- L'export ChatGPT de 2023–2025 (environ 162 Mo, 2 592 conversations selon l'inventaire historique) est antérieur à la période principale de Polygone ; ne pas le confondre avec l'export ChatGPT de novembre 2026.
- L'export ChatGPT de novembre 2026 reconstruit dans `Polygone-Consolidation` est incomplet/tronqué : 197 conversations récupérées, 28 retenues dans l'index contre 33 annoncées dans le manifeste, 571 messages et 182 pièces jointes référencées. Les écarts doivent être réconciliés avec le nouvel export ChatGPT retrouvé avant de le considérer complet.

## 4. Supports externes et limites d'accès

- **Transcend** : volume externe d'environ 1 To, monté ; environ 386 Go libres lors de l'inventaire. Il contient des snapshots, des bases de graphes et des archives de dépôts. Inspection non destructive uniquement.
- **Cine** : volume d'environ 232 Go signalé comme non monté avec problème MFT dans les inventaires antérieurs. Aucun montage réparateur ni écriture n'a été tenté ; son contenu n'est pas couvert.
- **SanDisk** : volume d'environ 58 Go visible ; les éléments consultés étaient deux PDF sans rapport avec Polygone.
- Le chemin historique `~/Projets/PRIME` mentionné dans les comptes rendus d'août n'a pas été retrouvé dans les espaces de travail accessibles ni dans les snapshots externes consultés. Le volume Cine inaccessible demeure une source possible, non vérifiée.

## 5. Pourquoi les données n'étaient pas exploitées ensemble

1. `polygone-resume` s'arrête à une ingestion complète du 18 octobre ; l'état Hermes courant n'est pas intégré.
2. `Knowledge-Central` inventorie beaucoup de fichiers mais sa recherche ne retrouve pas plusieurs sources Polygone connues.
3. Les corpus dérivés se recouvrent fortement ; certains ont été réimportés ou comptés avec des périmètres différents.
4. Les étiquettes de projet ne suffisent pas : les idées pertinentes sont parfois dans des conversations multi-projets.
5. Les extractions par mots-clés et les résumés de compaction mélangent parfois messages fondateur, réponses IA et outils.
6. Les archives iCloud les plus récentes (Bear, DeepSeek) n'étaient pas intégrées ; la copie iCloud est partielle.
7. Les graphes historiques ne disposent pas encore d'une validation commune de fraîcheur et de provenance.

## 6. Architecture de consolidation recommandée

1. Garder les sources originales immuables et enregistrer un `source_id`, chemin, taille, date, hash, format, version de snapshot et état d'accès.
2. Construire un manifeste exhaustif de tous les exports et snapshots présents sur le SSD interne, Transcend, SanDisk et iCloud ; les sources non accessibles ou corrompues restent visibles comme lacunes, jamais silencieusement omises.
3. Utiliser `polygone-resume` comme corpus conversationnel spécialisé existant, après sauvegarde ; ne pas créer une nouvelle base générale sans nécessité démontrée.
4. Utiliser `Knowledge-Central` pour la découverte et le registre des fichiers, puis lui donner un connecteur/requête vers le corpus Polygone plutôt que recopier aveuglément toutes les données.
4. Séparer le projet d'origine (`HomeTV`, `Polygone`, etc.) de la pertinence thématique (`Polygone/Babel`, `Polygone/Compute`, etc.).
5. Préserver les rôles et la provenance : fondateur, assistant, outil, résumé, citation historique, document externe.
6. Dédoublonner le contenu par empreinte, mais conserver tous les chemins et origines qui pointent vers le même contenu.
7. Traiter les nouveaux messages Hermes par sessions complètes ; le FTS a identifié 716 sessions candidates, à compter précisément avant import.
8. Parcourir intégralement le JSON ChatGPT (toutes les conversations, branches, rôles, outils, pièces jointes référencées) par flux et en lots ; ne pas limiter l'extraction aux titres ou mots-clés Polygone.
9. Importer tous les snapshots Bear, en conservant la provenance et les versions ; l'index doit montrer quelles notes ont été lues, dédupliquées, modifiées ou ignorées et pourquoi.
10. Parcourir les exports Spotify et leurs historiques complets ; séparer compte/playlist/recherches/écoutes des logs techniques, puis relier uniquement les faits pertinents aux bons domaines.
11. Réparer l'export DeepSeek uniquement sur une copie, puis comparer ses conversations avec les exports déjà ingérés.
12. Construire une recherche hybride (FTS + métadonnées + liens + éventuellement embeddings) avec références vers les passages sources ; les conclusions restent classées `EXPLICITE`, `CONFIRMÉ`, `DÉDUIT`, `PROPOSITION`, `À ARBITRER` ou `ABANDONNÉ`.

## 7. État des opérations du 2026-11-22

- Lecture ciblée de sources internes, externes et iCloud ; pas de copie massive de l'intégralité d'iCloud.
- Quatre fichiers iCloud copiés dans `Polygone-additions`; Bear a été extrait en 11 notes Markdown et un JSONL de 12 nouvelles notes (dont une conversation mixte).
- `Polygone-recovery` comparé par SHA-1 : aucun contenu nouveau par rapport à `polygone-resume`.
- `Knowledge-Central` testé en recherche : échec sur Babel et `polygone_discovery.md`.
- Une invocation accidentelle de `ingest_extra.py --help` a exécuté son chemin par défaut avant arrêt : elle a ajouté un journal d'ingestion R1 de 130 lignes lues / 0 nouvelle ligne. Aucun message nouveau ni suppression n'a été constaté ; le script ne prend pas en charge `--help` et ne doit pas être relancé ainsi.
- Aucun code Rust, branche, commit, push, merge ou source originale modifié. Les changements de documentation doivent rester séparés des modifications non commitées déjà présentes dans le checkout.

## Sources locales de travail

- `~/polygone-resume/data/polygone_resume.db` et `~/polygone-resume/_orchestration/`.
- `~/.hermes/state.db` et `~/Downloads/Data Graph/state.db.bak`.
- `~/Ops/conversations-2026-11-16/hermes.jsonl`.
- `~/Knowledge-Central/` et `~/Ops/backups/icloud-index/`.
- `~/Ops/backups/icloud-selection/Polygone-additions/`.
- `~/Polygone-Atlas/_work/` et `~/Projects/Polygone-recovery/`.
- Archives et graphes présents sur `/run/media/lvs0/Transcend/`.

## Addendum — état réel du corpus central au 2026-11-22

Les lignes de l'inventaire initial ci-dessus décrivent des constats intermédiaires. Le registre de couverture du corpus isolé, relu après les imports, donne les mesures suivantes :

| Source | Éléments indexés | État de lecture sémantique |
|---|---:|---|
| state.db.bak | 5 391 sessions, 179 273 messages | En attente ; l'ancienne valeur 169 154 est remplacée par le compte actuel du registre. |
| Hermes actif | 1 497 sessions, 81 269 messages | En attente. |
| Export ChatGPT retrouvé | 2 593 conversations, 50 652 messages | Importé dans knowledge-corpus-v2 ; en attente de lecture. Le contenu de l'archive s'arrête au 2 décembre 2025. |
| Bear | 6 519 versions/enregistrements de notes | Importés et recherchables ; en attente de lecture note par note. |
| DeepSeek récupéré | 143 conversations, 1 289 messages | Récupération partielle indexée ; en attente. La queue tronquée reste bloquée et séparée. |
| Spotify | 4 archives, 485 362 enregistrements | Indexé dans le domaine personnel musical, séparé des exigences Polygone. |
| Métadonnées auxiliaires state.db.bak | 6 432 lignes | En attente de classification. |
| Historique Polygone candidat | 1 500 sessions, 63 884 messages | En attente ; 7 unités extraites et 2 unités lues sont suivies séparément. |
| Workflows d'agents Polygone | 2 181 sessions, 19 523 messages | En attente de lecture et de séparation entre instructions, propositions et sorties d'outils. |
| Documents historiques Polygone | 4 626 documents | Indexés, en attente de revue et d'attribution. |

### Snapshot Bear du 15 avril 2026 retrouvé

Une archive supplémentaire, absente du premier relevé des snapshots, a été retrouvée dans un second export Telegram :

- Chemin : /home/lvs0/Downloads/Telegram Desktop/ChatExport_2026-11-22 (4)/files/Bear Notes 2026-04-15 à 21.43.bear2bk.
- SHA-256 : d860ec4d79318ac49fa8ccf0ab6e1d3459a8a8c622f8486657841f21cff7c530.
- Manifeste : 859464f89cf7c6d51b2e75321cbccadf784cff107a828c9cdf174456dbbe7b9a.
- Ingestion déjà complète dans bear_snapshots : 319 notes, 50 pièces jointes, 689 membres, 0 erreur. Source ID : bear-859464f89cf7c6d51b2e75321cbccadf.
- L'ancien échange du 1er mai annonçait 317 notes extraites dans un ZIP de 62 Mo, mais l'envoi Telegram avait échoué pour dépassement de taille et le lien web annoncé était un exemple non fonctionnel. Le compteur courant du corpus (319) prévaut ; l'identité binaire avec l'ancien fichier temporaire n'est pas prouvée faute d'empreinte historique.

Sept notes de ce snapshot ont été lues intégralement et leurs preuves sont dans docs/knowledge/FOUNDER-EVIDENCE-BATCH-003.md. L'ingestion « complete » de l'archive ne signifie pas que les 319 notes ont toutes été analysées.

**Règle de lecture :** indexé, extrait, lu, analysé et validé restent des états distincts. Aucun chiffre ci-dessus ne doit être présenté comme une compréhension exhaustive du contenu.
