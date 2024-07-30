use crate::errors::error_pages::get_error_page;
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn extract_filename_from_part_body(body: &[u8]) -> Option<String> {
    let body_str = String::from_utf8_lossy(body);
    for line in body_str.lines() {
        if line.starts_with("Content-Disposition:") {
            if let Some(filename) = line.split(';').find(|s| s.trim().starts_with("filename=")) {
                return Some(filename.split('=').nth(1)?.trim_matches('"').to_string());
            }
        }
    }
    None
}

fn extract_file_content(body: &[u8]) -> Vec<u8> {
    let body_str = String::from_utf8_lossy(body);
    let mut in_content = false;
    let mut file_content = Vec::new();
    let boundary_prefix = "-----------------------------";

    for line in body_str.lines() {
        if in_content {
            if line.starts_with(boundary_prefix) {
                break; // Fin du contenu du fichier
            }
            file_content.extend_from_slice(line.as_bytes());
            file_content.push(b'\n');
        } else if line.is_empty() {
            in_content = true;
        }
    }

    if !file_content.is_empty() {
        file_content.pop(); // Supprimer le dernier '\n' ajouté
    }

    file_content
}

pub fn handle_post(
    request: &HttpRequest,
    root_directory: &str,
    error_pages_path: &str,
    client_body_size_limit: usize,
) -> HttpResponse {
    let path = request.path.trim_start_matches('/'); // Chemin de l'URL

    if let Some(body) = &request.body {
        if request.body.as_ref().unwrap().len() > client_body_size_limit{
            let error_page = get_error_page(413, error_pages_path);
                    let mut response =
                        HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge, false);
                    response.set_body(&error_page);
                    return response;
        }
        let body_bytes = body.as_bytes(); // Convertir en &[u8]
        let filename = extract_filename_from_part_body(body_bytes);
        
        if let Some(filename) = filename {
            let requested_file = PathBuf::from(root_directory).join(path).join(filename);
            // println!("Requested file: {}", requested_file.display());

            if let Some(parent_dir) = requested_file.parent() {
                if !parent_dir.exists() {
                    if let Err(_) = fs::create_dir_all(parent_dir) {
                        let error_page = get_error_page(500, error_pages_path);
                        let mut response =
                            HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                        response.set_body(&error_page);
                        return response;
                    }
                }
            }

            let file_content = extract_file_content(body_bytes);
            if file_content.len() > client_body_size_limit {
                // Vérifier la limite de taille de corps de requête
                let error_page = get_error_page(413, error_pages_path);
                let mut response =
                    HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge, false);
                response.set_body(&error_page);
                return response;
            }

            match fs::File::create(&requested_file) {
                Ok(mut file) => {
                    if let Err(_) = file.write_all(&file_content) {
                        let error_page = get_error_page(500, error_pages_path);
                        let mut response =
                            HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                        response.set_body(&error_page);
                        return response;
                    }
                }
                Err(e) => {
                    eprintln!("Failed to create file: {}", e);
                    let error_page = get_error_page(500, error_pages_path);
                    let mut response =
                        HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                    response.set_body(&error_page);
                    return response;
                }
            }

            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
            response.set_body(
                r#"
                <html>
                    <head>
                        <title>Success</title>
                    </head>
                    <body>
                        <p>File uploaded successfully. Redirecting...</p>
                        <script type="text/javascript">
                            setTimeout(function() {
                                window.location.href = "/";
                            }, 1000); // Redirection après 1 seconde
                        </script>
                    </body>
                </html>
                "#,
            );
            return response;
        }
    }

    let filename = request
        .headers
        .get("file")
        .unwrap_or(&"".to_string())
        .to_string();

        let content_type = request.headers.get("content-type")
        .or_else(|| request.headers.get("Content-Type"));
    if  content_type.unwrap().starts_with("multipart/form-data") {
        if filename.is_empty(){
            let error_page = get_error_page(400, error_pages_path);
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest, false);
            response.set_body(&error_page);
            return response;
        }
    
        let requested_file = PathBuf::from(root_directory).join(path).join(filename);
        // println!("PATH {:?}", requested_file);
        // if !requested_file.exists(){
        //     let error_page = get_error_page(400, error_pages_path);
        //     let mut response =
        //         HttpResponse::new("HTTP/1.1", StatusCode::BadRequest, false);
        //     response.set_body(&error_page);
        //     return response;
        // }
        // println!("Requested file: {}", requested_file.display());
    
        if let Some(parent_dir) = requested_file.parent() {
            print!("HHHH");
            if !parent_dir.exists() {
                if let Err(_) = fs::create_dir_all(parent_dir) {
                    let error_page = get_error_page(500, error_pages_path);
                    let mut response =
                        HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                    response.set_body(&error_page);
                    return response;
                }
            }
        }
    
        match fs::File::create(&requested_file) {
            Ok(mut file) => {
                if let Some(body) = &request.body {
                    let body_bytes = body.as_bytes(); // Convertir en &[u8]
                    if body_bytes.len() > client_body_size_limit {
                        // Vérifier la limite de taille de corps de requête
                        let error_page = get_error_page(413, error_pages_path);
                        let mut response =
                            HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge, false);
                        response.set_body(&error_page);
                        return response;
                    }
                    if let Err(_) = file.write_all(body_bytes) {
                        print!("IIIII");
                        let error_page = get_error_page(500, error_pages_path);
                        let mut response =
                            HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                        response.set_body(&error_page);
                        return response;
                    }
                }
    
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                response.set_body(
                    r#"
                    <html>
                        <head>
                            <title>Success</title>
                        </head>
                        <body>
                            <p>File uploaded successfully. Redirecting...</p>
                            <script type="text/javascript">
                                setTimeout(function() {
                                    window.location.href = "/";
                                }, 500); // Redirection après 0.5 seconde
                            </script>
                        </body>
                    </html>
                    "#,
                );
                return response;
            }
            Err(e) => {
                eprintln!("Failed to create file: {}", e);
                let error_page = get_error_page(500, error_pages_path);
                let mut response =
                    HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                response.set_body(&error_page);
                return response;
            }
        }
        
    }else {
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                response.set_body(
                    r#"
                    <html>
                        <head>
                            <title>Success</title>
                        </head>
                        <body>
                            <p>File uploaded successfully. Redirecting...</p>
                            <script type="text/javascript">
                                setTimeout(function() {
                                    window.location.href = "/";
                                }, 500); // Redirection après 0.5 seconde
                            </script>
                        </body>
                    </html>
                    "#,
                );
                return response;
    }
}

fn extract_filename(content_disposition: &str) -> Option<String> {
    let parts: Vec<&str> = content_disposition.split(';').collect();
    for part in parts {
        let part = part.trim();
        if part.starts_with("filename=") {
            let filename = part.split('=').nth(1)?.trim_matches('"').to_string();
            return Some(filename);
        }
    }
    None
}
