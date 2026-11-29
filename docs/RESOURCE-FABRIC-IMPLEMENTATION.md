# Polygone — feuille d'implémentation du daemon universel

> État de départ inspecté le 2026-11-22 dans `daemon/src/`.
> Ce document transforme la direction fondatrice en étapes vérifiables.
> Il ne déclare aucune capacité livrée au-delà des preuves citées.

## 1. Constat technique actuel

| Domaine | Linux | macOS | Windows |
|---|---|---|---|
| Découverte CPU | `lscpu`, `/proc/cpuinfo` | `sysctl` | non implémenté |
| Mémoire | `/proc/meminfo` | `sysctl` + `vm_stat` | non implémenté |
| Stockage | `sysinfo::Disks` | `sysinfo::Disks` | non implémenté |
| Réseau | `/proc/net/dev` + route | `netstat` + route | non implémenté |
| GPU | `nvidia-smi` uniquement | `system_profiler` (inventaire partiel) | non implémenté |
| Batterie / activité / température CPU | pas de producteur fiable branché | pas de producteur fiable branché | non implémenté |
| Application de limites | priorité `nice` uniquement dans le moteur actif | priorité QoS annoncée, stub | non implémenté |

Sources principales : `daemon/src/resources/{mod,linux,macos,windows}.rs`,
`daemon/src/system.rs`, `daemon/src/gpu.rs`,
`daemon/src/policy/glow_up.rs`, `daemon/src/runtime.rs`.

### Limites prouvées par lecture du code

- Windows n'est pas porté : `resources/windows.rs` est un placeholder et
  `resources/mod.rs` déclenche volontairement `compile_error!`.
- macOS n'est pas encore une implémentation complète : l'affinité CPU retourne
  un succès sans appliquer l'affinité, l'uptime retourne 0, et plusieurs
  mesures GPU (utilisation, température, puissance, mémoire utilisée) sont
  inconnues mais représentées par des zéros.
- Linux détecte les GPU via `nvidia-smi` seulement. Les GPU Intel/AMD et les
  accélérateurs non-NVIDIA ne sont pas inventoriés par ce chemin.
- Le module `daemon/src/gpu.rs` ne concerne que NVIDIA, ne gère pas plusieurs
  GPU et calcule une suggestion ; il ne réserve pas réellement la VRAM.
- Le snapshot système remplace encore certaines mesures absentes par des
  valeurs par défaut. Le load average est publié à zéro ; les capteurs CPU
  thermiques et la batterie ne sont pas branchés.
- `UserActivity::Unknown` existe, mais le moteur ne réduit la contribution que
  lorsque l'état est explicitement `Active`. Il faut une politique explicite
  pour les signaux inconnus, surtout pour batterie et température.
- Le moteur actif est `GlowUpEngine`, appelé par `daemon/src/runtime.rs`.
  `daemon/src/allocator.rs` est un ancien chemin non utilisé en production.
- `GlowUpEngine::apply` n'applique actuellement qu'une priorité de processus.
  Il ne pose pas de quota CPU, de limite mémoire, de limite GPU ni de limite
  d'E/S. `runtime_state` publie donc honnêtement
  `enforced_ram_bytes = 0` et `enforced_storage_bytes = 0`.

Conséquence : le daemon possède déjà une base de mesure et une politique
adaptative, mais il ne constitue pas encore le daemon universel, multi-OS et
matériel de la vision fondatrice. Les plafonds calculés ne doivent pas être
présentés comme des ressources effectivement contraintes.

## 2. Contrat cible

Chaque capacité doit être décrite par une mesure typée, et non par un zéro
ambigu :

- **Mesurée** : valeur observée, avec unité, source, horodatage et confiance.
- **Non disponible** : le système ou le pilote ne fournit pas la mesure.
- **Erreur** : la source existe mais sa lecture a échoué.
- **Non applicable** : le composant n'existe pas sur cette machine.

Une décision d'allocation doit consommer ces états explicitement. Une valeur
inconnue ne doit jamais être convertie en capacité disponible. La politique
doit distinguer les données nécessaires à la sûreté de celles qui ne font que
limiter l'optimisation.

Les capacités doivent être séparées en quatre catégories :
1. **Détecter** : inventorier les composants et leurs capacités.
2. **Mesurer** : observer leur état courant et leur marge disponible.
3. **Contraindre** : appliquer réellement une limite par un mécanisme OS ou
   pilote, puis vérifier cette limite.
4. **Exécuter** : sélectionner un runtime et un chemin adaptés au composant.

Une suggestion d'allocation n'est jamais une réservation. Une limite déclarée
n'est jamais une limite appliquée tant qu'une lecture indépendante ne l'a pas
confirmée.

## 3. Ordre d'implémentation

### RF-0 — Contrat de mesure et vérité des capacités

- Introduire un modèle commun de mesure avec état, unité, source et horodatage.
- Faire apparaître dans les diagnostics la différence entre détecté, mesuré,
  pris en charge, contraint et réellement utilisé.
