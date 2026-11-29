# ADR-0003 — Premier produit et évolution du réseau Polygone

- **Statut :** accepté — décision du propriétaire
- **Date :** 2026-11-22 (consolidation de la décision explicite du 2026-11-21)
- **Périmètre :** stratégie produit, ordre de livraison et architecture évolutive
- **Sources fondatrices :** message utilisateur Hermes `82316`, session `20261121_151729_7409aa` (spécification complète du premier produit) ; clarification fondatrice du 2026-11-22 consignée dans `FOUNDER-DIRECTION-2026-11-22.md`.

## Contexte

Deux décisions du fondateur doivent être conservées ensemble, sans que l'une efface l'autre :

1. Le 2026-11-21, le fondateur a défini précisément le premier produit : un pool de calcul pair-à-pair auto-hébergé, privé et de confiance, destiné aux tâches batch indépendantes et redémarrables. Le produit utilisateur est **Polygone Compute**, contrôlé depuis **Polygone Portal**.
2. Le 2026-11-22, le fondateur a confirmé une ambition plus large : daemon universel et hétérogène, réseau adaptatif, intelligence collective de l'information et du calcul, calcul résiduel et Bibliothèque de Babel.

Ces décisions ne sont pas contradictoires si l'on distingue le premier parcours livré de l'architecture et de l'écosystème à long terme.

## Décision

### A. Premier produit — obligatoire pour le lancement initial

Polygone Compute doit d'abord permettre à un utilisateur de :

1. créer un pool privé de confiance ;
2. ajouter explicitement au moins une seconde machine Linux x86-64 ;
3. définir les ressources que chaque propriétaire accepte de partager ;
4. soumettre depuis Portal ou la CLI un job batch indépendant, immuable et vérifiable ;
5. faire exécuter ce job sur un worker réellement connecté et éligible ;
6. récupérer et vérifier le résultat depuis une interface cohérente, sans SSH manuel.

La première cible est un pool privé de deux à dix machines contrôlées par des personnes qui se connaissent ou se font explicitement confiance. Les charges initiales sont CPU et batch, indépendantes, redémarrables et compatibles avec une exécution isolée.

### B. Architecture fondatrice — direction à préserver

Le premier produit doit être construit sur des contrats et des frontières qui permettent l'évolution vers :

- Polygone Network, infrastructure de découverte, confiance, transport, coordination, capacités et ordonnancement adaptatif ;
- un daemon multiplateforme et une représentation honnête des capacités CPU, GPU, RAM, stockage et réseau ;
- l'adaptation du placement, de la décomposition et du nombre de nœuds en fonction des mesures ;
- la mémoire d'expériences et la sélection de stratégies validées ;
- le calcul résiduel et la Bibliothèque de Babel, qui restent des mécanismes distincts mais interopérables ;
- les adaptateurs SDK/framework et, ultérieurement, des profils de capacité logique.

Cette direction ne rend pas ces fonctionnalités obligatoires pour l'alpha Compute. Elles doivent être architecturées sans bloquer le MVP, puis livrées selon des preuves et des portes explicites.

### C. Hors périmètre du premier lancement

Ne pas retarder Compute Alpha pour livrer : marketplace publique anonyme, token ou DAO, paiement, inférence LLM distribuée à faible latence, entraînement de grands modèles, compatibilité universelle CUDA ou émulation matérielle GPU. Ces axes restent des possibilités futures, pas des promesses de la première version.

### D. Preuve de complétude

Un module, une API, un dashboard, un test isolé ou un document ne prouve pas que le produit est livré. Le critère de sortie est un parcours utilisateur de bout en bout reproductible sur au moins deux machines physiques, avec limites de ressources effectives, exécution réelle sur worker distant, résultat récupéré et vérifié, arrêt/révocation du nœud et absence d'intervention SSH manuelle.

## Conséquences

- `POLYGONE_PRODUCT_RESET.md` est l'autorité de portée pour Compute Alpha et les contraintes d'exécution.
- `FOUNDER-DIRECTION-2026-11-22.md` est l'autorité pour l'identité à long terme et la direction réseau.
- `ADAPTIVE-NETWORK-INTELLIGENCE.md` décrit une évolution architecturale mesurable ; il ne doit pas être interprété comme la portée de la première release.
- Portal est une surface produit réelle, mais sa première version doit se concentrer sur le parcours Compute ci-dessus.
- Les agents peuvent choisir et tester les détails techniques réversibles, mais ne peuvent ni réduire la vision long terme ni élargir unilatéralement le MVP.
- Les dépôts et arbres de travail existants restent préservés ; cet ADR n'autorise aucun merge, push, reset ou suppression.

## Critères de réexamen

Réexaminer cet ADR uniquement si le fondateur change explicitement le premier utilisateur, le premier parcours ou le modèle de distribution, ou si les essais réels montrent que le wedge batch privé ne permet pas de démontrer une valeur utile.
