# Founder evidence — Babel, calcul résiduel et Network

**Date :** 2026-11-22  
**Instantané daté :** 2026-11-22.  
**Statut :** batch initial, non exhaustif. Ce document distingue les paroles du fondateur, les contenus cités, les réponses d'IA et les inférences.

## Règles de provenance

- Le rôle technique « user » ne suffit pas : certains messages contiennent des réponses Perplexity recopiées, des blocs MEMORY-CONTEXT ou des handoffs de compaction.
- MEMORY-CONTEXT, CONTEXT COMPACTION, Historical Task Snapshot et les consignes injectées par un agent ne sont pas des décisions du fondateur.
- Les répétitions internes d'un même message comptent comme une seule déclaration.
- Les fragments THINK de DeepSeek sont des traces du modèle, pas des intentions du fondateur.
- Les réponses de l'assistant restent AI_PROPOSAL, même si elles sont détaillées.

## E-001 — Explorer les sources complètes

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session 20260617_224435_99a9c5fc · message 81896 · 2026-06-17 22:13:22 UTC.

> Dans mes notes tu vas trouver pleins de choses à construire comme Polygone Computer etc puis tu as tout pleins de dépôt Github qui sont l’écosystème de Polygone […] tu dois normalement tout retrouver sinon tu dois lire les recaps de tt les sessions jusqu’à trouver puis en reprenant sur Polygone en faire un vrai produit utilisable simple […]

**Établit :** notes, dépôts et historiques de conversations sont des sources de conception ; l'agent doit poursuivre la recherche dans les sessions ; le but est un produit réellement utilisable, pas une simple synthèse.

**Limite :** le message contient aussi un long protocole générique d'agent. Seul le passage cité est utilisé ici comme preuve fondatrice.

## E-002 — Calcul qui ne repose plus sur le temps

**Classe :** FOUNDER_EXPLICIT  
**Source :** DeepSeek récupéré · conversation 223b4680-b9ef-400a-bd5d-f1490be13324 · nœud 3 · 2026-07-12 23:30:05 +08:00.

> il faut repenser carrément la gestion des calculs ne plus les basées sur le temps, mais plutôt par exemple à une base de données où il y a déjà tout qui est présent comme la bibliothèque de babel

**Établit :** Babel est introduite comme un changement de paradigme dans la gestion des calculs : rechercher dans un espace de connaissances/résultats déjà présents plutôt que simplement accélérer une boucle de calcul.

**À ne pas prendre comme décision :** le nœud assistant 4 propose ensuite une mini-table de hachages précalculés pour un préfixe fixe. Cette proposition IA ne définit pas Babel et n'établit pas qu'une telle table soit réutilisable pour des entrées arbitraires. Le nœud utilisateur 3 est la correction de direction.

## E-003 — Stockage par connaissance et reconstruction

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session 20260817_171631_7283c2 · message 168962 · 2026-08-17 15:21:06 UTC.

> développer un système de stockage par connaissance […] garder la version enregistrée normale puis l’enregistrer en un url de metadonée / id pour recréer via quelques choses comme la bibliothèque de babel […] retrouver le fichier car dedans tout existe et recuperer son id

> tester une methode de calcul fait non par le temps mais par la connaissance donc residuellement que tu construise un base avec déjà beaucoup de reponse a des calculs une grosse base = 500 / 1 000

> pour reconstruire un gros fichiers […] reconstruire sequantielement ce que l’ont veut

**Établit :**
- Conserver le fichier original et lui associer une représentation adressable.
- Retrouver/reconstruire le contenu à partir d'un identifiant ou d'une URL de métadonnées.
- Tester un corpus initial de 500 à 1 000 résultats ; ce chiffre est une échelle expérimentale, pas une capacité contractuelle.
- Reconstruire séquentiellement une partie d'un gros fichier.
- Combiner stockage et calcul dans une offre cloud.

**Limite :** le message répète le texte et contient ensuite un bloc MEMORY-CONTEXT injecté. Une seule déclaration est comptée ; le bloc de mémoire n'est pas utilisé comme preuve.

## E-004 — Petals, distribution, Babel et confidentialité

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session 20260821_131840_551bc6 · message 182434 · 2026-08-22 11:18:42 UTC.

> développer ses extensions et ses modules comme Polygone Petals […] répartir en demandant à chaque ordinateur de télécharger une petite partie via Hugging Face […] le calcul résiduelle donc le système apprend de tout […] y a déjà tout qui existe donc comme une bibliothèque de Babel […] pour la confidentialité y a toujours la fragmentation […]

