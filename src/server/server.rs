//Ce fichier gère la logique principale du serveur, y compris la création d'écouteurs
//et la gestion des événements.
// Il gère la boucle d'événements epoll et le traitement des connexions clients.
// Changements apportés :
// - Modification de la méthode start pour utiliser un AtomicBool comme condition d'arrêt
// - Amélioration de la boucle principale pour gérer à la fois l'acceptation de nouvelles connexions
//   et le traitement des clients existants
// - Ajout de plus de logs pour le débogage
// - Amélioration de la gestion des erreurs
extern crate httparse;
extern crate libc;
use crate::cgi::{
    execute_cgi, list_files, serve_400, serve_404, serve_405, serve_415, serve_500, serve_static
};
use crate::config::{valable_ext, ServerConfig};
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;

use libc::{
    epoll_create1, epoll_ctl, epoll_event, epoll_wait, hostent, EPOLLET, EPOLLIN, EPOLL_CTL_ADD, EPOLL_CTL_DEL
};
use rand::{distributions::Alphanumeric, Rng};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::io::RawFd;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000; // Timeout de 1 seconde
pub struct Server {
    pub listeners: Vec<Option<Listener>>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
    pub sessions: Arc<Mutex<HashMap<String, HashMap<String, String>>>>, // Add sessions field
}
impl Server {
    pub fn new(addresses: Vec<&str>) -> Server {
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
        }
    }
    pub fn start(&mut self, running: Arc<AtomicBool>, config: &ServerConfig) {
        // Remove None values from listeners
        self.listeners.retain(|listener| listener.is_some());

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
                            if handle_client(client, Arc::clone(&self.sessions), config).is_err() {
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
}
fn handle_client(
    stream: &mut TcpStream,
    sessions: Arc<Mutex<HashMap<String, HashMap<String, String>>>>,
    config: &ServerConfig,
) -> Result<(), std::io::Error> {
    println!("Handling client connection");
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
            println!("Read {} bytes from client", size);
            let request_str = String::from_utf8_lossy(&buffer[..size]);
            if let Ok(request) = HttpRequest::parse(&request_str) {
                let hosts: Vec<&str> = request.host.as_ref().unwrap().split(":").collect();
                // println!("REQUEST DATA... AND CONFIG: {:?}, {:?}, {:?}, {:?}", request.method, hosts[0], request.path, config);
                // CHECK THE PATH METHOD
                let new_servers_config = config.clone();
                for serv in new_servers_config.servers {
                    if hosts[0] == serv.host {
                        for r in serv.routes {
                            if request.path.trim_matches('/') == r.path.trim_matches('/') {
                                if !r.methods.contains(&request.method) {
                                    // println!("OK THE METHOD IS ALLOWED.......")
                                    let err_path = serv.error_pages.get(&405);
                                    serve_405(stream, err_path);
                                }
                            }
                        }
                    }
                }
                // SESSIONS
                let cookies = parse_cookies(&request.headers);
                let session_id = if let Some(session_id) = cookies.get("session_id") {
                    session_id.clone()
                } else {
                    let new_session_id = generate_session_id();
                    let mut sessions = sessions.lock().unwrap();
                    sessions.insert(new_session_id.clone(), HashMap::new());
                    new_session_id
                };

                // Add session cookie to response
                // let set_cookie_header = format!("Set-Cookie: session_id={}; Path=/; HttpOnly", session_id);

                // Use the session_id to get or create session data
                let mut sessions = sessions.lock().unwrap();
                let session = sessions
                    .entry(session_id.clone())
                    .or_insert_with(HashMap::new);
                // Now you can use the `session` HashMap to store/retrieve session-specific data

                println!("LES SESSIONS...: {:?}", sessions);
                // Convert the sessions HashMap to JSON bytes
                let bytes_sessions = serde_json::to_vec(&*sessions)?;

                // Write the JSON bytes to a file
                let mut file_sessions = File::create("./confidential.json")?;
                file_sessions.write_all(&bytes_sessions)?;
                // Handle the request

                let ip_addr = match get_ip_adress(stream) {
                    Ok(ip) => ip,
                    Err(err) => {
                        eprintln!("Erreur lors de la récupération de l'adresse : {}", err);
                        return Err(err);
                    }
                };
                let file_path = &format!("./www/{}{}", ip_addr.replace(".", "_"), request.path);
                if request.path == "/" {
                    serve_static(&"./www/index.html", stream, session_id.clone(),config.clone(), &hosts);
                } else if request.path.ends_with('/') {
                    list_files(file_path, stream, config.clone(), &hosts).unwrap();
                } else {
                    if let Ok(metadata) = fs::metadata(file_path) {
                        if metadata.is_file() {
                            // Si c'est un fichier, exécuter le CGI si nécessaire
                            if file_path.starts_with("./cgi-bin/") {
                                execute_cgi(file_path, stream);
                            } else {
                                if valable_ext(config.servers.clone(), ip_addr, file_path){
                                    serve_static(file_path, stream, session_id.clone(), config.clone(), &hosts);
                                }else {
                                    // Indique le code 415
                                    serve_415(stream);
                                    // println!("Fichier non pas pris en charge par le serveur.");
                                }
                            }
                        } else {
                            // Si ce n'est pas un fichier (peut-être un répertoire), traiter en conséquence
                            serve_404(stream,config.clone(), &hosts);
                        }
                    } else {
                        // Si le chemin n'existe pas, répondre avec une erreur 404
                        serve_404(stream,config.clone(), &hosts);
                        
                    }
                }
            } else {
                serve_400(stream, config.clone());
            }
            println!("Flushing and shutting down stream");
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

pub fn set_cookie(name: &str, value: &str, path: &str, max_age: i64) -> String {
    format!(
        "Set-Cookie: {}={}; Path={}; Max-Age={}; HttpOnly",
        name, value, path, max_age
    )
}
// ////////////////////////////////////// HANDLE SESSION ///////////////////////////////////
type SessionStore = Arc<Mutex<HashMap<String, HashMap<String, String>>>>;

pub fn generate_session_id() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(30)
        .map(char::from)
        .collect()
}

pub fn create_session(store: &SessionStore) -> String {
    let session_id = generate_session_id();
    let mut sessions = store.lock().unwrap();
    sessions.insert(session_id.clone(), HashMap::new());
    session_id
}

pub fn get_session(store: &SessionStore, session_id: &str) -> Option<HashMap<String, String>> {
    let sessions = store.lock().unwrap();
    sessions.get(session_id).cloned()
}

pub fn set_session_data(store: &SessionStore, session_id: &str, key: &str, value: &str) {
    let mut sessions = store.lock().unwrap();
    if let Some(session) = sessions.get_mut(session_id) {
        session.insert(key.to_string(), value.to_string());
    }
}

pub fn handle_request(store: &SessionStore, headers: &HashMap<String, String>) -> String {
    let cookies = parse_cookies(headers);
    let session_id = if let Some(session_id) = cookies.get("session_id") {
        session_id.clone()
    } else {
        let new_session_id = create_session(store);
        new_session_id
    };
    set_cookie("session_id", &session_id, "/", 3600)
}

pub fn handle_authenticated_request(
    store: &SessionStore,
    headers: &HashMap<String, String>,
) -> String {
    let cookies = parse_cookies(headers);
    if let Some(session_id) = cookies.get("session_id") {
        if let Some(session) = get_session(store, session_id) {
            "Authenticated request handled".to_string()
        } else {
            "Invalid session".to_string()
        }
    } else {
        "Unauthenticated request".to_string()
    }
}
