mod config;
mod errors;
mod handlers;
mod http;
mod interface;
mod server;
mod utils;

use crate::config::{load_config, ServerConfig};
use crate::server::Server;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    match load_config("server_config.yaml") {
        Ok(config) => {
            // Afficher le contenu de la configuration pour le débogage
            println!("Configuration chargée : {:#?}", config);

            // Initialisation des répertoires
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
                    if duplicate_ports.is_empty() && !is_overflow_port {
                        vec_host.push(host_port.clone());
                    } else {
                        vec_host.pop();
                        break;
                    }
                }
                if !duplicate_ports.is_empty() {
                    // Logique pour les ports dupliqués
                }
            }

            let vec_host_str: Vec<&str> = vec_host.iter().map(|h| h.as_str()).collect();
            let running = Arc::new(AtomicBool::new(true));
            let server = Server::new(vec_host_str, config);

            let running1 = Arc::clone(&running);

            let handle = thread::spawn(move || {
                println!(
                    "Serveur démarré sur {:?}",
                    server.listeners[0].listener.local_addr().unwrap()
                );
                server.start(running1);
            });

            println!("Appuyez sur Entrée pour arrêter les serveurs");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            running.store(false, Ordering::SeqCst);

            handle.join().expect("Le thread du serveur a paniqué");

            println!("Les serveurs ont été arrêtés");
        }
        Err(e) => eprintln!("Failed to load config: {}", e),
    }
}

// Assurez-vous que cette fonction est définie quelque part dans votre code
fn init_dir(config: &ServerConfig) -> Result<(), std::io::Error> {
    // Logique d'initialisation des répertoires
    Ok(())
}