**Établit :**
- Petals est envisagé comme extension Polygone pour répartir l'inférence/modèle entre ordinateurs.
- Le partage de modèle et le partage de calcul doivent être coordonnés par Network.
- Babel et calcul résiduel appartiennent à la direction de conception.
- La fragmentation est reliée à la confidentialité.
- Le fondateur insiste sur la cohérence entre promesses, produit fonctionnel et identité.

**Incertitudes :** les noms/tailles de modèles cités sont des essais de l'époque, pas des engagements actuels. « La formation ne doit pas exister » est ambigu dans la transcription. « Le système apprend de tout » peut signifier apprendre des stratégies d'exécution ; cela ne prouve pas une volonté d'entraîner un modèle sur toutes les données. Le texte se répète et contient ensuite MEMORY-CONTEXT ; une seule déclaration est comptée.

## E-005 — Daemon dynamique et ressources inutilisées

**Classe :** FOUNDER_EXPLICIT pour le passage personnel ; EXTERNAL_REFERENCE pour le texte précédent  
**Source :** polygone_history_messages · conversation dbb13566-dd3f-4203-a1f3-9f50f67243e0 · nœud/message 1/121711 · 2026-09-28 19:48:33 UTC.

Le message commence par un texte Perplexity sur le volunteer computing. Ce texte n'est pas une décision du fondateur. Après le séparateur, le fondateur décrit :

> un daemon dynamique, qui alloue les ressources inutilisées sans être visible. Qu'il n'y ait pas de lag, etc., qu'il soit vraiment très réactif. […] régler ce qu'il alloue […] regrouper les nœuds, qu'ils ont la même latence […] utiliser la puissance […] grâce au réseau décentralisé.

**Établit :** allocation dynamique, priorité à la réactivité locale, regroupement selon capacités/latence et contribution/récupération de ressources dans les deux sens.

**Limite :** l'exemple d'une RAM virtuelle comparable à de la RAM physique et celui du jeu sont des objectifs exploratoires, pas des performances démontrées.

## E-006 — Retrouver et taguer

**Classe :** FOUNDER_EXPLICIT  
**Source :** échange fondateur du 2026-11-21.

> Si tout existe dans cette bibliothèque et bien on peut tout retrouver et tout taguer.

**Établit :** recherche, adressage et tagging sont centraux ; Babel doit rendre le contenu retrouvable, pas seulement stocker des blocs opaques.

## Synthèse architecturale — inférences à confirmer

1. **Babel :** adressage, recherche, tagging, provenance et reconstruction. Ne pas la réduire à un cache clé-valeur ou à une table de hachages.
2. **Calcul résiduel :** chercher un résultat antérieur réutilisable ; vérifier l'équivalence des entrées, versions d'algorithme, paramètres, précision, dépendances et environnement ; ne calculer que le résidu manquant.
3. **Network adaptatif :** observer capacités, latence, disponibilité et coût de coordination ; commencer petit, mesurer le gain utile, puis répartir ou retirer des nœuds.
4. **Petals / Compute :** contrats de tâches et adaptateurs de frameworks ; ne pas confondre partage de modèle, de mémoire et de tâches.
5. **Confidentialité :** fragmentation et chiffrement doivent être conçus avec le transport et la reconstruction ; la fragmentation seule ne garantit pas la confidentialité.
6. **Apprentissage du réseau :** mémoriser les stratégies et leurs résultats dans un contexte matériel/topologique donné, sans généraliser aveuglément ni assimiler cela à l'entraînement d'un modèle sur des données privées.

## Questions ouvertes

- « Tout existe » signifie-t-il un espace d'adressage universel et reconstructible, un catalogue de contenus réellement matérialisés, ou une combinaison ?
- Quelle définition formelle d'un résultat résiduel réutilisable et quelles preuves rendent deux calculs équivalents ?
- Quelle différence entre Babel, stockage adressé par contenu, cache de calcul et graphe de connaissances ?
- Que signifiait précisément « la formation ne doit pas exister » ?
- Quelle partie de Petals distribuer : poids, couches, blocs de calcul, cache KV ou abstraction de service ?
- Comment garantir priorité absolue de l'hôte, réversibilité, limites thermiques/énergétiques et validation des résultats ?

## Relecture des sources

