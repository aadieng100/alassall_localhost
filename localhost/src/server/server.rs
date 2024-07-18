use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;
use crate::config::ServerConfig;
use crate::handlers::{handle_get, handle_post, handle_delete};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::error::Error;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::os::unix::io::{AsRawFd, RawFd};
use std::sync::atomic::{AtomicBool, Ordering};
use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLL_CTL_DEL};
use std::time::Instant;

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000;

pub struct Server {
    pub listeners: Vec<Listener>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
    pub config: Arc<ServerConfig>, // Ajouter la configuration ici
}

impl Server {
    pub fn new(addresses: Vec<&str>, config: ServerConfig) -> Server {
        let epoll_fd = unsafe { epoll_create1(0) };
        let listeners: Vec<Listener> = addresses
            .iter()
            .map(|&addr| Listener::new(addr, epoll_fd))
            .collect();

        Server {
            listeners,
            epoll_fd,
            clients: Arc::new(Mutex::new(HashMap::new())),
            config: Arc::new(config), // Initialiser la configuration ici
        }
    }

    pub fn start(&self, running: Arc<AtomicBool>) {
        for listener in &self.listeners {
            listener.register();
        }

        let mut events = vec![epoll_event { events: 0, u64: 0 }; MAX_EVENTS];
        while running.load(Ordering::SeqCst) {
            let num_events = unsafe {
                epoll_wait(
                    self.epoll_fd,
                    events.as_mut_ptr(),
                    MAX_EVENTS as i32,
                    TIMEOUT,
                )
            };

            for i in 0..num_events as usize {
                let fd = events[i].u64 as RawFd;
                if self.listeners.iter().any(|l| l.listener.as_raw_fd() == fd) {
                    if let Some(listener) =
                        self.listeners.iter().find(|l| l.listener.as_raw_fd() == fd)
                    {
                        if let Err(e) = listener.accept_connection(self.epoll_fd, &self.clients) {
                            eprintln!("Erreur lors de l'acceptation de la connexion: {:?}", e);
                        }
                    }
                } else {
                    if let Ok(mut clients) = self.clients.lock() {
                        if let Some((client, _)) = clients.get_mut(&fd) {
                            if self.handle_client(client).is_err() {
                                clients.remove(&fd);
                                unsafe {
                                    epoll_ctl(
                                        self.epoll_fd,
                                        EPOLL_CTL_DEL,
                                        fd,
                                        std::ptr::null_mut(),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        println!("Serveur arrêté.");
    }

    pub fn handle_client(&self, stream: &mut TcpStream) -> Result<(), Box<dyn Error>> {
        println!("Handling client connection");
        let mut buffer = [0; 1024];
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("Client disconnected");
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Connection closed",
                )));
            }
            Ok(size) => {
                println!("Read {} bytes from client", size);
                let request_str = String::from_utf8_lossy(&buffer[..size]);
                if let Ok(request) = HttpRequest::parse(&request_str) {
                    // println!("Parsed HTTP request: {:?}", request);
                    if let Err(e) = self.handle_request(stream, &request) {
                        println!("Error handling request: {:?}", e);
                    }
                } else {
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                    response.set_body("Bad Request");
                    self.send_response(stream, &response)?;
                }
                println!("Flushing and shutting down stream");
                stream.shutdown(std::net::Shutdown::Both)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                println!("Would block, trying again later");
            }
            Err(e) => {
                println!("Error reading from stream: {:?}", e);
            }
        }
        println!("Client handled successfully");
        Ok(())
    }

    pub fn handle_request(
        &self,
        stream: &mut TcpStream,
        request: &HttpRequest
    ) -> Result<(), Box<dyn Error>> {
        // Récupère le champ "Host" des en-têtes HTTP, avec une valeur par défaut
        let host_port = request.headers.get("Host").unwrap_or(&String::from("127.0.0.1:8080")).to_string();
        
        // Extraire l'adresse IP (avant le premier `:`)
        let host = host_port.split(':').next().unwrap_or(&host_port).to_string();
        println!("Le host extrait : {:?}", host);
    
        // Extraire le port (après le premier `:`), ou utiliser une valeur par défaut
        let port = host_port.split(':').nth(1).unwrap_or("8080").parse::<u16>().unwrap_or(8080);
        println!("Le port extrait : {:?}", port);
    
        // Cherche le répertoire racine dans la configuration
        let root_directory = self.config.servers.iter()
            .find(|server| server.host == host && server.ports.contains(&port))
            .and_then(|server| server.directories.get(&port))
            .map(|dir| dir.clone());
    
        println!("Répertoire racine trouvé : {:?}", root_directory);
    
        if let Some(directory) = root_directory {
            println!("Utilisation du répertoire racine depuis la configuration : {}", directory);
    
            match request.method.as_str() {
                "GET" => {
                    let response = handle_get(request, directory.as_str());
                    self.send_response(stream, &response)?;
                }
                "POST" => {
                    let response = handle_post(request, directory.as_str());
                    self.send_response(stream, &response)?;
                }
                "DELETE" => {
                    let response = handle_delete(request, directory.as_str());
                    self.send_response(stream, &response)?;
                }
                _ => {
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::MethodNotAllowed);
                    response.set_body("Méthode non autorisée");
                    self.send_response(stream, &response)?;
                }
            }
        } else {
            // Gestion du cas où le répertoire racine n'est pas trouvé
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
            response.set_body("Répertoire racine non trouvé pour l'hôte et le port donnés");
            self.send_response(stream, &response)?;
        }
    
        Ok(())
    }
    
    
    fn send_response(&self, stream: &mut TcpStream, response: &HttpResponse) -> Result<(), std::io::Error> {
        let response_str = response.to_string();
        stream.write_all(response_str.as_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
