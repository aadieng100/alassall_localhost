# Plan de Projet

## Étape 1 : Module HTTP

### a. Implémentez `request.rs` pour parser les requêtes HTTP entrantes
- **Responsable** : Membre 1
- **Tâches** :
  - Créer les structures pour représenter une requête HTTP.
  - Implémenter les fonctions pour parser les requêtes HTTP depuis une chaîne de caractères.

### b. Créez `response.rs` pour construire les réponses HTTP
- **Responsable** : Membre 2
- **Tâches** :
  - Créer les structures pour représenter une réponse HTTP.
  - Implémenter les fonctions pour construire et formater les réponses HTTP.

### c. Définissez les codes de statut dans `status.rs`
- **Responsable** : Membre 3
- **Tâches** :
  - Créer une énumération pour les codes de statut HTTP.
  - Ajouter des descriptions pour chaque code de statut.

## Étape 2 : Module Serveur

### a. Implémentez la logique d'écoute des connexions TCP dans `listener.rs`
- **Responsable** : Membre 1
- **Tâches** :
  - Utiliser `libc` pour créer un socket et écouter sur un port.
  - Implémenter les fonctions pour accepter les connexions entrantes.

### b. Créez la structure de base du serveur dans `server.rs`
- **Responsable** : Membre 2
- **Tâches** :
  - Définir la structure du serveur.
  - Implémenter les fonctions pour démarrer et arrêter le serveur.

## Étape 3 : Module Utils

### a. Implémentez `epoll.rs` pour gérer les I/O non bloquantes
- **Responsable** : Membre 3
- **Tâches** :
  - Utiliser `libc` pour configurer et gérer `epoll`.
  - Implémenter les fonctions pour ajouter et surveiller des descripteurs de fichier.

### b. Créez les fonctions utilitaires pour la gestion des fichiers dans `file.rs`
- **Responsable** : Membre 4
- **Tâches** :
  - Implémenter les fonctions pour lire et écrire des fichiers.
  - Ajouter des fonctions utilitaires pour vérifier l'existence des fichiers et obtenir leurs informations.

## Étape 4 : Serveur HTTP Minimal

### a. Créez un serveur HTTP minimal dans `main.rs`
- **Responsable** : Membre 1 et 2
- **Tâches** :
  - Utiliser les modules précédents pour créer un serveur capable de :
    - Écouter sur un port.
    - Accepter des connexions.
    - Lire des requêtes HTTP simples.
    - Envoyer des réponses HTTP basiques.

## Étape 5 : Handlers de Base

### a. Implémentez `get.rs` pour gérer les requêtes GET simples
- **Responsable** : Membre 3
- **Tâches** :
  - Créer les fonctions pour traiter les requêtes GET.
  - Lire les fichiers statiques et les envoyer en réponse.

## Étape 6 : Gestion des Fichiers Statiques

### a. Utilisez les fonctions de `utils/file.rs` pour lire et servir des fichiers
- **Responsable** : Membre 4
- **Tâches** :
  - Intégrer les fonctions de gestion des fichiers dans les handlers.
  - Assurer que les fichiers sont correctement lus et servis.

## Étape 7 : Module Config

### a. Implémentez le parsing d'un fichier de configuration simple
- **Responsable** : Membre 1
- **Tâches** :
  - Créer une structure pour représenter la configuration du serveur.
  - Lire et parser un fichier de configuration au format TOML.

## Étape 8 : Gestion des Erreurs

### a. Ajoutez la gestion des erreurs de base dans le module `errors`
- **Responsable** : Membre 2
- **Tâches** :
  - Créer des pages d'erreur par défaut pour les codes d'erreur HTTP courants.
  - Implémenter les fonctions pour renvoyer ces pages d'erreur en cas de besoin.

## Étape 9 : Tests Unitaires

### a. Écrivez des tests unitaires pour chaque module au fur et à mesure
- **Responsable** : Tous les membres
- **Tâches** :
  - Créer des fichiers de test pour chaque module dans le dossier `tests`.
  - Ajouter des tests unitaires pour vérifier le bon fonctionnement de chaque partie du code.

## Conclusion

En suivant ce plan, vous pourrez progresser de manière structurée, avec chaque membre de l'équipe travaillant sur des tâches spécifiques qui ne dépendent pas immédiatement du travail des autres. Assurez-vous de faire des réunions régulières pour intégrer les différentes parties du code et vérifier que tout fonctionne ensemble correctement. Bonne chance pour votre projet !
