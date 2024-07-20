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

use crate::cgi::{execute_cgi, list_files, serve_400, serve_404, serve_500, serve_static};
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;
use libc::{
    epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLLET, EPOLLIN, EPOLL_CTL_ADD,
    EPOLL_CTL_DEL,
};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::io::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000; // Timeout de 1 seconde

#[derive(Debug)]
pub struct Server {
    pub listeners: Vec<Listener>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
}

impl Server {
    pub fn new(addresses: Vec<&str>) -> Server {
        let epoll_fd = unsafe { epoll_create1(0) };
        let listeners: Vec<Listener> = addresses
            .iter()
            .map(|&addr| Listener::new(addr, epoll_fd))
            .collect();

        Server {
            listeners,
            epoll_fd,
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn start(&mut self, running: Arc<AtomicBool>) {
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
                            if handle_client(client).is_err() {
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

fn handle_client(stream: &mut TcpStream) -> Result<(), std::io::Error> {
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
                if request.path == "/" {
                    serve_static(&"./www/index.html", stream);
                } else if request.path.ends_with('/') {
                    list_files(&format!("{}", request.path), stream).unwrap();
                } else {
                    let ip_addr = match get_ip_adress(stream) {
                        Ok(ip) => ip,
                        Err(err) => {
                            eprintln!("Erreur lors de la récupération de l'adresse : {}", err);
                            return Err(err);
                        }
                    };
                    let file_path = &format!("./www/{}{}", ip_addr.replace(".", "_"),request.path);
                    println!("{}",file_path);
                    if let Ok(metadata) = fs::metadata(file_path) {
                        if metadata.is_file() {
                            // Si c'est un fichier, exécuter le CGI si nécessaire
                            if file_path.starts_with("./cgi-bin/") {
                                execute_cgi(file_path, stream);
                            } else {
                                serve_static(file_path, stream);
                            }
                        } else {
                            // Si ce n'est pas un fichier (peut-être un répertoire), traiter en conséquence
                            serve_404(stream);
                        }
                    } else {
                        // Si le chemin n'existe pas, répondre avec une erreur 404
                        serve_404(stream);
                    }
                }
            } else {
                serve_400(stream);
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