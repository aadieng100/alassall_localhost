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
    let mut requested_path = PathBuf::from(root_directory);
    requested_path.push(request.path.trim_start_matches('/'));

    if requested_path.is_dir() {
        // Si c'est un répertoire, générer l'interface HTML pour ce répertoire
        let html = get_interface_html(requested_path.to_str().unwrap_or(root_directory), &request.path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
        response.set_body(&html);
        response
    } else if requested_path.is_file() {
        // Si c'est un fichier, le lire et le renvoyer
        match fs::read(&requested_path) {
            Ok(content) => {
                let content_str = String::from_utf8_lossy(&content);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                response.set_body(content_str.as_ref());
                response
            }
            Err(_) => {
                let error_page = get_error_page(404, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
                response.set_body(&error_page);
                response
            }
        }
    } else {
        // Si le chemin n'existe pas, renvoyer une erreur 404
        let error_page = get_error_page(404, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
        response.set_body(&error_page);
        response
    }
}
