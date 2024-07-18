use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;

pub fn handle_get(request: &HttpRequest, root_directory: &str) -> HttpResponse {
    let requested_file = format!("{}{}", root_directory, request.path);
    println!("Requested file: {}", requested_file);
    match fs::read(&requested_file) {
        Ok(content) => {
            let content_str = String::from_utf8_lossy(&content);  // Convert Vec<u8> to String
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
            response.set_body(content_str.as_ref());  // Pass &str to set_body
            response
        }
        Err(_) => {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
            response.set_body("File not found");
            response
        }
    }
}
