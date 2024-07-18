use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::server::listener::Listener;
use crate::handlers::{handle_get, handle_post, handle_delete};
use std::collections::HashMap;
use std::io::{Read, Write};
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

    pub fn start(&mut self, running: Arc<AtomicBool>, root_directories: HashMap<(String, u16), String>) {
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
                            if self.handle_client(client, &root_directories).is_err() {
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

    fn handle_client(&self, stream: &mut TcpStream, root_directories: &HashMap<(String, u16), String>) -> Result<(), std::io::Error> {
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
                    // println!("Parsed HTTP request: {:?}", request);
                    if let Err(e) = self.handle_request(stream, &request, root_directories) {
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
 
    fn handle_request(&self, stream: &mut TcpStream, request: &HttpRequest, root_directories: &HashMap<(String, u16), String>) -> Result<(), std::io::Error> {
        match request.method.as_str() {
            "GET" | "POST" | "DELETE" => {
                let host = request.headers.get("Host").unwrap_or(&String::from("127.0.0.1")).to_string();
                let default_port_str = String::from("8080");
                let port_str = request.headers.get("Port").unwrap_or(&default_port_str);
    
                if let Ok(port) = port_str.parse::<u16>() {
                    match request.method.as_str() {
                        "GET" => {
                            if let Some(root_directory) = root_directories.get(&(host.clone(), port)) {
                                let response = handle_get(request, root_directory.as_str());
                                self.send_response(stream, &response)?;
                            } else {
                                // If root directory not found, use default root directory
                                let default_root_directory = "sites/127.0.0.1_8080"; // Default root directory
                                let response = handle_get(request, default_root_directory);
                                self.send_response(stream, &response)?;
                            }
                        }
                        "POST" => {
                            if let Some(root_directory) = root_directories.get(&(host.clone(), port)) {
                                let response = handle_post(request, root_directory.as_str());
                                self.send_response(stream, &response)?;
                            } else {
                                // let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
                                // response.set_body("Root directory not found");
                                // self.send_response(stream, &response)?;

                                let default_root_directory = "sites/127.0.0.1_8080"; // Default root directory
                                let response = handle_post(request, default_root_directory);
                                self.send_response(stream, &response)?;
                            }
                        }
                        "DELETE" => {
                            if let Some(root_directory) = root_directories.get(&(host.clone(), port)) {
                                let response = handle_delete(request, root_directory.as_str());
                                self.send_response(stream, &response)?;
                            } else {
                                // let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
                                // response.set_body("Root directory not found");
                                // self.send_response(stream, &response)?;

                                let default_root_directory = "sites/127.0.0.1_8080"; // Default root directory
                                let response = handle_delete(request, default_root_directory);
                                self.send_response(stream, &response)?;
                            }
                        }
                        _ => unreachable!(), // Unreachable as "GET", "POST", "DELETE" are the only matched cases
                    }
                } else {
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                    response.set_body("Invalid port number");
                    self.send_response(stream, &response)?;
                }
            }
            _ => {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::MethodNotAllowed);
                response.set_body("Method Not Allowed");
                self.send_response(stream, &response)?;
            }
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
