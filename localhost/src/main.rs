
use localhost::{ server::Server, config::*};

fn main() {
    match load_config("server_config.yaml") {
        Ok(config) => {
            println!("Config loaded successfully: {:#?}", config);
            let mut vec_host=Vec::new();
            for port in config.server.ports {
                vec_host.push(format!("{}:{}", config.server.host, port))
            }
            let vec_host_str = vec_host.iter().map(|h| h.as_str()).collect();
            let mut server = Server::new(vec_host_str);
            server.start();

        },
        Err(e) => eprintln!("Failed to load config: {}", e),
    }
}
