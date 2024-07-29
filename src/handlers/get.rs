use crate::cgi::execute_cgi;
use crate::errors::error_pages::get_error_page;
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::interface::get_interface_html;
use std::fs;
use std::net::TcpStream;
use std::path::PathBuf;

pub fn handle_get(
    request: &HttpRequest,
    root_directory: &str,
    error_pages_path: &str,
    global_default_file: &str,
    stream: &mut TcpStream,
) -> HttpResponse {
    let mut requested_path = PathBuf::from(root_directory);
    requested_path.push(request.path.trim_start_matches('/'));

    if requested_path.is_dir() {
        // Gestion des répertoires
        let dir_contents =
            fs::read_dir(&requested_path).unwrap_or(fs::read_dir(root_directory).unwrap());
        if dir_contents.count() == 0 {
            let global_default_path = PathBuf::from(root_directory).join(global_default_file);
            if global_default_path.is_file() {
                match fs::read(&global_default_path) {
                    Ok(content) => {
                        let content_str = String::from_utf8_lossy(&content);
                        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                        response.set_body(content_str.as_ref());
                        return response;
                    }
                    Err(_) => {
                        // Si on ne peut pas lire le fichier global par défaut, on continue avec l'interface HTML
                    }
                }
            }
        }
        // Générer l'interface HTML pour ce répertoire
        let html = get_interface_html(
            requested_path.to_str().unwrap_or(root_directory),
            &request.path,
        );
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
        response.set_body(&html);
        response
    } else if requested_path.is_file() {
        // Gestion des fichiers
        let extension = requested_path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "cgi" | "py" | "php" => {
                // Exécuter le script CGI
                execute_cgi(requested_path.to_str().unwrap(), stream);
                // Comme execute_cgi écrit directement dans le stream, nous retournons une réponse vide
                HttpResponse::new("HTTP/1.1", StatusCode::Ok, false)
            }
            _ => {
                // Servir le fichier comme contenu statique
                match fs::read(&requested_path) {
                    Ok(content) => {
                        let content_str = String::from_utf8_lossy(&content);
                        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                        response.set_body(content_str.as_ref());
                        response
                    }
                    Err(_) => {
                        let error_page = get_error_page(404, error_pages_path);
                        let mut response =
                            HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
                        response.set_body(&error_page);
                        response
                    }
                }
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
