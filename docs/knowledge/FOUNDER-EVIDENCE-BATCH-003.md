# Preuves fondatrices — batch 003 : réseau distribué, services et consentement

**Date de revue :** 2026-11-22  
**Instantané daté :** revue de notes Bear du 15 avril 2026 effectuée le 22 novembre 2026.  
**Source :** Bear snapshot 2026-04-15 · source_id bear-859464f89cf7c6d51b2e75321cbccadf  
**Statut :** sept notes candidates relues ; les autres notes de l'archive restent à examiner.

## Source et ingestion vérifiées

Archive locale :
- Chemin : /home/lvs0/Downloads/Telegram Desktop/ChatExport_2026-11-22 (4)/files/Bear Notes 2026-04-15 à 21.43.bear2bk
- SHA-256 du fichier : d860ec4d79318ac49fa8ccf0ab6e1d3459a8a8c622f8486657841f21cff7c530
- Empreinte du manifeste ZIP : 859464f89cf7c6d51b2e75321cbccadf784cff107a828c9cdf174456dbbe7b9a
- 689 entrées, 319 notes, 50 pièces jointes, 1 409 446 octets de texte, 0 erreur d'ingestion.
- Une copie connue dans le registre des snapshots ; statut complete.

L'historique du 1er mai annonçait 317 notes et un ZIP d'environ 62 Mo. Le comptage du parseur actuel est de 319 notes. Le fichier d'origine de cette extraction historique n'a pas d'empreinte conservée permettant de prouver une identité binaire ; la date et le nom de snapshot concordent. Le compteur 319 est la mesure de référence du corpus courant.

## E-010 — Le fondateur rejette l'utilisation cachée des machines d'autrui

**Classe :** FOUNDER_EXPLICIT, avec auto-correction explicite.  
**Source :** note D8F76089-7850-470C-AD6A-56DAE23B7C2B · créée le 2026-04-05.

La note explore l'ajout de nœuds P2P à partir de ressources libres sur d'autres PC, puis envisage brièvement des agents d'arrière-plan « fantômes ». Le fondateur précise immédiatement que cela serait irrespectueux et conclut : « je pense que non c'est un peu trop » puis « c'est juste pour l'histoire de l'avoir dit ».

**Établit :** l'exploration a existé, mais la piste d'utilisation cachée ou non consentie est rejetée dans le même message. Elle ne doit pas devenir une exigence, une optimisation ni un raccourci de l'architecture.

**Contrainte de conception :** tout nœud contributeur doit être explicitement activé par son propriétaire, visible, contrôlable, stoppable et réversible. Pas d'utilisation dissimulée de ressources tierces.

## E-011 — Un ordinateur virtuel alimenté par la puissance distribuée

**Classe :** FOUNDER_EXPLICIT.  
**Source :** note D27807E4-AF39-4EC1-846D-7EDB20A525B1 · créée le 2026-04-02.

> un pc virtuel qui utilise la puissance repartie des ordi sur le reseau puis un stockage en ligne

Le fondateur explore une offre d'échange donnant accès à une puissance empruntée et à du stockage en ligne. La note pose aussi le problème des limites, de la surcharge, de la file d'attente et des petits serveurs gratuits.

**Établit :** l'idée d'une capacité distribuée présentée comme un environnement virtuel utilisable, et pas uniquement comme une liste de machines ou de workers.

**Limite :** le « PC virtuel » est une abstraction produit à préciser. Cela ne prouve pas qu'un système hétérogène puisse émuler n'importe quel matériel ou exécuter sans adaptation tous les logiciels existants.

## E-012 — Modules de l'écosystème Polygone

**Classe :** FOUNDER_EXPLICIT pour la liste initiale ; scope mixte pour le reste de la note.  
**Source :** note 97CF1EFA-C437-4AB8-AEDC-FE838137EA3C · créée le 2026-04-05.

La liste initiale des outils Polygone mentionne explicitement :
- Drive ;
- Cloud ;
- inférence IA, avec Petals comme référence ;
- service de terminal cloud / PC / CLI.

La suite de la note décrit longuement un assistant intégré à Ubuntu, un projet Loop et une interface de type assistant de bureau. Ces détails ne sont pas automatiquement des fonctionnalités de Polygone Network.

**Établit :** une vision en services composables (stockage, cloud, inférence et environnement de calcul), reliés à une infrastructure commune.

**Limite :** distinguer les services Polygone des projets applicatifs parallèles. Ne pas importer toute la spécification de l'assistant Linux dans Compute ou Network.

## E-013 — Réseau distribué orienté confidentialité

