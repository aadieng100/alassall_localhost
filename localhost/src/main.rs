extern crate libc;
extern crate httparse;

use libc::{epoll_create1, epoll_ctl, epoll_wait, epoll_event, EPOLLIN, EPOLLET, EPOLL_CTL_ADD, EPOLL_CTL_DEL};
use std::os::unix::io::{RawFd, AsRawFd};
use std::net::{TcpListener, TcpStream};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::time::Duration;
use std::thread;
use std::fs::File;
use std::sync::{Arc, Mutex};

const MAX_EVENTS: usize = 1024;
const TIMEOUT: i32 = 5000;

struct Server {
    listeners: Vec<TcpListener>,
    epoll_fd: RawFd,
    clients: Arc<Mutex<HashMap<RawFd, TcpStream>>>,
}

impl Server {
    fn new(addresses: Vec<&str>) -> Server {
        let epoll_fd = unsafe { epoll_create1(0) };
        let listeners: Vec<TcpListener> = addresses.iter().map(|&addr| {
            TcpListener::bind(addr).expect("Could not bind address")
        }).collect();

        Server {
            listeners,
            epoll_fd,
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn start(&mut self) {
        for listener in &self.listeners {
            listener.set_nonblocking(true).expect("Cannot set non-blocking");
            let fd = listener.as_raw_fd();
            let mut event = epoll_event {
                events: EPOLLIN as u32 | EPOLLET as u32,
                u64: fd as u64,
            };
            unsafe {
                epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
            }
        }

        let epoll_fd = self.epoll_fd;
        let clients = Arc::clone(&self.clients);

        thread::spawn(move || loop {
            let mut events = vec![epoll_event { events: 0, u64: 0 }; MAX_EVENTS];
            let num_events = unsafe { epoll_wait(epoll_fd, events.as_mut_ptr(), MAX_EVENTS as i32, TIMEOUT) };
            
            for i in 0..num_events as usize {
                let fd = events[i].u64 as RawFd;
                if let Ok(mut clients) = clients.lock() {
                    if let Some(client) = clients.get_mut(&fd) {
                        handle_client(client);
                    }
                }
            }
        });

        for listener in &self.listeners {
            for stream in listener.incoming() {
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
                        self.clients.lock().unwrap().insert(fd, stream);
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        // Wait for more connections
                        continue;
                    }
                    Err(e) => panic!("encountered IO error: {}", e),
                }
            }
        }
    }
}

fn handle_client(stream: &mut TcpStream) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(0) => return, // connection was closed
        Ok(_) => {
            // Process request
            let response = "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
            stream.write(response.as_bytes()).unwrap();
        }
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            // Try again later
        }
        Err(_) => {
            // An error occurred
        }
    }
}

fn main() {
    let mut server = Server::new(vec!["127.0.0.1:8080", "127.0.0.1:8081"]);
    server.start();
}
