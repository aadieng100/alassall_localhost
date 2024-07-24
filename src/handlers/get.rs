use crate::errors::error_pages::get_error_page;
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::interface::get_interface_html;
use std::fs;
use std::path::PathBuf;

pub fn handle_get(
    request: &HttpRequest,
    root_directory: &str,
    error_pages_path: &str,
) -> HttpResponse {
    let mut requested_file = PathBuf::from(root_directory);
     println!("************************************* {:?}",requested_file);
    if request.path == "/" {
        // Renvoie l'interface HTML avec la liste des fichiers
        let html = get_interface_html(root_directory);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
        response.set_body(&html);
        response
    } else {
        requested_file.push(&request.path.trim_start_matches('/'));
        println!("(((((((((((((((()))))))))))))))){:?}",requested_file);
        match fs::read(&requested_file) {
            Ok(content) => {
         
                let content_str = String::from_utf8_lossy(&content);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                response.set_body(content_str.as_ref());
                response
            }
            Err(_) => {
                println!("asddddddddddddddddddddddddddd");
                let error_page = get_error_page(405, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
                response.set_body(&error_page);
                response
            }
        }
    }
}
