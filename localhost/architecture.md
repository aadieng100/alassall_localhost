# Description du Projet

## Racine du Projet

### Cargo.toml
Le fichier de configuration pour le gestionnaire de paquets Cargo. Il spécifie les dépendances du projet et diverses configurations de compilation.

## Dossier `src`
Ce dossier contient tout le code source de l'application.

### main.rs
Le point d'entrée du programme. Ce fichier initialise le serveur et charge la configuration.

## Dossier `cgi`
Ce dossier contient le code pour la gestion et l'exécution des scripts CGI.

### cgi.rs
Contient les fonctions et la logique pour gérer l'exécution des scripts CGI.

### mod.rs
Le fichier de module pour le sous-module `cgi`. Il réexporte les éléments définis dans `cgi.rs`.

## Dossier `config`
Ce dossier contient le code pour la gestion de la configuration du serveur.

### config.rs
Contient les fonctions pour lire et analyser le fichier de configuration du serveur.

### mod.rs
Le fichier de module pour le sous-module `config`. Il réexporte les éléments définis dans `config.rs`.

## Dossier `errors`
Ce dossier contient le code pour la gestion des erreurs et des pages d'erreur par défaut.

### error_pages.rs
Contient les définitions et la logique pour gérer les pages d'erreur par défaut pour différents codes d'erreur HTTP.

### mod.rs
Le fichier de module pour le sous-module `errors`. Il réexporte les éléments définis dans `error_pages.rs`.

## Dossier `handlers`
Ce dossier contient le code pour gérer les différentes méthodes HTTP (GET, POST, DELETE).

### delete.rs
Contient la logique pour gérer les requêtes HTTP DELETE.

### get.rs
Contient la logique pour gérer les requêtes HTTP GET.

### mod.rs
Le fichier de module pour le sous-module `handlers`. Il réexporte les éléments définis dans `delete.rs`, `get.rs` et `post.rs`.

### post.rs
Contient la logique pour gérer les requêtes HTTP POST.

## Dossier `http`
Ce dossier contient les structures et fonctions pour la gestion des requêtes et réponses HTTP.

### mod.rs
Le fichier de module pour le sous-module `http`. Il réexporte les éléments définis dans `request.rs`, `response.rs`, et `status.rs`.

### request.rs
Contient les structures et les fonctions pour analyser et représenter les requêtes HTTP.

### response.rs
Contient les structures et les fonctions pour créer et envoyer des réponses HTTP.

### status.rs
Définit les différents codes de statut HTTP utilisés dans les réponses.

## Dossier `server`
Ce dossier contient la logique principale du serveur, y compris la gestion des connexions et des requêtes.

### listener.rs
Contient la logique pour mettre en place les écouteurs de ports et accepter les connexions entrantes.

### mod.rs
Le fichier de module pour le sous-module `server`. Il réexporte les éléments définis dans `server.rs` et `listener.rs`.

### server.rs
Contient la logique principale du serveur pour gérer les requêtes et les réponses.

## Dossier `utils`
Ce dossier contient des fonctions utilitaires pour diverses opérations, comme la gestion des fichiers et des opérations d'I/O.

### epoll.rs
Contient les fonctions utilitaires pour gérer l'API epoll utilisée pour les opérations d'I/O non bloquantes.

### file.rs
Contient les fonctions utilitaires pour les opérations de fichier.

### mod.rs
Le fichier de module pour le sous-module `utils`. Il réexporte les éléments définis dans `epoll.rs` et `file.rs`.

## Dossier `tests`
Ce dossier contient les tests unitaires et d'intégration pour les différentes parties du projet.

### cgi_tests.rs
Contient les tests pour la fonctionnalité CGI du serveur.

### config_tests.rs
Contient les tests pour la gestion de la configuration du serveur.

### http_tests.rs
Contient les tests pour les requêtes et réponses HTTP.

### mod.rs
Le fichier de module pour le sous-module `tests`. Il réexporte les éléments définis dans les autres fichiers de tests.

### server_tests.rs
Contient les tests pour la logique principale du serveur.