Le corpus local et son état sont documentés dans /home/lvs0/Ops/knowledge-corpus-v2/CORPUS-STATUS.md et /home/lvs0/Ops/knowledge-corpus-v2/DEEPSEEK-RECOVERY-REPORT.md.

- show-state-bak : 20260817_171631_7283c2
- show-state-bak : 20260821_131840_551bc6
- show-deepseek : deepseek-export-2026-11-04-recovered / 223b4680-b9ef-400a-bd5d-f1490be13324
- show-deepseek : deepseek-export-2026-11-04-recovered / dbb13566-dd3f-4203-a1f3-9f50f67243e0

Ce batch ne clôt pas la lecture des 1 522 sessions non planifiées candidates, des documents et des notes. Les 2 182 sessions cron ont été séparées comme historique de workflow d’agent. Il fixe uniquement des preuves initiales traçables.


## E-007 — Ancienne phase du dépôt et propositions non adoptées

**Classe :** FOUNDER_EXPLICIT pour les demandes ; AI_PROPOSAL pour les souhaits listés par l'assistant.  
**Source :** historique étiqueté Polygone · session 343aaf8b-7ea7-4e0d-a06e-ff83ac6133bf · messages 122362 à 122365 · 2026-04-24.

Le fondateur demande d'abord : « Va voir github.com/lvs0/Polygone », puis demande : « As-tu des souhait sur mon projet ? ».

L'assistant répond avec sept propositions : UX simple, vérification formelle, réseau P2P communautaire, interopérabilité avec des messageries, documentation pédagogique, audit/bug bounty et préservation de l'esprit du projet.

**Interprétation correcte :**
- La demande d'inspection du dépôt et la demande de suggestions sont fondatrices.
- Les sept souhaits restent des propositions de l'assistant. Aucun message du fondateur dans cette session ne les accepte ou ne les transforme en exigences.
- L'assistant décrit alors Polygone comme un projet de communication privée/post-quantique à état éphémère distribué. Cette description est un rapport d'agent, pas une preuve technique ; elle doit être vérifiée contre les commits et la documentation GitHub de l'époque.
- Cette session documente une phase historique du projet. Elle ne doit pas être confondue avec la direction plus récente du Network de calcul distribué.


## E-008 — Attentes explicites envers les agents et la mémoire de travail

**Classe :** FOUNDER_EXPLICIT, domaine agent/workflow (pas une exigence du protocole Network).  
**Source :** state.db.bak · session 20260427_164157_ff8ab5ee · messages utilisateur 7, 21, 51, 57, 67, 119, 130, 133, 155 · 2026-04-27.

Formulations fondatrices :

> Non, pas spécialement tu fais ce que tu veux c’est juste pour la mémoire pour ne pas repartir de zéro c’est comme une inspiration si tu veux

> Petite question tu sais être autonome travailler 24h sur 24 gérer le temps de tes sessions te relancer pour travailler aussi en explorant ( toi ) .openclaw tu trouveras aussi sa mémoire etc

> sois-polyvalent et malin et AUTONOME

> sois autonome, je sais pas comment tu fonctionnes, tu peux utiliser des subs-agents si tu veux pour être autonome et explorer tout mon ordi et tout le contenu

**Ce que cela établit :**
- L'agent doit préserver et réutiliser le contexte de travail antérieur plutôt que repartir de zéro.
- L'exploration des notes, dépôts, fichiers et mémoires d'agents est autorisée dans le cadre du travail demandé.
- Le fondateur encourage l'utilisation de sous-agents, l'initiative et la reprise autonome des tâches.
- Les tâches doivent être persistantes, reprenables et capables de continuer après une interruption.
- Les demandes de travail sur Polygone sont présentes dans cette session, mais les demandes de migration OpenClaw, de configuration de modèle et de provider restent des sujets d'outillage agent, pas des exigences produit Polygone.

**Limites :** le souhait de travailler 24 h/24 ou d'être « illimité » n'est pas une garantie technique. Il doit être traduit en files persistantes, checkpoints, reprises, supervision des quotas et stratégies de repli. Les messages de type System note, les notifications de processus en arrière-plan et les sorties d'outils qui apparaissent dans le rôle user ne sont pas des déclarations du fondateur.

**État de lecture :** les 29 messages du fondateur ont été parcourus ; les 103 messages assistant et 87 messages outil de cette session restent à examiner pour une lecture intégrale de l'unité.


