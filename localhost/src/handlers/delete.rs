use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::errors::error_pages::get_error_page;
use std::fs;
use std::path::Path;

pub fn handle_delete(request: &HttpRequest, root_directory: &str, error_pages_path: &str) -> HttpResponse {
    let requested_file = format!("{}/{}", root_directory, request.path.trim_start_matches('/'));
    println!("Requested file to delete: {}", requested_file);

    // Vérifier si le fichier existe
    if Path::new(&requested_file).exists() {
        match fs::remove_file(&requested_file) {
            Ok(_) => {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
                response.set_body("File deleted successfully");
                response
            }
            Err(e) => {
                eprintln!("Failed to delete file: {}", e); // Affichage de l'erreur
                let error_page = get_error_page(500, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                response.set_body(&error_page);
                response
            }
        }
    } else {
        let error_page = get_error_page(404, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
        response.set_body(&error_page);
        response
    }
}
