mod http;
mod server;
mod utils;

use server::server::Server;
use std::thread;

fn main() {
    // Adresses sur lesquelles les serveurs vont écouter
    let addresses1 = vec!["127.0.0.1:8080"];
    let addresses2 = vec!["127.0.0.2:8081"];

    // Créer deux instances du serveur
    let mut server1 = Server::new(addresses1);
    let mut server2 = Server::new(addresses2);

    // Démarrer chaque serveur dans un thread séparé
    let handle1 = thread::spawn(move || {
        server1.start();
    });

    let handle2 = thread::spawn(move || {
        server2.start();
    });

    // Attendre que les threads se terminent
    handle1.join().expect("Le thread du serveur 1 a paniqué");
    handle2.join().expect("Le thread du serveur 2 a paniqué");
}
