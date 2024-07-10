use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::thread;

mod http;
use http::{HttpRequest, HttpResponse, StatusCode};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    match stream.read(&mut buffer) {
        Ok(size) => {
            let request_str = String::from_utf8_lossy(&buffer[..size]);
            match HttpRequest::parse(&request_str) {
                Ok(request) => {
                    println!("Received request: {} {}", request.method, request.path);
                    
                    // Exemple de logique de routage simple
                    let (status, body) = match (request.method.as_str(), request.path.as_str()) {
                        ("GET", "/") => (StatusCode::Ok, "Welcome to our server!"),
                        ("GET", "/about") => (StatusCode::Ok, "This is a simple Rust HTTP server."),
                        _ => (StatusCode::NotFound, "404 Not Found"),
                    };

                    let mut response = HttpResponse::new("HTTP/1.1", status);
                    response.set_header("Content-Type", "text/plain");
                    response.set_body(body);

                    if let Err(e) = stream.write_all(response.to_string().as_bytes()) {
                        eprintln!("Failed to send response: {}", e);
                    }
                },
                Err(e) => {
                    eprintln!("Failed to parse request: {}", e);
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                    response.set_body("400 Bad Request");
                    if let Err(e) = stream.write_all(response.to_string().as_bytes()) {
                        eprintln!("Failed to send error response: {}", e);
                    }
                }
            }
        },
        Err(e) => eprintln!("Failed to read from connection: {}", e),
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("Failed to bind to address");
    println!("Server listening on http://127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(|| {
                    handle_client(stream);
                });
            }
            Err(e) => {
                eprintln!("Failed to establish connection: {}", e);
            }
        }
    }
}