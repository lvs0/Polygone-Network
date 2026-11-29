# Preuves fondatrices — batch 002 : simplicité, autonomie et livraison

**Date de revue :** 2026-11-22  
**Instantané daté :** revue historique effectuée le 2026-11-22.  
**Source historique :** polygone_resume · session 20260430_125735_baa86b · 2026-04-30  
**Statut :** extrait et réconcilié ; instantané historique, non exhaustif.

## Méthode et provenance

La session contient 145 enregistrements bruts. Après regroupement des copies exactes par rôle, horodatage, outil et contenu, elle comporte **112 messages uniques** : 13 messages utilisateur, 38 messages assistant et 61 sorties d'outils. Les 33 occurrences répétées entre extract-polygone et state.db.bak restent présentes dans le corpus avec leurs deux provenances ; elles ne sont comptées qu'une fois dans cette lecture.

Les 51 messages uniques utilisateur/assistant ont été relus. Les 61 sorties d'outils ont été parcourues et condensées en preuves de résultat, d'erreur et de fichiers produits. Les sorties volumineuses de type liste de fichiers ont été traitées comme journaux d'exécution, et non comme exigences produit.

Règles appliquées :
- Les déclarations utilisateur sont FOUNDER_EXPLICIT.
- Les réponses d'assistant et les instructions d'un résumé de compaction restent AI_PROPOSAL ou HISTORICAL_CONTEXT ; elles ne deviennent pas des décisions du fondateur.
- Les sorties d'outils attestent uniquement ce qu'elles montrent (code de sortie, fichier, chemin, taille, erreur).
- Une annonce de réussite de l'assistant ne prévaut pas sur une erreur de terminal ultérieure.

## E-007 — Une gestion simple depuis une seule commande

**Classe :** FOUNDER_EXPLICIT  
**Source :** message utilisateur 877 · 2026-04-30.

> Met tout en place que ca soit simple que je n'i que une commande a mettre dans le terminal pour tout gérer

**Établit :** le fondateur demande une surface de contrôle unifiée, simple, qui évite d'avoir à connaître les chemins, scripts et opérations système. C'est une exigence d'expérience utilisateur : une action cohérente doit piloter installation, état et cycle de vie.

**Interprétation actuelle :** conserver l'objectif de simplicité et de contrôle centralisé. Cette demande historique formulée à l'époque de la CLI ne suffit pas à imposer aujourd'hui une interface exclusivement terminal ; elle doit être rapprochée des instructions plus récentes en faveur d'un Portal graphique et d'une utilisation sans terminal obligatoire.

## E-008 — Continuer de manière autonome

**Classe :** FOUNDER_EXPLICIT  
**Sources :** messages utilisateur 831, 864, 868, 892 et 931 · 2026-04-30.

Formulations directes relevées :
- « procède a l étape suivante puis enchaine sans rn me demander »
- « Fait ça toi même »
- « execute les commande toi meme »
- « Execute toi meme les commandes je t'autoriserais si besoins »

**Établit :** le fondateur attend que l'agent enchaîne les étapes raisonnables, utilise ses outils quand ils sont disponibles et ne transforme pas chaque opération ordinaire en demande de validation. Cela ne supprime pas les limites d'autorisation pour les actions privilégiées, irréversibles, coûteuses ou portant sur des données personnelles.

## E-009 — Séparer le travail Polygone des demandes personnelles parallèles

**Classe :** FOUNDER_EXPLICIT pour la demande séparée ; SCOPE_EXCLUSION pour l'analyse Polygone.  
**Source :** message utilisateur 885 · 2026-04-30.

Le fondateur demande ensuite une intégration iPhone directe sur son poste Fedora. Cette demande est distincte de Polygone. Elle ne constitue ni un service Polygone, ni une exigence de son Network, ni une preuve de son intégration multiplateforme.

**Conséquence :** ne pas importer les préférences de bureau Fedora, les détails d'appareil ou les données personnelles associées dans la Bible produit Polygone.

