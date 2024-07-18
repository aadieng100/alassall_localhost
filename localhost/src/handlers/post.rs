use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn handle_post(request: &HttpRequest, root_directory: &str) -> HttpResponse {
    // Extraire le nom du fichier depuis l'en-tête "file"
    let filename = request.headers.get("file").unwrap_or(&String::from("")).to_string();
    
    if filename.is_empty() {
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
        response.set_body("File name missing in the request header");
        return response;
    }

    let requested_file = format!("{}/{}", root_directory, filename);
    println!("Requested file: {}", requested_file);

    // Vérifier si le répertoire parent existe, sinon le créer
    if let Some(parent_dir) = Path::new(&requested_file).parent() {
        if !parent_dir.exists() {
            if let Err(_) = fs::create_dir_all(parent_dir) {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                response.set_body("Failed to create directory for file");
                return response;
            }
        }
    }

    // Écrire dans le fichier demandé
    match fs::File::create(&requested_file) {
        Ok(mut file) => {
            if let Some(body) = &request.body {
                if let Err(_) = file.write_all(body.as_bytes()) {
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                    response.set_body("Failed to write file");
                    return response;
                }
            } else {
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
                response.set_body("Request body missing");
                return response;
            }
            
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
            response.set_body("File uploaded successfully");
            response
        }
        Err(e) => {
            eprintln!("Failed to create file: {}", e); // Affichage de l'erreur
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
            response.set_body("Failed to create file\n");
            response
        }
    }
}