- Supprimer les succès silencieux des opérations plateforme non implémentées.
- Ajouter des tests de parsing sur fixtures pour chaque fournisseur de mesure.

**Sortie :** aucun zéro ne peut être interprété comme une mesure valide si la
source n'a pas réellement fourni cette valeur.

### RF-1 — Linux : sécurité adaptative de l'hôte

- Lire la batterie et l'état secteur depuis les interfaces système disponibles.
- Lire les températures CPU et les zones thermiques avec leurs sources.
- Ajouter une source fiable d'activité/présence utilisateur, sans confondre
  absence de signal et inactivité.
- Définir des seuils, hystérésis et règles de retrait qui privilégient l'hôte.
- Vérifier les décisions sur batterie, secteur, forte charge, pression mémoire
  et température élevée.

**Sortie :** un scénario reproductible démontre que Polygone se retire lorsque
la machine a besoin de ses ressources et ne traite jamais une donnée inconnue
comme une marge libre.

### RF-2 — Linux : contraintes OS réellement appliquées

- Choisir un mécanisme qui isole Polygone sans modifier le cgroup de la session
  graphique ou du lanceur.
- Appliquer les limites CPU et mémoire à un groupe dédié, avec retrait propre.
- Mesurer les limites depuis l'extérieur du moteur et les publier comme
  appliquées seulement après vérification.
- Tester crash, redémarrage, arrêt du daemon et restitution des ressources.

**Sortie :** les plafonds CPU/RAM annoncés correspondent à des limites OS
observées, et le retrait ne laisse aucun processus ni groupe résiduel.

### RF-3 — Accélérateurs et matériel hétérogène

- Remplacer le chemin GPU unique par des fournisseurs indépendants.
- Inventorier plusieurs GPU et accélérateurs, sans présumer NVIDIA/CUDA.
- Distinguer mémoire totale, libre, utilisée, température, puissance et
  utilisation lorsque le pilote expose réellement ces valeurs.
- Détecter les runtimes disponibles (CUDA, ROCm, Vulkan, Metal, OpenCL ou
  autres) sans les déclarer utilisables avant un test d'exécution.
- Associer chaque capacité à un type de tâche compatible.

**Sortie :** matrice de tests par fournisseur, appareil et runtime ; aucune
allocation GPU annoncée sans capacité et mécanisme d'exécution démontrés.

### RF-4 — macOS : portage honnête

- Remplacer les stubs par des implémentations réelles ou renvoyer
  explicitement « non pris en charge ».
- Vérifier les limites de processus, l'activité, l'énergie, les températures,
  le stockage et les accélérateurs sur du matériel réel.
- Tester le service launchd, la veille et la reprise.

**Sortie :** matrice de capacités validée sur au moins une machine physique
Intel et/ou Apple Silicon, sans promesse au-delà des essais.

### RF-5 — Windows : véritable portage

- Implémenter `WindowsPlatform` : inventaire, mesures, IPC, service, contrôle
  des ressources et diagnostics.
- Utiliser les Job Objects et API Windows appropriées, puis vérifier les
  limites observées.
- Tester les états secteur/batterie, veille/reprise et les GPU disponibles.

**Sortie :** build, tests et exécution sur runner Windows, puis validation sur
machine physique avant d'annoncer le support.

### RF-6 — Réseau de capacités hétérogènes

- Décrire les capacités sous forme de manifeste signé et versionné.
- Décrire les tâches par besoins matériels, mémoire, précision, runtime,
  durée, confidentialité et tolérance à la latence.
- Grouper/placer les nœuds selon les capacités et conditions réseau mesurées.
- Adapter le découpage, le transfert et la représentation du travail au
  matériel ; ne pas supposer qu'une tâche est uniformément divisible.
- Mesurer le coût total (recherche, transfert, calcul, vérification, stockage).

**Sortie :** démonstration multi-machines où des tâches hétérogènes sont
placées sur des composants compatibles et où les résultats sont vérifiés.

## 4. Règles de livraison

- Le développement commence sur Linux, sans faire passer Linux pour une
  validation multi-OS.
- Les adaptateurs macOS et Windows restent isolés et déclarent honnêtement
  leurs limites.
- Aucune contrainte ne doit être appliquée au cgroup de la session graphique.
- La veille et les besoins de l'utilisateur priment sur la contribution.
- Pas de promesse d'accélération avant benchmark reproductible.
- Pas de matériel « supporté » sur la seule base d'un nom de pilote détecté.
- Chaque étape se termine par des tests, une observation runtime et une
  sauvegarde vérifiable.

## 5. Première tranche à coder

Commencer par **RF-0**, puis **RF-1 sur Linux**. C'est la base qui empêche le
daemon d'allouer sur des mesures fictives et qui permet ensuite de construire
les adaptateurs multi-OS sans propager les ambiguïtés actuelles.

Aucun travail sur Windows ne doit être maquillé par un stub ; aucun travail GPU
ne doit être présenté comme une réservation ; aucun travail sur le réseau ne
doit présumer que toutes les machines sont interchangeables.
