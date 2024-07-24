use crate::errors::error_pages::get_error_page;
use crate::handlers::delete::handle_delete;
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

fn extract_filename_from_part_body(body: &Vec<u8>) -> Option<String> {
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

fn extract_file_content(body: &Vec<u8>) -> Vec<u8> {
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
    // Vérifier si la requête est une DELETE déguisée en POST
    println!("{:?}", (&request.body));
    println!();
    println!();
    println!();
    println!();
    let mut form_data = HashMap::new();

    // Vérifier si la requête a un corps
    if let Some(body) = &request.body {
        for pair in body.split('&') {
            let mut key_value = pair.splitn(2, '=');
            if let (Some(key), Some(value)) = (key_value.next(), key_value.next()) {
                let key = urlencoding::decode(key).unwrap_or_else(|_| key.to_string());
                let value = urlencoding::decode(value).unwrap_or_else(|_| value.to_string());
                form_data.insert(key, value);
            }
        }
    }

    if let Some(method) = form_data.get("_method") {
        if method == "DELETE" {
            return handle_delete(request, root_directory, error_pages_path);
        }
    } else {
        println!("MERDEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEE");
    }

    if let Some(multipart_data) = &request.multipart_data {
        println!("Multipart data detected");
        for part in multipart_data {
            println!("Processing multipart part");
            println!("Part headers: {:?}", part.headers);

            let filename = part
                .headers
                .get("Content-Disposition")
                .and_then(|cd| extract_filename(cd))
                .or_else(|| extract_filename_from_part_body(&part.body));

            if let Some(filename) = filename {
                println!("Extracted filename: {}", filename);
                let requested_file = format!("{}/{}", root_directory, filename);
                println!("Requested file: {}", requested_file);

                if let Some(parent_dir) = Path::new(&requested_file).parent() {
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

                let file_content = extract_file_content(&part.body);

                match fs::File::create(&requested_file) {
                    Ok(mut file) => {
                        if file_content.len() > client_body_size_limit {
                            // Vérifier la limite de taille de corps de requête
                            let error_page = get_error_page(413, error_pages_path);
                            let mut response =
                                HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge, false);
                            response.set_body(&error_page);
                            return response;
                        }
                        if let Err(_) = file.write_all(&file_content) {
                            let error_page = get_error_page(500, error_pages_path);
                            let mut response =
                                HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                            response.set_body(&error_page);
                            return response;
                        }
                        println!("File written successfully");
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
            } else {
                println!("No filename found in part headers or body");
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
                        }, 1000); // Redirection après 2 secondes
                    </script>
                </body>
            </html>
            "#,
        );
        println!("Sending success response for multipart");
        return response;
    } else {
        println!("No multipart data detected");
    }

    // Handle non-multipart POST requests
    let filename = request
        .headers
        .get("file")
        .unwrap_or(&"".to_string())
        .to_string();

    if filename.is_empty() {
        let error_page = get_error_page(400, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest, false);
        response.set_body(&error_page);
        return response;
    }

    let requested_file = format!("{}/{}", root_directory, filename);
    println!("Requested file: {}", requested_file);

    if let Some(parent_dir) = Path::new(&requested_file).parent() {
        if !parent_dir.exists() {
            if let Err(_) = fs::create_dir_all(parent_dir) {
                let error_page = get_error_page(500, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                response.set_body(&error_page);
                return response;
            }
        }
    }

    match fs::File::create(&requested_file) {
        Ok(mut file) => {
            if let Some(body) = &request.body {
                if body.len() > client_body_size_limit {
                    // Vérifier la limite de taille de corps de requête
                    let error_page = get_error_page(413, error_pages_path);
                    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge, false);
                    response.set_body(&error_page);
                    return response;
                }
                if let Err(_) = file.write_all(body.as_bytes()) {
                    let error_page = get_error_page(500, error_pages_path);
                    let mut response =
                        HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                    response.set_body(&error_page);
                    return response;
                }
            } else {
                let error_page = get_error_page(400, error_pages_path);
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest, false);
                response.set_body(&error_page);
                return response;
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
                            }, 500); // Redirection après 2 secondes
                        </script>
                    </body>
                </html>
                "#,
            );
            println!("Sending success response for non-multipart");
            return response;
        }
        Err(e) => {
            eprintln!("Failed to create file: {}", e);
            let error_page = get_error_page(500, error_pages_path);
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
            response.set_body(&error_page);
            return response;
        }
    }

    let error_page = get_error_page(400, error_pages_path);
    let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest, false);
    response.set_body(&error_page);
    response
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
