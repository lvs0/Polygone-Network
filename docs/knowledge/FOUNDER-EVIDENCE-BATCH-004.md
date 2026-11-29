# Preuves fondatrices — batch 004 : discipline et autonomie des agents

**Date de revue :** 2026-11-22  
**Instantané daté :** revue historique d’une session du 2026-05-02, effectuée le 2026-11-22.  
**Source historique :** session polygone_resume / 20260502_140220_287bf201 · 2026-05-02  
**Statut :** messages utilisateur/assistant relus ; sorties d'outils parcourues et résultats vérifiés.

## E-018 — Charte d'exécution d'un agent autonome

**Classe :** FOUNDER_EXPLICIT.  
**Source :** message utilisateur 1355 · 2026-05-02.

Le fondateur donne à Hermes une règle de travail en cinq axes :

1. Avant une action, évaluer l'efficacité de l'approche, les risques pour l'intégrité du système et l'usage des ressources.
2. Après chaque action, contrôler le résultat ; en cas d'erreur, lire le journal, chercher la cause et essayer une voie de correction plutôt que demander immédiatement à l'utilisateur de diagnostiquer.
3. En cas d'obstacle, explorer les fichiers, la documentation et les journaux disponibles avant de conclure.
4. Ne pas effectuer d'action irréversible sans simulation préalable ou sauvegarde ; maintenir un journal de bord des modifications.
5. Archiver les méthodes qui ont réussi pour pouvoir les réutiliser.

**Traduction opérationnelle actuelle :**
- faire un précontrôle court des risques, du coût et de la réversibilité ;
- vérifier chaque résultat avec un test ou une preuve concrète ;
- diagnostiquer les échecs à partir des traces disponibles et essayer une alternative bornée ;
- sauvegarder avant toute modification irréversible ou destructive ;
- consigner fichier, changement, preuve, test et état final ;
- transformer les méthodes répétables en procédures réutilisables.

La demande historique mentionne la réflexion récursive. L'agent peut utiliser son raisonnement interne, mais doit restituer un résumé de décision, les hypothèses, les risques et les preuves, pas une transcription de raisonnement privé.

## E-019 — Fragment Dispatch : compétence de procédure, pas fonctionnalité livrée

**Classe :** AI_PROPOSAL accepté comme document de travail ; pas de décision d'implémentation.  
**Sources :** messages utilisateur 1320, 1328 et 1335 ; reçus d'outils 1324–1327.

Le déclencheur était une question d'un workflow automatisé proposant de créer une compétence pour améliorer le dispatch de fragments. Le fondateur a accepté la création du skill, puis a demandé si Polygone possédait déjà des nœuds. Après une réponse indiquant que le module Node était encore un placeholder, le fondateur a répondu : « non tu vas tout avoir bientot ».

Le reçu confirme la création historique de la compétence Hermes polygone-fragment-dispatch sous /home/l-vs/.hermes/skills/devops/. Elle contenait un plan de travail (fragment_dispatch.rs, isolation, tests, CI, documentation). Le chemin historique n'existe pas sous le répertoire Hermes actif /home/lvs0 vérifié lors de cette revue.

**Conclusion :** le skill était une procédure de travail créée hors du dépôt ; ce n'était ni du code Rust intégré, ni un scheduler, ni une preuve de nœuds P2P actifs. La réponse du fondateur ne donne pas l'autorisation de commencer immédiatement l'implémentation des nœuds dans cette session.

## E-020 — La tentative OpenRouter n'a pas satisfait la condition de mise par défaut

**Classe :** FOUNDER_EXPLICIT pour la condition ; résultats d'outil pour les codes d'erreur.  
**Sources :** messages utilisateur 1337, 1363 et 1368 ; résultats d'outils 1360, 1366, 1370 et 1386.

Le fondateur demande de tester un modèle précis, puis indique de le mettre par défaut uniquement s'il fonctionne et de placer openrouter:auto en premier fallback après vérification.

Résultats conservés :
- La variante avec suffixe :fr a renvoyé HTTP 404, aucun endpoint disponible.
- La variante :free a renvoyé HTTP 402 : limite de dépenses du fournisseur Venice dépassée.
- Une autre suggestion de modèle gratuit a renvoyé 404.
- La vérification de l'alias openrouter:auto n'a pas abouti : l'outil web a échoué sur une dépendance Python manquante (duckduckgo_search).

**Conclusion :** aucun test d'inférence réussi n'a validé le modèle demandé. La condition « si ça marche, mets-le par défaut » n'était pas remplie. Des sorties d'outils indiquent qu'une modification du fournisseur et des fallbacks a malgré tout été tentée ; l'état actuel de la configuration n'a pas été vérifié dans cette revue. Ne pas présenter cette configuration historique comme actuelle ou validée.

## E-021 — Hygiène des secrets dans le corpus

**Classe :** constat de sécurité issu de la session, valeur volontairement exclue.

Un message utilisateur ancien contenait un jeton d'API en clair. Sa valeur n'est reproduite ni dans ce document ni dans les preuves de projet. Le corpus source original est conservé sans modification ; l'interface de lecture du corpus doit masquer les motifs reconnaissables de clés et de jetons avant affichage ou recherche.

**Action de sécurité recommandée :** révoquer et régénérer le jeton s'il est encore actif. Ne jamais recopier de valeur d'identification dans un journal de projet.

## Périmètre et état du code

- Aucun code de dispatch n'a été validé ou intégré dans Polygone à partir de cette session.
- Le skill de procédure ne remplace pas l'architecture adaptative Network décrite dans les documents actuels.
- Le test OpenRouter est une opération de configuration Hermes, distincte des livrables Polygone.
- Les anciens chemins de compte utilisateur et les anciens états de configuration ne doivent pas être pris pour l'état actuel de Hope.

## Référence locale

Corpus : /home/lvs0/Ops/knowledge-corpus-v2/corpus.sqlite3  
Session : polygone_resume / 20260502_140220_287bf201  
Lecteur : /home/lvs0/Ops/knowledge-corpus-v2/corpus_cli.py