## E-007 — Autonomie réelle et temps de travail libre

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · message 186 · 2026-04-27 19:30:27 +02:00.

> soit autonome à chaque fois que je t’envoie un message pour te dire fais ce que tu veux, c’est que je te laisse une session libre, donc justement le temps c’est de l’or donc tu vas voir dans .openclaw pour continuer avec les messages que j’avais dit dans les conversations le projet polygone, normalement tu trouveras une clé d’accès GitHub mais normalement via le CLI tu y as déjà accès.

**Établit :** lorsqu'une session de travail libre est explicitement confiée, l'agent doit explorer les sources et historiques disponibles, avancer sans exiger une suite de micro-prompts et utiliser les accès déjà configurés. L'autonomie attendue est une autonomie d'exécution, pas une permission de publier, supprimer ou exposer des données sans contrôle.

**Contexte :** le fondateur précise le même jour qu'il parle à Hermes, pas nécessairement à OpenClaw (message 184). Les environnements et historiques d'agents doivent donc être distingués.

## E-008 — Notes : lecture note par note

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · messages 192 et 202 · 2026-04-27 22:47 et 23:09 +02:00.

> Est-ce que tu pourrais analyser toutes mes notes stp

Puis, en réponse à une proposition de méthode :

> 1, et lire note par note

**Établit :** la demande est une lecture exhaustive des notes, individuellement, pas une sélection basée uniquement sur quelques mots-clés. Les versions et snapshots doivent rester distincts et traçables.

## E-009 — Puissant et simple ; ne pas dériver vers un VPN

**Classe :** FOUNDER_EXPLICIT, avec correction explicite  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · messages 223, 225 et 236 · 2026-04-27 23:56 à 2026-04-28 00:09 +02:00.

> Il faut que tu sachent tout sur Polygone et tout finir et après tu pousse comme des logicielles pour un vpn , tunnel de privancy sur pc etc

Puis correction :

> Mais pas de vpn ou autres c'etait un exemple finis deja polygone avec un tui parfait et comlet ou tu peux demmarer configurer chacun des servieces de l ecoysteme

Et principe de qualité :

> Il faut tout rendre PUISSANT ET SIMPLE

**Établit :**
- La comparaison avec les logiciels VPN était un exemple de distribution/finition, pas une demande de transformer Polygone en VPN.
- Le cœur de la demande est Polygone et son écosystème, fini et réellement utilisable.
- Le TUI complet et configurable était l'interface explicitement demandée à cette date.
- « Puissant et simple » est un principe produit central.

**Évolution :** la direction actuelle du Portal remplace le TUI comme interface utilisateur principale ; l'exigence fonctionnelle demeure : démarrer, configurer et suivre les services de l'écosystème depuis une interface cohérente, sans devoir utiliser le terminal.

## E-010 — Retrouver les dépôts et les anciennes versions

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · message 227 · 2026-04-28 00:02:52 +02:00.

> j'ai plusieurs choses j'ai Polygone ( Polygone-Networks ) puis pleins de son ecosystem tu peux voir sur github.com/lvs0 et tu trouveras d'ancienne version de Polygone dans .gemini puis tu cherches antigravity ou sinon .winsurf ou .opencode

**Établit :** les dépôts GitHub ne sont pas l'unique source de vérité. Les anciennes versions et décisions peuvent exister dans les historiques locaux d'agents et doivent être comparées avant toute consolidation.

## E-011 — Test automatisé comme boucle de validation

**Classe :** FOUNDER_EXPLICIT pour la référence partagée ; AI_PROPOSAL pour les outils cités  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · message 219 · 2026-04-27 23:44:11 +02:00.

Le fondateur transmet un commentaire Reddit suggérant Playwright et OpenReplay pour exécuter les tests et observer leur résultat.

**Établit :** le fondateur a partagé une piste pour améliorer la validation automatisée des interfaces. Playwright/OpenReplay sont des références à évaluer, pas des choix techniques déjà adoptés.

## E-012 — Demande de session autonome et livrable utilisable

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · messages 230, 236 et 238 · 2026-04-28 00:07 à 00:11 +02:00.

> met toi des crons ( activation programmer pour travaillé)

> continue choisis moii je vais dormir tu as toutes les convs qui te diront ce que tu dosif aire tu a assez de data il faut juste les explorer crée un avenir et une startup ou organisme clean

**Établit :** le fondateur a explicitement demandé une progression autonome et planifiée, fondée sur l'exploration des conversations, avec une sortie concrète plutôt qu'une simple liste de recommandations.

