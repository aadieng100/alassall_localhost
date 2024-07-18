use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;

pub fn handle_delete(request: &HttpRequest, root_directory: &str) -> HttpResponse {
    let requested_file = format!("{}{}", root_directory, request.path);
    match fs::remove_file(&requested_file) {
        Ok(_) => {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
            response.set_body("File deleted successfully");
            response
        }
        Err(_) => {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
            response.set_body("File not found");
            response
        }
    }
}