## Chronologie d'exécution — faits et contre-preuves

| Étape | Preuve observée | Conclusion admissible |
|---|---|---|
| README | Un outil confirme bytes_written: 3863 ; l'assistant annonce un README v0.2.0. | Un README a été écrit dans l'ancien checkout. Son contenu n'est pas, à lui seul, une preuve de fonctionnalités livrées. |
| Compilation Rust | La sortie Cargo indique Finished release profile ... in 7.08s ; l'inventaire de target/release montre polygone-cli et polygone-server. | Le build de cette copie source semble avoir produit les deux exécutables. Cela ne prouve ni leur installation ni un test réseau. |
| Première préparation de package | La copie recherche target/release/polygone, alors que le build a produit polygone-server ; elle échoue avec FileNotFoundError. Une autre génération échoue sur une SyntaxError. | Les premiers scripts de packaging sont défectueux. |
| Archive de distribution | Un tar.gz de 198 Mo est créé et un SHA-256 est affiché. La liste de l'archive commence par run/media/l-vs/Cine/Works/... : le chemin absolu a été conservé sous la racine de l'archive. | Archive créée, mais arborescence différente de celle attendue par les instructions d'installation ultérieures. |
| Installation système | Les commandes de copie échouent sur chemin inexistant ou permissions ; le statut systemd indique Unit polygone.service not found. | Pas de preuve d'un binaire installé ni d'un service Polygone opérationnel à la fin de cet épisode. |
| polygonectl | Le fondateur rapporte commande non trouvée. Une écriture ultérieure du script est annoncée, mais aucune exécution réussie de polygonectl status/install n'est enregistrée. Le script proposé télécharge en outre une URL GitHub Release non vérifiée, attend bin/polygone que l'archive ne fournit pas et son action update réappelle install sans recompiler. | L'existence et le bon fonctionnement de la commande ne sont pas établis ; les promesses de gestion complète ne sont pas prouvées. |
| Espace disque | Des copies échouent avec Aucun espace disponible sur le périphérique ; des caches et journaux sont ensuite nettoyés. | Le manque d'espace a bloqué des étapes de packaging et d'installation. Ce n'est pas un défaut du protocole réseau. |

## Décisions et exigences extraites

1. **Simplicité opérationnelle :** réduire les opérations visibles et centraliser le contrôle.
2. **Autonomie des agents :** poursuivre les tâches en chaîne, établir soi-même le prochain pas et vérifier le résultat plutôt que s'arrêter à une liste de commandes.
3. **Preuve avant déclaration :** distinguer source compilée, binaire produit, package créé, application installée, service démarré et réseau testé. Aucun de ces états n'implique automatiquement le suivant.
4. **Périmètre produit :** la demande iPhone/Fedora est hors périmètre Polygone et reste séparée.

## Ce que cette session ne prouve pas

- Que Polygone v0.2.0 ait été installé ou démarré comme service systemd.
- Que polygonectl ait été livré et testé avec succès.
- Que le TUI ait été finalisé ou validé par test.
- Que le réseau P2P ait fonctionné entre deux machines.
- Que le code de cette archive soit la base canonique actuelle.
- Que les paramètres TUI, Bluetooth, Docker ou autres points figurant dans le résumé de compaction soient des décisions directes de cette session : ils restent des éléments d'historique à recouper avec leurs sources originales.

## Références locales

- Corpus : /home/lvs0/Ops/knowledge-corpus-v2/corpus.sqlite3
- Registre : /home/lvs0/Ops/knowledge-corpus-v2/coverage.sqlite3
- Lecteur : /home/lvs0/Ops/knowledge-corpus-v2/corpus_cli.py
- Source primaire : polygone_resume / 20260430_125735_baa86b
- Session de rappel associée, 8 enregistrements : polygone_resume / 20260430_103347_c69ef7 (relecture complète ; contenu de recherche/compaction, pas une nouvelle décision fondatrice)
