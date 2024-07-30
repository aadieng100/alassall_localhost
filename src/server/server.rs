extern crate httparse;
extern crate libc;
use crate::cgi::{
    execute_cgi, list_files, serve_400, serve_404, serve_405, serve_415, serve_500, serve_static,
};
use crate::config::{valable_ext, ServerConfig};
use crate::handlers::{handle_delete, handle_get, handle_post};
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;

use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLL_CTL_DEL};
use rand::{distributions::Alphanumeric, Rng};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::io::RawFd;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000; // Timeout de 1 seconde
const CHUNK_SIZE: usize = 8192;
pub struct Server {
    pub listeners: Vec<Option<Listener>>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
    pub sessions: Arc<Mutex<HashMap<String, HashMap<String, String>>>>, // Add sessions field
    pub config_file: Arc<ServerConfig>,
}
impl Server {
    pub fn new(addresses: Vec<&str>, config_file: &ServerConfig) -> Server {
        let epoll_fd = unsafe { epoll_create1(0) };
        let listeners: Vec<Option<Listener>> = addresses
            .iter()
            .map(|&addr| Listener::new(addr, epoll_fd))
            .collect();
        Server {
            listeners,
            epoll_fd,
            clients: Arc::new(Mutex::new(HashMap::new())),
            sessions: Arc::new(Mutex::new(HashMap::new())),
            config_file: Arc::new(config_file.clone()),
        }
    }
    pub fn start(&mut self, running: Arc<AtomicBool>, config: &ServerConfig) {
        // Remove None values from listeners
        self.listeners.retain(|listener| listener.is_some());

        // Créer les chemins au démarrage du serveur
        if let Err(e) = self.create_paths() {
            eprintln!("Erreur lors de la création des chemins : {:?}", e);
            return;
        }

        // Register each valid listener
        for listener in &self.listeners {
            if let Some(listener) = listener {
                listener.register();
            }
        }
        //    println!("THE LISTENERS: {:#?}", self.listeners);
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
                if self
                    .listeners
                    .iter()
                    .any(|l| l.as_ref().unwrap().listener.as_raw_fd() == fd)
                {
                    if let Some(listener) = self
                        .listeners
                        .iter()
                        .find(|l| l.as_ref().unwrap().listener.as_raw_fd() == fd)
                    {
                        if let Err(e) = listener
                            .as_ref()
                            .unwrap()
                            .accept_connection(self.epoll_fd, &self.clients)
                        {
                            eprintln!("Erreur lors de l'acceptation de la connexion: {:?}", e);
                        }
                    }
                } else {
                    if let Ok(mut clients) = self.clients.lock() {
                        if let Some((client, _)) = clients.get_mut(&fd) {
                            if self
                                .handle_client(client, Arc::clone(&self.sessions), config)
                                .is_err()
                            {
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
        for server in &self.config_file.servers {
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
                            // println!(
                            //     "Création du fichier par défaut pour la route : {:?}",
                            //     default_file_path
                            // );
                            fs::File::create(default_file_path)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn handle_request(
        &self,
        stream: &mut TcpStream,
        request: &HttpRequest,
        config: &ServerConfig,
        ip_addr: String,
    ) -> Result<(), io::Error> {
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

        let server_config_file = self
            .config_file
            .servers
            .iter()
            .find(|server| server.host == host && server.ports.contains(&(port as u64)));

        if let Some(server) = server_config_file {
            let root_directory = &server.root_directory;
            let global_default_file = server
                .global_default_files
                .first()
                .map(String::as_str)
                .unwrap_or("");

            // Gérer les cookies avant le match
            let cookies = parse_cookies(&request.headers);
            let session_id;
            let new_session_id;

            if let Some(existing_session_id) = cookies.get("session_id") {
                session_id = existing_session_id.clone();
                new_session_id = None; // Pas besoin de générer un nouveau ID
            } else {
                new_session_id = Some(generate_session_id());
                let new_session_id_str = new_session_id.as_ref().unwrap();
                let mut sessions = self.sessions.lock().unwrap();
                sessions.insert(new_session_id_str.clone(), HashMap::new());
                session_id = new_session_id_str.clone();
            }
            // CHECK THE PATH METHOD
            let hosts: Vec<&str> = request.host.as_ref().unwrap().split(":").collect();
            let new_servers_config = config.clone();
            for serv in new_servers_config.servers {
                if hosts[0] == serv.host {
                    for r in serv.routes {
                        if request.path.trim_matches('/') == r.path.trim_matches('/') {
                            if !r.methods.contains(&request.method) {
                                // println!("OK THE METHOD IS ALLOWED.......")
                                let err_path = serv.error_pages.get(&405);
                                serve_405(stream, err_path);
                                return Err(io::Error::new(
                                    io::ErrorKind::Other,
                                    "Method not accepted",
                                ));
                            }
                        }
                    }
                }
            }
            let mut response = match request.method.as_str() {
                "GET" => {
                    let mut file_path = PathBuf::from(root_directory);
                    file_path.push(request.path.trim_start_matches('/'));

                    let mut response = if file_path.is_file() {
                        if valable_ext(config.servers.clone(), ip_addr, file_path.clone()) {
                            serve_static(
                                file_path.to_str().unwrap(),
                                stream,
                                (*self.config_file).clone(),
                                &vec![&server.default_server_name],
                            );
                            HttpResponse::new("HTTP/1.1", StatusCode::Ok, true)
                        } else {
                            serve_415(stream, config.clone(), &host);
                            // println!("HHHHHHHH{}", host);
                            HttpResponse::new("HTTP/1.1", StatusCode::UnsupportedMediaType, true)
                            // Indique le code 415
                            // serve_415(stream);
                            // println!("Fichier non pas pris en charge par le serveur.");
                        }
                    } else {
                        handle_get(
                            request,
                            root_directory,
                            "errors",
                            global_default_file,
                            stream,
                        )
                    };

                    // Écrire les données de session dans un fichier
                    let mut sessions = self.sessions.lock().unwrap();
                    let bytes_sessions = serde_json::to_vec(&*sessions)?;
                    let mut file_sessions = File::create("./confidential.json")?;
                    file_sessions.write_all(&bytes_sessions)?;

                    response
                }
                "POST" => handle_post(
                    request,
                    root_directory,
                    "errors",
                    server.client_body_size_limit,
                ),
                "DELETE" => handle_delete(request, root_directory, "errors"),
                _ => {
                    let mut response =
                        HttpResponse::new("HTTP/1.1", StatusCode::MethodNotAllowed, false);
                    response.set_body("Méthode non autorisée");
                    response
                }
            };

            // Ajouter un cookie `Set-Cookie` seulement si c'est nécessaire
            let cookie_value = new_session_id.unwrap_or(session_id);
            response.set_header("Set-Cookie", format!("session_id={}", cookie_value));

            self.send_response(stream, &mut response, "")?;
        } else {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
            response.set_body("Serveur non trouvé pour l'hôte et le port donnés");
            self.send_response(stream, &mut response, "")?;
        }

        Ok(())
    }

    fn send_response(
        &self,
        stream: &mut TcpStream,
        response: &mut HttpResponse,
        new_session_id: &str,
    ) -> Result<(), std::io::Error> {
        if response.is_chunked {
            // println!("Sending chunked response");
            self.send_chunked_response(stream, response)
        } else {
            if !new_session_id.is_empty() {
                response.set_header(
                    "Set-Cookie: ",
                    format!("session_id={new_session_id}; Path=/; HttpOnly; Max-Age=30"),
                )
            }

            let response_str = response.to_string();
            // println!(
            //     "Sending response without chunked encoding: {}",
            //     response_str
            // );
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
        // println!("Sending headers for chunked response: {}", headers);
        stream.write_all(headers.as_bytes())?;
        for (key, value) in &response.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            // println!("Sending header for chunked response: {}", header_line);
            stream.write_all(header_line.as_bytes())?;
        }
        stream.write_all(b"\r\n")?;

        // Envoyer le corps en chunks
        if let Some(body) = &response.body {
            // println!("Sending chunked body");
            for chunk in body.as_bytes().chunks(CHUNK_SIZE) {
                let chunk_size = format!("{:X}\r\n", chunk.len());
                // println!("Sending chunk of size: {}", chunk_size);
                stream.write_all(chunk_size.as_bytes())?;
                stream.write_all(chunk)?;
                stream.write_all(b"\r\n")?;
            }
            // Marquer la fin du contenu chunked
            // println!("Sending end of chunked response");
            stream.write_all(b"0\r\n\r\n")?;
        }

        stream.flush()?;
        Ok(())
    }

    pub fn handle_client(
        &self,
        stream: &mut TcpStream,
        sessions: Arc<Mutex<HashMap<String, HashMap<String, String>>>>,
        config: &ServerConfig,
    ) -> Result<(), std::io::Error> {
        // println!("Handling client connection");
        let mut buffer = [0; 1024];
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("Client disconnected");
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Connection closed",
                ));
            }
            Ok(size) => {
                // println!("Read {} bytes from client", size);
                let request_str = String::from_utf8_lossy(&buffer[..size]);
                if let Ok(request) = HttpRequest::parse(&request_str) {
                    // // CHECK THE PATH METHOD
                    // let hosts: Vec<&str> = request.host.as_ref().unwrap().split(":").collect();
                    // let new_servers_config = config.clone();
                    // for serv in new_servers_config.servers {
                    //     if hosts[0] == serv.host {
                    //         for r in serv.routes {
                    //             if request.path.trim_matches('/') == r.path.trim_matches('/') {
                    //                 if !r.methods.contains(&request.method) {
                    //                     // println!("OK THE METHOD IS ALLOWED.......")
                    //                     let err_path = serv.error_pages.get(&405);
                    //                     serve_405(stream, err_path);
                    //                 }
                    //             }
                    //         }
                    //     }
                    // }
                    let ip_addr = match get_ip_adress(stream) {
                        Ok(ip) => ip,
                        Err(err) => {
                            eprintln!("Erreur lors de la récupération de l'adresse : {}", err);
                            return Err(err);
                        }
                    };
                    if let Err(e) = self.handle_request(stream, &request, config, ip_addr) {
                        println!("Error handling request: {:?}", e);
                    }
                    // // SESSIONS
                    // let cookies = parse_cookies(&request.headers);
                    // let session_id = if let Some(session_id) = cookies.get("session_id") {
                    //     session_id.clone()
                    // } else {
                    //     let new_session_id = generate_session_id();
                    //     let mut sessions = sessions.lock().unwrap();
                    //     sessions.insert(new_session_id.clone(), HashMap::new());
                    //     new_session_id
                    // };
                    // Add session cookie to response
                    // let set_cookie_header = format!("Set-Cookie: session_id={}; Path=/; HttpOnly", session_id);
                    // Use the session_id to get or create session data
                    // let mut sessions = sessions.lock().unwrap();
                    // let session = sessions
                    //     .entry(session_id.clone())
                    //     .or_insert_with(HashMap::new);
                    // // Now you can use the `session` HashMap to store/retrieve session-specific data
                    // // println!("LES SESSIONS...: {:?}", sessions);
                    // let bytes_sessions = serde_json::to_vec(&*sessions)?;

                    // // Write the JSON bytes to a file
                    // let mut file_sessions = File::create("./confidential.json")?;
                    // file_sessions.write_all(&bytes_sessions)?;
                    // // Handle the request

                    // let file_path = &format!("./www/{}{}", ip_addr.replace(".", "_"), request.path);
                    // if request.path == "/" {
                    //     println!("ENTER INDEX....................");
                    //     serve_static(&"./www/index.html", stream, session_id.clone(),config.clone(), &hosts);
                    // } else if request.path.ends_with('/') {
                    //     list_files(file_path, stream, config.clone(), &hosts).unwrap();
                    // } else {
                    //     if let Ok(metadata) = fs::metadata(file_path) {
                    //         if metadata.is_file() {
                    //             // Si c'est un fichier, exécuter le CGI si nécessaire
                    //             if file_path.starts_with("./cgi-bin/") {
                    //                 execute_cgi(file_path, stream);
                    //             } else {
                    //                 if valable_ext(config.servers.clone(), ip_addr, file_path){
                    //                     serve_static(file_path, stream, session_id.clone(), config.clone(), &hosts);
                    //                 }else {
                    //                     // Indique le code 415
                    //                     serve_415(stream);
                    //                     // println!("Fichier non pas pris en charge par le serveur.");
                    //                 }
                    //             }
                    //         } else {
                    //             // Si ce n'est pas un fichier (peut-être un répertoire), traiter en conséquence
                    //             serve_404(stream,config.clone(), &hosts);
                    //         }
                    //     } else {
                    //         // Si le chemin n'existe pas, répondre avec une erreur 404
                    //         serve_404(stream,config.clone(), &hosts);

                    //     }
                    // }
                } else {
                    serve_400(stream, config.clone());
                }
                // println!("Flushing and shutting down stream");
                stream.flush()?;
                stream.shutdown(std::net::Shutdown::Both)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                println!("Would block, trying again later");
                return Ok(());
            }
            Err(e) => {
                println!("Error reading from stream: {:?}", e);
                return Err(std::io::Error::new(std::io::ErrorKind::Other, "Read error"));
            }
        }
        println!("Client handled successfully");
        Ok(())
    }
}

pub fn get_ip_adress(stream: &TcpStream) -> Result<String, io::Error> {
    // Récupérer l'adresse locale à partir du TcpStream
    let addr_result = stream.local_addr()?;

    // Extraire l'adresse IP de l'adresse récupérée
    let ip_addr = match addr_result {
        SocketAddr::V4(addr) => addr.ip().to_string(),
        SocketAddr::V6(addr) => addr.ip().to_string(),
    };

    Ok(ip_addr)
}

// ////////////////////////// HANDLE COOKIE //////////////////////////////////
pub fn parse_cookies(headers: &HashMap<String, String>) -> HashMap<String, String> {
    let mut cookies = HashMap::new();
    if let Some(cookie_header) = headers.get("Cookie") {
        for cookie in cookie_header.split(';') {
            let parts: Vec<&str> = cookie.split('=').collect();
            if parts.len() == 2 {
                cookies.insert(parts[0].trim().to_string(), parts[1].trim().to_string());
            }
        }
    }
    cookies
}

// ////////////////////////////////////// HANDLE SESSION ///////////////////////////////////

pub fn generate_session_id() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(30)
        .map(char::from)
        .collect()
}
