/*Ce fichier gère la logique principale du serveur, 
y compris la création d'écouteurs et la gestion des événements.*/
extern crate libc;
extern crate httparse;

use std::io::{Read, Write};
use std::os::unix::io::RawFd;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};
use std::net::TcpStream;
use libc::{epoll_create1, epoll_ctl, epoll_wait, epoll_event, EPOLLIN, EPOLLET, EPOLL_CTL_ADD};
use crate::server::listener::Listener;
use crate::http::{HttpRequest, HttpResponse, StatusCode};

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 5000; // Timeout de 5 secondes

pub struct Server {
    pub listeners: Vec<Listener>,
    pub epoll_fd: RawFd,
    pub clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>, // Stocke les clients et leur temps de connexion
}

impl Server {
    pub fn new(addresses: Vec<&str>) -> Server {
        let epoll_fd = unsafe { epoll_create1(0) };
        let listeners: Vec<Listener> = addresses.iter().map(|&addr| {
            Listener::new(addr, epoll_fd)
        }).collect();

        Server {
            listeners,
            epoll_fd,
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn start(&mut self) {
        for listener in &self.listeners {
            listener.register();
        }

        let epoll_fd = self.epoll_fd;
        let clients = Arc::clone(&self.clients);

        thread::spawn(move || loop {
            let mut events = vec![epoll_event { events: 0, u64: 0 }; MAX_EVENTS];
            let num_events = unsafe { epoll_wait(epoll_fd, events.as_mut_ptr(), MAX_EVENTS as i32, TIMEOUT) };

            for i in 0..num_events as usize {
                let fd = events[i].u64 as RawFd;
                if let Ok(mut clients) = clients.lock() {
                    if let Some((client, timestamp)) = clients.get_mut(&fd) {
                        if timestamp.elapsed() > Duration::from_secs(5) {
                            // Fermer les connexions qui prennent trop de temps
                            clients.remove(&fd);
                            continue;
                        }
                        handle_client(client);
                    }
                }
            }
        });

        for listener in &self.listeners {
            listener.accept_connections(self.clients.clone());
        }
    }
}

fn handle_client(stream: &mut TcpStream) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(0) => return, // la connexion a été fermée
        Ok(_) => {
            // Traiter la requête
            let request_str = String::from_utf8_lossy(&buffer);
            if let Ok(request) = HttpRequest::parse(&request_str) {
                println!("Parsed HTTP request: {:#?}", request);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
                response.set_body("Hello, Zone01 Talents!");
                let response_str = response.to_string();
                stream.write(response_str.as_bytes()).unwrap();
            } else {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                response.set_body("Bad Request");
                let response_str = response.to_string();
                stream.write(response_str.as_bytes()).unwrap();
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            // Réessayer plus tard
        }
        Err(_) => {
            // Une erreur s'est produite
        }
    }
}
