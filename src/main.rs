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

use crate::utils::init_dir;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use  std::collections::HashSet;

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
            let new_config = config.clone();
            for server in new_config.servers {
                let is_overflow_port: bool = server.ports.iter().any(|p| *p < 1 || *p > 65535);
                let mut seen_ports: HashSet<String> = HashSet::new();
                let mut duplicate_ports: Vec<String> = Vec::new();
                for port in server.ports.clone() {
                    let host_port = format!("{}:{}", server.host, port);
                    if !seen_ports.insert(port.to_string()) {
                        duplicate_ports.push(port.to_string());
                    } 
                    // vec_host.push(host_port.clone());

                    if duplicate_ports.is_empty() && !is_overflow_port{
                        vec_host.push(host_port.clone());
                    } else {
                        vec_host.pop();
                        break;
                    }
                }
                if !duplicate_ports.is_empty() {
                    // println!("BAD SERVER: {:?} AND SEEN PORTS {:?}", server.clone(), duplicate_ports);
                }
            }
            let vec_host_str = vec_host.iter().map(|h| h.as_str()).collect();
            // println!("THE GOODS SERVERS: {:?}", vec_host_str);

            // FROM ALOU
            let running = Arc::new(AtomicBool::new(true));

            let mut server = Server::new(vec_host_str);

            let running1: Arc<AtomicBool> = Arc::clone(&running);

            let handle = thread::spawn(move || {
                // println!(
                //     "Serveur 1 démarré sur http://{:?}",
                //     server.listeners[0].listener.local_addr().unwrap()
                // );
                server.start(running1, &config);
            });

            println!("Appuyez sur Entrée pour arrêter les serveurs");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            running.store(false, Ordering::SeqCst);

            handle.join().expect("Le thread du serveur 1 a paniqué");

            println!("Les serveurs ont été arrêtés");
            // END ALOU
        }
        Err(e) => eprintln!("Failed to load config file: {}", e),
    }
}
