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

use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;
use libc::{
    epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLLET, EPOLLIN, EPOLL_CTL_ADD,
    EPOLL_CTL_DEL,
};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::fd::AsRawFd;
use std::os::unix::io::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 1000; // Timeout de 1 seconde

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
                println!("Parsed HTTP request: {:?}", request);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
                response.set_body("Hello, Zon01 Talents!");
                let response_str = response.to_string();
                stream.write_all(response_str.as_bytes())?;
            } else {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                response.set_body("Bad Request");
                let response_str = response.to_string();
                stream.write_all(response_str.as_bytes())?;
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
