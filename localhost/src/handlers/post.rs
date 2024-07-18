use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn handle_post(request: &HttpRequest, root_directory: &str) -> HttpResponse {
    let requested_file = format!("{}{}", root_directory, request.path);
    println!("Requested file: {}", requested_file);

    // Vérifier si le chemin demandé pointe vers un répertoire existant
    let path = Path::new(&requested_file);
    if path.is_dir() {
        // Si c'est un répertoire, ajouter le nom de fichier par défaut (test.html par exemple)
        let default_filename = "test.html";
        let mut new_path = PathBuf::from(path);
        new_path.push(default_filename);
        new_path.set_extension(""); // Supprimer toute extension existante pour éviter des conflits
        new_path = new_path.canonicalize().unwrap_or(new_path);

        // Mettre à jour le chemin demandé avec le chemin valide
        let requested_file = new_path.to_str().unwrap();
        println!("Updated requested file: {}", requested_file);
    }

    // Assurer que le répertoire parent existe, sinon le créer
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
