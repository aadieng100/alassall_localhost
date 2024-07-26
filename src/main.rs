mod config;
mod errors;
mod handlers;
mod http;
mod interface;
mod server;
mod utils;
mod cgi;

use crate::utils::init_dir;
use crate::config::load_config;
use crate::server::Server;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;


fn main() {
    let configs = match load_config("server_config.yaml") {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
            return;
        }
    };

    if let Err(err) = init_dir(&configs) {
        eprintln!("Erreur lors de l'initialisation des répertoires : {}", err);
        return;
    }

    let mut vec_host = Vec::new();
    let new_config = configs.clone();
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
            // Handle duplicate ports if necessary
        }
    }
    let vec_host_str: Vec<&str> = vec_host.iter().map(|h| h.as_str()).collect();

    let running = Arc::new(AtomicBool::new(true));
    let running1 = Arc::clone(&running);

    let mut server = Server::new(vec_host_str, &configs); // Pass a reference

    let handle = thread::spawn(move || {
        server.start(running1, &configs); // Use the reference here
    });

    println!("Appuyez sur Entrée pour arrêter les serveurs");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    running.store(false, Ordering::SeqCst);

    handle.join().expect("Le thread du serveur a paniqué");

    println!("Les serveurs ont été arrêtés");
}