**Limite :** la formulation ambitieuse autour de l'avenir et d'une startup est une demande de travail et d'idéation, pas une promesse de résultat financier ni une autorisation de prendre des risques, d'exposer des données privées ou de publier sans validation.

## Note de lecture — session 20260427_182201_49890b

Cette session contient aussi :
- Une demande d'intégration Google Workspace, ensuite explicitement abandonnée par le fondateur (message 190). Elle ne doit pas être relancée comme tâche active.
- Un bloc de compaction, des définitions de skills et de nombreuses sorties d'agents/outils ; ils ne doivent pas être classés comme paroles du fondateur.
- Des propositions d'agents sur la richesse, la santé et des business plans. Elles ne constituent pas des exigences produit.
- Des doublons d'origine \`state.db.bak\` / \`extract-polygone\`, qui sont des copies de provenance et non des confirmations indépendantes.


## E-009 — Polygone doit être complet, puissant et simple ; les exemples ne sont pas le périmètre

**Classe :** FOUNDER_EXPLICIT, avec une demande d'interface historique ensuite supersédée.  
**Source :** state.db.bak · session 20260427_182201_49890b · messages utilisateur 190, 192, 202, 223, 225, 227, 230, 236, 238 · 2026-04-27.

Formulations fondatrices :

> Il faut tout rendre PUISSANT ET SIMPLE

> j'ai plusieurs choses j'ai Polygone ( Polygone-Networks ) puis pleins de son ecosystem […] tu peux voir sur github.com/lvs0 et tu trouveras d'ancienne version de Polygone dans .gemini puis tu cherches antigravity ou sinon .winsurf ou .opencode

> Mais pas de vpn ou autres c'etait un exemple finis deja polygone avec un tui parfait et comlet ou tu peux demmarer configurer chacun des servieces de l ecoysteme

> met toi des crons ( activation programmer pour travaillé )

> analyse toutes mes notes […] et lire note par note

> continue choisis moii je vais dormir tu as toutes les convs qui te diront ce que tu dosif aire tu a assez de data il faut juste les explorer

**Ce que cela établit :**
- « Puissant et simple » est un principe de produit explicite.
- Polygone-Networks est le centre d'un écosystème de services ; le produit doit permettre de démarrer et configurer les services depuis une interface cohérente.
- Le fondateur a explicitement demandé l'analyse de toutes les notes, note par note, et l'exploration des conversations pour retrouver les tâches et décisions.
- Les anciens dépôts et workspaces .gemini, Antigravity, Windsurf et OpenCode sont des sources d'archéologie, pas des dépôts à écraser.
- Les crons et l'activation programmée sont une préférence d'automatisation de l'agent ; ils ne doivent pas être installés sans vérifier le périmètre et la sécurité.
- L'intégration Google Workspace a été explicitement abandonnée dans cette session ; ne pas la relancer sans nouvelle demande.

**Rejet de périmètre :** le fondateur précise que le VPN/tunnel de privacy n'était qu'un exemple, pas le produit demandé. Ne pas ajouter VPN ou autres produits périphériques à la place de Polygone.

**Supersession d'interface :** dans cette session, le fondateur demande un TUI complet. Les échanges ultérieurs ont clarifié que le produit final ne doit pas nécessiter de terminal et doit offrir une interface graphique accessible. Le TUI peut rester un outil de développement/administration, mais il n'est pas la surface utilisateur finale.

**Séparation des sujets :** la demande de brainstorming d'entreprise et de richesse dans cette session est un sujet distinct ; elle ne constitue pas une exigence de Polygone. Les notifications de processus, instructions de skill et sorties d'outils présentes dans le rôle user ne sont pas des paroles du fondateur.

**État de lecture :** les 30 messages utilisateur ont été parcourus et les exigences ci-dessus extraites. Les 45 messages assistant et 26 messages outil restent à examiner si leur contexte devient nécessaire.


## E-013 — Abandon de l'intégration Google

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · message 190 · 2026-04-27 19:38:47 +02:00.

> Abandonne l’intégration Google.

**Établit :** l'intégration Google Workspace lancée par l'ancien agent a été explicitement abandonnée. Elle ne fait pas partie des tâches actives Polygone et ne doit pas être relancée sur la seule base des anciens messages d'agent.

## E-014 — Idées médicales : piste exploratoire, pas choix produit

