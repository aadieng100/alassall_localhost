mod config;
mod errors;
mod handlers;
mod http;
mod interface;
mod server;
mod utils;

use crate::config::{load_config, ServerConfig};
use crate::server::Server;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    match load_config("server_config.yaml") {
        Ok(config) => {
            // println!("Config loaded successfully: {:#?}", config);

            let mut vec_host = Vec::new();
            let mut root_directories = HashMap::new();

            for server in &config.servers {
                for port in &server.ports {
                    let host_port = (server.host.clone(), *port);
                    let directory = server.directories.get(port).unwrap_or_else(|| {
                        panic!("Root directory not found for port {}", port);
                    });
                    root_directories.insert(host_port, directory.clone());
                    vec_host.push(format!("{}:{}", server.host, port));
                }
            }

            println!("Root directories:");
            for (host_port, directory) in &root_directories {
                println!(
                    "Host: {}, Port: {}, Directory: {}",
                    host_port.0, host_port.1, directory
                );
            }

            let vec_host_str: Vec<&str> = vec_host.iter().map(|h| h.as_str()).collect();

            let running = Arc::new(AtomicBool::new(true));
            let server = Server::new(vec_host_str, config); // Passer la configuration ici

            let running1 = Arc::clone(&running);

            let handle = thread::spawn(move || {
                println!(
                    "Serveur 1 démarré sur {:?}",
                    server.listeners[0].listener.local_addr().unwrap()
                );
                server.start(running1); // Passer uniquement `running1`
            });

            println!("Appuyez sur Entrée pour arrêter les serveurs");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            running.store(false, Ordering::SeqCst);

            handle.join().expect("Le thread du serveur 1 a paniqué");

            println!("Les serveurs ont été arrêtés");
        }
        Err(e) => eprintln!("Failed to load config: {}", e),
    }
}
