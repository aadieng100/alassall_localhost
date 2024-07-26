use crate::config::ServerConfig;
use crate::handlers::{handle_delete, handle_get, handle_post};
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;
use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLL_CTL_DEL};
use std::collections::HashMap;
use std::error::Error;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::io::{AsRawFd, RawFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::fs;
use std::path::Path;

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000;
const CHUNK_SIZE: usize = 8192; // Taille du chunk pour les réponses chunked

pub struct Server {
    pub listeners: Vec<Listener>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
    pub config: Arc<ServerConfig>,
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
            config: Arc::new(config),
        }
    }

    pub fn start(&self, running: Arc<AtomicBool>) {
        // Créer les chemins au démarrage du serveur
        if let Err(e) = self.create_paths() {
            eprintln!("Erreur lors de la création des chemins : {:?}", e);
            return;
        }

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

    fn create_paths(&self) -> Result<(), std::io::Error> {
        for server in &self.config.servers {
            let root_dir = Path::new(&server.root_directory);
            
            // Créer le répertoire racine s'il n'existe pas
            fs::create_dir_all(root_dir)?;
            
            // Créer les global_default_files dans le répertoire racine
            for file in &server.global_default_files {
                let file_path = root_dir.join(file);
                if !file_path.exists() {
                    println!("Création du fichier global par défaut : {:?}", file_path);
                    fs::File::create(file_path)?;
                }
            }
            
            for route in &server.routes {
                // Créer le chemin spécifié dans la route
                let path = root_dir.join(route.path.trim_start_matches('/'));
                if route.path.ends_with('/') {
                    fs::create_dir_all(&path)?;
                } else {
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    if !path.exists() {
                        fs::File::create(&path)?;
                    }
                }
    
                // Créer les fichiers par défaut pour cette route
                if let Some(default_files) = &route.default_files {
                    for file in default_files {
                        let default_file_path = path.join(file);
                        if !default_file_path.exists() {
                            println!("Création du fichier par défaut pour la route : {:?}", default_file_path);
                            fs::File::create(default_file_path)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn handle_client(&self, stream: &mut TcpStream) -> Result<(), Box<dyn Error>> {
        println!("Handling client connection");
        let mut buffer = Vec::new();
        let mut temp_buffer = [0; 1024];
        
        loop {
            match stream.read(&mut temp_buffer) {
                Ok(0) => {
                    println!("Client disconnected");
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "Connection closed",
                    )));
                }
                Ok(size) => {
                    println!("Read {} bytes from client", size);
                    buffer.extend_from_slice(&temp_buffer[..size]);
                    
                    if let Ok(request) = HttpRequest::parse(&String::from_utf8_lossy(&buffer)) {
                        if let Err(e) = self.handle_request(stream, &request) {
                            println!("Error handling request: {:?}", e);
                        }
                        println!("Flushing and shutting down stream");
                        stream.shutdown(std::net::Shutdown::Both)?;
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    println!("Would block, trying again later");
                    break;
                }
                Err(e) => {
                    println!("Error reading from stream: {:?}", e);
                    return Err(Box::new(e));
                }
            }
        }
        println!("Client handled successfully");
        Ok(())
    }

    pub fn handle_request(
        &self,
        stream: &mut TcpStream,
        request: &HttpRequest,
    ) -> Result<(), Box<dyn Error>> {
        let host_port = request
            .headers
            .get("Host")
            .unwrap_or(&String::from("127.54.0.1:8080"))
            .to_string();
        let host = host_port
            .split(':')
            .next()
            .unwrap_or(&host_port)
            .to_string();
        let port = host_port
            .split(':')
            .nth(1)
            .unwrap_or("8080")
            .parse::<u16>()
            .unwrap_or(8080);
    
        let server_config = self
            .config
            .servers
            .iter()
            .find(|server| server.host == host && server.ports.contains(&(port as u64)));
    
        if let Some(server) = server_config {
            let root_directory = &server.root_directory;
            let global_default_file = server.global_default_files.first().map(String::as_str).unwrap_or("");
            match request.method.as_str() {
                "GET" => {
                    let response = handle_get(request, root_directory, "errors", global_default_file);
                    self.send_response(stream, &response)?;
                }
                "POST" => {
                    let response = handle_post(request, root_directory, "errors", server.client_body_size_limit);
                    self.send_response(stream, &response)?;
                }
                "DELETE" => {
                    let response = handle_delete(request, root_directory, "errors");
                    self.send_response(stream, &response)?;
                }
                _ => {
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::MethodNotAllowed, false);
                    response.set_body("Méthode non autorisée");
                    self.send_response(stream, &response)?;
                }
            }
        } else {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
            response.set_body("Serveur non trouvé pour l'hôte et le port donnés");
            self.send_response(stream, &response)?;
        }
    
        Ok(())
    }
    fn send_response(
        &self,
        stream: &mut TcpStream,
        response: &HttpResponse,
    ) -> Result<(), std::io::Error> {
        if response.is_chunked {
            println!("Sending chunked response");
            self.send_chunked_response(stream, response)
        } else {
            let response_str = response.to_string();
            println!("Sending response without chunked encoding: {}", response_str);
            stream.write_all(response_str.as_bytes())?;
            stream.flush()?;
            Ok(())
        }
    }

    fn send_chunked_response(
        &self,
        stream: &mut TcpStream,
        response: &HttpResponse,
    ) -> Result<(), std::io::Error> {
        // Envoyer les en-têtes
        let headers = format!("{} {}\r\n", response.version, response.status);
        println!("Sending headers for chunked response: {}", headers);
        stream.write_all(headers.as_bytes())?;
        for (key, value) in &response.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            println!("Sending header for chunked response: {}", header_line);
            stream.write_all(header_line.as_bytes())?;
        }
        stream.write_all(b"\r\n")?;

        // Envoyer le corps en chunks
        if let Some(body) = &response.body {
            println!("Sending chunked body");
            for chunk in body.as_bytes().chunks(CHUNK_SIZE) {
                let chunk_size = format!("{:X}\r\n", chunk.len());
                println!("Sending chunk of size: {}", chunk_size);
                stream.write_all(chunk_size.as_bytes())?;
                stream.write_all(chunk)?;
                stream.write_all(b"\r\n")?;
            }
            // Marquer la fin du contenu chunked
            println!("Sending end of chunked response");
            stream.write_all(b"0\r\n\r\n")?;
        }

        stream.flush()?;
        Ok(())
    }
}