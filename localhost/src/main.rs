
use localhost::server::Server;
fn main() {
    let mut server = Server::new(vec!["127.0.0.2:8080", "127.0.0.1:8080"]);
    server.start();
}
