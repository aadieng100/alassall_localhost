use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::errors::error_pages::get_error_page;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn handle_post(request: &HttpRequest, root_directory: &str, error_pages_path: &str) -> HttpResponse {
    // Extraire le nom du fichier depuis l'en-tête "file"
    let filename = request.headers.get("file").unwrap_or(&String::from("")).to_string();
    
    if filename.is_empty() {
        let error_page = get_error_page(400, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
        response.set_body(&error_page);
        return response;
    }

    let requested_file = format!("{}/{}", root_directory, filename);
    println!("Requested file: {}", requested_file);

    // Vérifier si le répertoire parent existe, sinon le créer
    if let Some(parent_dir) = Path::new(&requested_file).parent() {
        if !parent_dir.exists() {
            if let Err(_) = fs::create_dir_all(parent_dir) {
                let error_page = get_error_page(500, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                response.set_body(&error_page);
                return response;
            }
        }
    }

    // Écrire dans le fichier demandé
    match fs::File::create(&requested_file) {
        Ok(mut file) => {
            if let Some(body) = &request.body {
                if body.len() > 10_485_760 { // 10MB
                    let error_page = get_error_page(413, error_pages_path);
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge);
                    response.set_body(&error_page);
                    return response;
                }
                if let Err(_) = file.write_all(body.as_bytes()) {
                    let error_page = get_error_page(500, error_pages_path);
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                    response.set_body(&error_page);
                    return response;
                }
            } else {
                let error_page = get_error_page(400, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                response.set_body(&error_page);
                return response;
            }
            
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
            response.set_body("File uploaded successfully");
            response
        }
        Err(e) => {
            eprintln!("Failed to create file: {}", e); // Affichage de l'erreur
            let error_page = get_error_page(500, error_pages_path);
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
            response.set_body(&error_page);
            response
        }
    }
}
