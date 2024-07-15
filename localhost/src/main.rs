// main.rs
//
// Ce fichier est le point d'entrée de l'application.
// Il initialise et lance deux serveurs HTTP dans des threads séparés.
//
// Changements apportés :
// - Ajout d'un AtomicBool partagé pour contrôler l'arrêt des serveurs
// - Ajout de messages de log pour indiquer le démarrage des serveurs
// - Implémentation d'une attente d'entrée utilisateur pour arrêter proprement les serveurs
// - Passage du flag 'running' à la méthode start des serveurs

mod http;
mod server;
mod utils;

use server::server::Server;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let running = Arc::new(AtomicBool::new(true));

    let addresses1 = vec!["127.0.0.1:8080"];
    let addresses2 = vec!["127.0.0.2:8081"];

    let mut server1 = Server::new(addresses1);
    let mut server2 = Server::new(addresses2);

    let running1 = Arc::clone(&running);
    let running2 = Arc::clone(&running);

    let handle1 = thread::spawn(move || {
        println!(
            "Serveur 1 démarré sur {:?}",
            server1.listeners[0].listener.local_addr().unwrap()
        );
        server1.start(running1);
    });

    let handle2 = thread::spawn(move || {
        println!(
            "Serveur 2 démarré sur {:?}",
            server2.listeners[0].listener.local_addr().unwrap()
        );
        server2.start(running2);
    });

    println!("Appuyez sur Entrée pour arrêter les serveurs");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    running.store(false, Ordering::SeqCst);

    handle1.join().expect("Le thread du serveur 1 a paniqué");
    handle2.join().expect("Le thread du serveur 2 a paniqué");

    println!("Les serveurs ont été arrêtés");
}
