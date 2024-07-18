use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;
use std::path::PathBuf;

pub fn handle_get(request: &HttpRequest, root_directory: &str) -> HttpResponse {
    // Si la requête est à la racine, servir index.html
    let mut requested_file = PathBuf::from(root_directory);
    if request.path == "/" {
        requested_file.push("index.html");
    } else {
        // Supprimer les slashs de début pour éviter des problèmes de chemin
        requested_file.push(&request.path.trim_start_matches('/'));
    }

    println!("Requested file: {}", requested_file.display());

    // Lire le fichier demandé
    match fs::read(&requested_file) {
        Ok(content) => {
            let content_str = String::from_utf8_lossy(&content);  // Convertir Vec<u8> en String
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
            response.set_body(content_str.as_ref());  // Passer &str à set_body
            response
        }
        Err(_) => {
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
            response.set_body("File not found");
            response
        }
    }
}