**Classe :** FOUNDER_EXPLICIT.  
**Source :** note 734E3E1A-9C9A-415A-A7F1-861D44BFAB6B · créée le 2026-03-26.

La note associe explicitement confidentialité, réseau décentralisé, inférence et fichiers, protection des données et serveurs distribués.

**Établit :** la confidentialité n'est pas une option cosmétique ; elle concerne le réseau, le calcul et le stockage.

**Limite :** « illimité » est un objectif exprimé, pas une capacité mesurée ni une promesse contractuelle.

## E-014 — Serel / Matter : piste de transport, nom non adopté

**Classe :** FOUNDER_EXPLICIT, exploration non arbitrée.  
**Source :** note FB046FAB-C81C-4FD3-ABCB-3B219DAD9D1A · créée le 2026-04-15.

Le fondateur envisage un module appelé « mater / Serel », ajoute qu'il ne faut pas le confondre avec le protocole Matter existant, et le décrit par analogie avec la radio et un réseau de connectivité de type 4G/5G, avec confidentialité.

**Établit :** une piste de transport ou de connectivité propre à l'écosystème, à étudier en cohérence avec le réseau maillé.

**Limite :** le nom, le protocole, le médium physique et les propriétés annoncées ne sont pas définis. Aucune résistance à l'interception ni couverture radio n'est démontrée par cette note. Ne pas reprendre le nom Matter comme marque ou protocole Polygone.

## E-015 — Travail autonome, versions parallèles et synthèse

**Classe :** FOUNDER_EXPLICIT.  
**Source :** note FB046FAB-C81C-4FD3-ABCB-3B219DAD9D1A · créée le 2026-04-15.

Le fondateur autorise explicitement l'exploration de plusieurs versions, leur comparaison et leur fusion, et demande de diviser le travail en phases. La référence à « 10 000 agents » figure comme une image d'ampleur de réflexion, pas comme un quota d'agents à déployer.

**Établit :** l'agent doit proposer des voies alternatives, les tester, comparer les résultats puis synthétiser les éléments qui tiennent ; il ne doit pas seulement attendre des instructions détaillées.

**Limite :** la quantité d'agents n'est pas une spécification de coût, de capacité ou d'architecture.

## E-016 — DNS distribué : idée exploratoire

**Classe :** FOUNDER_EXPLICIT, non arbitrée.  
**Source :** note FB046FAB-C81C-4FD3-ABCB-3B219DAD9D1A · créée le 2026-04-15.

Le fondateur évoque un DNS décentralisé avec traitement, par analogie avec AdGuard DNS.

**Établit :** une piste possible de service réseau complémentaire.

**Limite :** elle n'est pas dans le noyau Network/Compute actuellement défini ; aucune décision d'implémentation n'est établie.

## E-017 — Serveurs créés à l'intérieur du réseau : formulation ambiguë

**Classe :** FOUNDER_EXPLICIT, formulation exploratoire.  
**Source :** note 437E8828-3E80-42B3-8F5A-25F204A42DFB · créée le 2026-04-01.

Après une réflexion sur le calcul et la logique, la note se termine par l'idée de créer « des sortes de serveur dans le réseau ».

**Établit :** l'intuition d'environnements de calcul ou de services éphémères hébergés au sein du réseau.

**Limite :** le mécanisme attendu n'est pas explicite ; ne pas en déduire une architecture de serveur ou d'ordonnancement.

## Exclusions et idées supersédées

- **Nœuds fantômes :** auto-rejetés dans la note D8F ; ne pas les implémenter.
- **Imagerie à travers les murs par Wi-Fi :** idée séparée de la vision réseau, hautement intrusive pour la vie privée ; exclue du périmètre Polygone.
- **Monnaie/crypto pour financer le réseau :** idée historique d'avril 2026, supersédée par la décision actuelle indiquant que POLY n'est pas une cryptomonnaie et par le modèle hybride de contribution.
- **Application Frame / assistant OS :** projets applicatifs distincts ; ils peuvent devenir des clients/adaptateurs, mais ne définissent pas le cœur Network.
- **Capacité « PC virtuel » :** profil logique à définir selon les tâches réellement compatibles, pas émulation matérielle universelle.

## Suite de lecture

Ces sept notes ont été lues intégralement. Les 319 notes du snapshot restent dans la file de lecture sémantique ; le statut « complete » ci-dessus concerne uniquement l'ingestion technique de l'archive, pas l'analyse de toutes ses notes.

Références : corpus.sqlite3, bear_snapshots, source_id bear-859464f89cf7c6d51b2e75321cbccadf ; session historique polygone_resume / 20260501_175653_f9bd6353.