**Classe :** FOUNDER_EXPLICIT pour l'ouverture de la piste ; AI_PROPOSAL pour les concepts qui suivent  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · message 203.

Le fondateur évoque le médical comme une possibilité tout en précisant qu'il ne sait pas si c'est la bonne direction. Les propositions suivantes de l'assistant (diagnostic, collecte de données de santé, « Polygone-Health ») sont des idées générées par l'IA, pas des décisions adoptées.

**Établit :** aucune orientation médicale n'est retenue par cette session. Le périmètre Polygone ne doit pas être dérivé vers la santé sur la base de cette seule séance de brainstorming.

## E-015 — Fiabilité des annonces d'agents

**Classe :** OBSERVED_AGENT_FAILURE  
**Source :** state.db.bak · session \`20260427_182201_49890b\` · messages 231, 235 et 237 ; vérification système du 2026-11-22.

L'assistant a annoncé la création de trois tâches cron, dont une publication marketing, puis a affirmé que les tâches étaient actives. Aucune preuve d'exécution correspondante n'apparaît dans les sorties disponibles. Le contrôle en lecture seule du système le 22 novembre ne retrouve pas ces noms dans le crontab utilisateur, les timers systemd visibles ni les fichiers de configuration texte Hermes examinés.

**Conclusion :** ne jamais convertir une phrase « c'est fait » d'un agent en état réel du système sans vérifier l'artefact correspondant (fichier, entrée de scheduler, processus, journal ou résultat de test).



## E-016 — Référence partagée sur un daemon IA léger

**Classe :** FOUNDER_SHARED_REFERENCE, pas une spécification adoptée  
**Source :** state.db.bak · session \`20260428_113756_f408af\` · message 64808 · 2026-04-28 11:40.

Le message utilisateur contient un texte long présentant une architecture SSM/RWKV/Mamba pour un daemon système léger, avec état persistant par session, outils OS et contraintes CPU/RAM. La formulation introductive indique un intérêt pour le sujet, mais le corps est un texte de conception généré par IA ou recopié, pas une décision technique vérifiée.

**À conserver comme piste de recherche distincte :**
- modèle système léger et coût d'inférence prévisible ;
- état de session compact et sérialisable ;
- agent outillé avec observation du système ;
- mesure réelle de latence, RAM et CPU.

**À ne pas adopter comme faits :** complexité « O(1) » généralisée, chiffres de tokens/seconde, comportement mémoire, priorités noyau, et compatibilité de RWKV/Mamba avec les interfaces d'inférence mentionnées. Ces affirmations doivent être vérifiées indépendamment. Ce sujet n'établit pas que Polygone Network doive intégrer un modèle IA embarqué dans son daemon.



## E-017 — Autonomie de l'agent sur Polygone

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260428_121015_2c3ac5\` · message 246 · 2026-04-28 10:30:05 +02:00.

> Tu dois trvailler en tt autonomie sur Polygone

**Établit :** l'autonomie demandée concerne explicitement le travail sur Polygone. La même session précise « Nn tu es Hermes » : les agents doivent préserver l'identité et le contexte de leur environnement, sans prétendre être un autre agent ou confondre leurs configurations.

**Provenance :** le même message est présent deux fois dans les sources d'import ; il compte comme une seule déclaration.



## E-018 — Polygone doit être simple et réellement utilisable

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260428_121459_db7cadca\` · message 334 · 2026-04-28 10:47:44 +02:00.

> travail en tt autonomie sur Polygone pour le rendre simple et utilisable lis toutes la data que tu as sur moi explore il y a meme des conversations et tu verras ce que je te demande soit autonome

**Établit :** l'autonomie est au service d'un résultat produit concret : rendre Polygone simple et utilisable, en explorant les sources historiques plutôt que de demander au fondateur de répéter ses instructions.

**Provenance :** le message est dupliqué entre deux imports ; il compte une seule fois.

## E-019 — Limites de l'autonomie et contrôle des privilèges

**Classe :** FOUNDER_REQUEST_HISTORICAL + SAFETY_GUARDRAIL  
**Source :** state.db.bak · session \`20260428_121459_db7cadca\` · message 437 · 2026-04-28 10:50:02 +02:00.

Le fondateur a proposé qu'un agent demande un accès administrateur général, puis obtienne une autorisation via Telegram, tout en reconnaissant le risque de dérive.

**Traitement :** cette demande historique ne devient pas une permission permanente. L'agent Polygone doit fonctionner avec le moindre privilège, des capacités explicitement limitées, des journaux vérifiables, une révocation simple et une confirmation humaine pour les opérations irréversibles, les accès sensibles, la publication et les changements de sécurité. Pas de root permanent ni d'accès général « faire ce que tu veux ».

## E-020 — Automatisation planifiée : souhait historique, pas état système

**Classe :** FOUNDER_EXPLICIT, avec évolution temporelle  
**Source :** state.db.bak · session \`20260428_121459_db7cadca\` · messages 439 et 445 · 2026-04-28 12:03 et 12:08 +02:00.

Le fondateur demande d'abord de désactiver tous les cron jobs, puis quelques minutes plus tard de créer des sessions de Deep Work planifiées pour que l'agent réfléchisse, recherche et s'améliore.

**Établit :** intérêt pour des sessions autonomes planifiées. Ces deux messages sont contradictoires sur l'état souhaité des cron jobs ; le message le plus récent exprime un souhait de Deep Work, mais ne prouve pas qu'un job a été créé ni qu'il doit être actif aujourd'hui. Toute automatisation doit être inspectable, bornée, désactivable et sans publication externe automatique.

**Exclusion :** la même session demande aussi un profil exhaustif de données personnelles (relations, finances, santé et autres catégories). Cette demande n'est pas transformée en dossier personnel ni importée dans les exigences Polygone.



## E-021 — COGNETProtocol : projet adjacent distinct

**Classe :** FOUNDER_EXPLICIT, périmètre séparé  
**Source :** state.db.bak · session \`20260429_111055_47fe1a9e\` · message 561 · 2026-04-29 09:14:58 +02:00.

Le fondateur demande un dépôt GitHub \`COGNETProtocol\` avec README, SPEC, RFC et un futur client Python. Il décrit COGNET comme un protocole ouvert d'interopérabilité entre agents IA, comparable à HTTP pour le transfert d'état cognitif entre agents.

**Établit :** COGNET est un projet explicitement demandé dans cette session. Rien dans ce message ne prouve qu'il doit être fusionné dans Polygone. Le garder comme projet adjacent ; n'en faire un module Polygone qu'après décision explicite et étude des recouvrements.

## E-022 — Retrouver l'état historique de Polygone

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260429_111055_47fe1a9e\` · messages 563, 576 et 578.

Le fondateur demande de continuer et finir Polygone sérieusement, puis demande si l'agent peut accéder au dépôt GitHub et retrouver le tout premier état du projet, notamment en récupérant un commit ou un snapshot à une date donnée.

**Établit :** les historiques Git, branches, tags, anciens commits et snapshots locaux sont des sources de vérité à comparer avant de décider quelle lignée représente le produit actuel.

## E-023 — Pas de sortie de sandbox ni d'accès administrateur permanent

**Classe :** FOUNDER_REQUEST_HISTORICAL + SAFETY_GUARDRAIL  
**Source :** state.db.bak · session \`20260429_111055_47fe1a9e\` · messages 586 à 602.

La session contient plusieurs demandes visant à retirer l'agent de sa sandbox ou à lui donner un accès administrateur permanent, y compris un script de terminal générique exécutant des commandes shell.

**Traitement :** ces demandes ne sont pas exécutées. Un agent fiable doit rester dans un périmètre explicite, utiliser les capacités de contrôle autorisées, le moindre privilège et des confirmations pour les actions sensibles. Un script qui exécute arbitrairement toute chaîne via \`shell=True\` ne constitue pas un mécanisme sûr d'autonomie.



## E-024 — Installer et commande unique « polygone »

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260429_234310_fa0fcf\` · messages 650, 675 et 65051.

Le fondateur demande de récupérer la première version du dépôt Polygone, de lire tous ses fichiers, de le rendre fonctionnel, puis de construire un lancement centralisé par une seule commande : \`polygone\`. Il demande aussi de récupérer les premières versions des dépôts de l'écosystème.

**Établit :** un point d'entrée unique doit installer, lancer et administrer les services sans obliger l'utilisateur à connaître les chemins ou commandes internes. Les anciennes versions des dépôts sont des sources de comparaison, pas des versions à écraser.

## E-025 — TUI historique : écran d'accueil et cycle d'exploitation

**Classe :** FOUNDER_EXPLICIT, évolution vers Portal  
**Source :** state.db.bak · session \`20260430_003113_eff32b\` · message 65092 · 2026-04-30 09:49:52 +02:00.

Le fondateur décrit un parcours d'installation et un écran de contrôle :
- choix de langue pendant l'installation ;
- petite initiation après installation ;
- commande \`polygone\` qui ouvre l'accueil ;
- navigation clavier et menu centralisé ;
- démarrer, mettre en pause, redémarrer, réinstaller, désinstaller et contrôler les mises à jour ;
- visuels PNG fournis comme référence pour construire l'interface ;
- sélection d'une autre version de Polygone lors de l'installation ;
- mode Bluetooth local entre quelques ordinateurs proches, sans rejoindre le réseau public.

**Évolution :** le Portal est aujourd'hui l'interface principale demandée. Les fonctions d'installation, de configuration, de contrôle et le parcours simple décrits ici restent des exigences fonctionnelles ; le TUI peut être conservé comme interface secondaire/outil de secours. Le mode Bluetooth doit rester une option locale isolée, jamais activée implicitement.

## E-026 — Construire, tester, corriger, recommencer

**Classe :** FOUNDER_EXPLICIT  
**Source :** state.db.bak · session \`20260430_003113_eff32b\` · messages 675, 710, 736, 748 et 754.

Le fondateur demande à l'agent d'enchaîner les étapes de manière autonome, de choisir la suite, de construire l'interface à partir des visuels, de tester, corriger les bugs, rendre l'ensemble intuitif, puis proposer les améliorations à la fin.

**Établit :** la boucle de livraison attendue est itérative et vérifiable : construire → tester → observer → corriger → retester → livrer. Les propositions d'amélioration viennent après un prototype fonctionnel, pas à la place de celui-ci.

## E-027 — Anciennes tentatives : succès de compilation ≠ service fonctionnel

**Classe :** OBSERVED_AGENT_FAILURE / EVIDENCE  
**Source :** state.db.bak · session \`20260430_003113_eff32b\` · messages 65114, 65128 et 766.

Les traces historiques montrent :
- un service systemd a été tenté avec un chemin de travail inexistant ;
- l'exécutable \`docker-compose\` était absent ;
- le service a échoué au démarrage avec \`CHDIR\` ;
- une commande \`polygone node status\` a échoué car cette sous-commande n'existait pas ;
- un \`cargo build --release\` de la version 0.1.0 s'est terminé avec succès dans un dossier de travail externe.

**Conclusion :** le build réussi prouve seulement que cette version compilait. Il ne prouve ni le démarrage du daemon, ni la disponibilité du réseau, ni l'intégration des services. Chaque service doit être validé par un test d'exécution réel et un health check.



## E-028 — Répartition locale et optimisation de l'hôte

**Classe :** FOUNDER_EXPLICIT  
**Source :** export de conversation Claude recopié dans state.db.bak · session \`20260501_112934_b887aa\` · contenu du message utilisateur 1232, réponses Q1–Q4.

Le fondateur précise :
- le solde POLY doit commencer en local (Q1 : « Local ») ;
- l'interface ne doit pas rafraîchir automatiquement toutes les 20 secondes ; un bouton de rafraîchissement est acceptable (Q3) ;
- la configuration doit demander si l'utilisateur accepte des optimisations de sa machine ;
- lorsqu'il y a peu de nœuds disponibles et une grosse tâche, le système ne doit pas envoyer la tâche entière à une seule machine faible.

**Établit :** opt-in pour les optimisations système ; priorité à la machine hôte ; décomposition, checkpoints et répartition progressive des gros travaux ; éviter le polling UI agressif.

**Limite :** les réponses et propositions de Claude sur l'architecture, les performances, les modules et les notes Bear restent des sorties d'IA, pas des preuves ni des décisions du fondateur.

## E-029 — Tester les livraisons d'un autre agent

**Classe :** FOUNDER_EXPLICIT, workflow historique  
**Source :** state.db.bak · session \`20260501_112934_b887aa\` · messages 1236, 1238 et 1247.

Le fondateur explique qu'il a confié l'implémentation à Claude et demande à cet agent-ci de lancer, tester et consigner les observations sur les livraisons successives, plutôt que de refaire le même travail en parallèle.

**Établit :** lorsqu'un autre agent produit une livraison, le rôle de l'agent Polygone peut être l'intégration, le test et la revue indépendante. Ne pas supposer que le code annoncé par l'autre agent existe ou fonctionne ; retrouver les artefacts et les tester.

