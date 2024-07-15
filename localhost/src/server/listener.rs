//Ce fichier gère les écouteurs et l'acceptation des nouvelles connexions.
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{RawFd, AsRawFd};
use libc::{epoll_ctl, epoll_event, EPOLLIN, EPOLLET, EPOLL_CTL_ADD};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::io;
use std::time::Instant;

pub struct Listener {
    pub listener: TcpListener,
    pub epoll_fd: RawFd,
}

impl Listener {
    pub fn new(address: &str, epoll_fd: RawFd) -> Listener {
        let listener = TcpListener::bind(address).expect("Could not bind address");
        listener.set_nonblocking(true).expect("Cannot set non-blocking");
        Listener { listener, epoll_fd }
    }

    pub fn register(&self) {
        let fd = self.listener.as_raw_fd();
        let mut event = epoll_event {
            events: EPOLLIN as u32 | EPOLLET as u32,
            u64: fd as u64,
        };
        unsafe {
            epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
        }
    }

    pub fn accept_connections(&self, clients: Arc<Mutex<HashMap<RawFd, (TcpStream, Instant)>>>) {
        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    stream.set_nonblocking(true).expect("Cannot set non-blocking");
                    let fd = stream.as_raw_fd();
                    let mut event = epoll_event {
                        events: EPOLLIN as u32 | EPOLLET as u32,
                        u64: fd as u64,
                    };
                    unsafe {
                        epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
                    }
                    clients.lock().unwrap().insert(fd, (stream, Instant::now()));
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // Attendre plus de connexions
                    continue;
                }
                Err(e) => panic!("rencontré une erreur IO: {}", e),
            }
        }
    }
}
