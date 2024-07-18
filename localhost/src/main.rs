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

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use crate::utils::init_dir;

use localhost::{cgi::*, config::*, server::Server};

fn main() {
    match load_config("server_config.yaml") {
        Ok(config) => {
            // println!("Config loaded successfully: {:#?}", config);
            if let Err(err) = init_dir(&config) {
                eprintln!("Erreur lors de l'initialisation des répertoires : {}", err);
                return;
            }
            
            let mut vec_host = Vec::new();
            for server in config.servers {
                for port in server.ports {
                    vec_host.push(format!("{}:{}", server.host, port))
                }
            }
            let vec_host_str = vec_host.iter().map(|h| h.as_str()).collect();

            // FROM ALOU
            let running = Arc::new(AtomicBool::new(true));

            let mut server = Server::new(vec_host_str);

            let running1: Arc<AtomicBool> = Arc::clone(&running);

            let handle = thread::spawn(move || {
                println!(
                    "Serveur 1 démarré sur http://{:?}",
                    server.listeners[0].listener.local_addr().unwrap()
                );
                server.start(running1);
            });

            println!("Appuyez sur Entrée pour arrêter les serveurs");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            running.store(false, Ordering::SeqCst);

            handle.join().expect("Le thread du serveur 1 a paniqué");

            println!("Les serveurs ont été arrêtés");
            // END ALOU
        }
        Err(e) => eprintln!("Failed to load config: {}", e),
    }
}
