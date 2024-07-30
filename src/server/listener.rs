//Ce fichier gère les écouteurs et l'acceptation des nouvelles connexions.
//contient la logique pour la gestion des listeners TCP.
// Il s'occupe de l'initialisation des sockets d'écoute et de l'acceptation des nouvelles connexions.
//
// Changements apportés :
// - Amélioration de la gestion des erreurs, en particulier pour WouldBlock
// - Ajout de logs pour les nouvelles connexions

use libc::{epoll_ctl, epoll_event, EPOLLET, EPOLLIN, EPOLL_CTL_ADD};
use std::collections::HashMap;
use std::io;
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{AsRawFd, RawFd};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug)]
pub struct Listener {
    pub listener: TcpListener,
    pub epoll_fd: RawFd,
}

impl Listener {
    pub fn new(address: &str, epoll_fd: RawFd) -> Option<Listener> {
        match TcpListener::bind(address) {
            Ok(listener) => {
                listener
                    .set_nonblocking(true)
                    .expect("Cannot set non-blocking");
                return Some(Listener { listener, epoll_fd });
            }
            Err(_) => None,
        }
    }

    pub fn register(&self) {
        let fd = self.listener.as_raw_fd();
        let mut event = epoll_event {
            events: (EPOLLIN | EPOLLET) as u32,
            u64: fd as u64,
        };
        unsafe {
            epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
        }
    }

    pub fn accept_connection(
        &self,
        epoll_fd: RawFd,
        clients: &Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>,
    ) -> io::Result<()> {
        match self.listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(true)?;
                let fd = stream.as_raw_fd();
                let mut event = epoll_event {
                    events: (EPOLLIN | EPOLLET) as u32,
                    u64: fd as u64,
                };
                unsafe {
                    epoll_ctl(epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
                }
                clients.lock().unwrap().insert(fd, (stream, Instant::now()));
                // println!("New client connected: {}", fd);
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                // Pas de nouvelle connexion disponible pour le moment
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}
