use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::errors::error_pages::get_error_page;
use std::fs;
use std::io::Write;
use std::path::Path;

pub fn handle_post(request: &HttpRequest, root_directory: &str, error_pages_path: &str) -> HttpResponse {
    println!("Entering handle_post");
    println!("Headers: {:?}", request.headers);

    if let Some(multipart_data) = &request.multipart_data {
        println!("Multipart data detected");
        // Handle multipart/form-data
        for part in multipart_data {
            println!("Processing multipart part");
            println!("Part headers: {:?}", part.headers);
            
            if let Some(content_disposition) = part.headers.get("Content-Disposition") {
                println!("Content-Disposition: {}", content_disposition);
                
                if let Some(filename) = extract_filename(content_disposition) {
                    println!("Extracted filename: {}", filename);
                    
                    let requested_file = format!("{}/{}", root_directory, filename);
                    println!("Requested file: {}", requested_file);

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

                    match fs::File::create(&requested_file) {
                        Ok(mut file) => {
                            if part.body.len() > 10_485_760 { // 10MB
                                let error_page = get_error_page(413, error_pages_path);
                                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::PayloadTooLarge);
                                response.set_body(&error_page);
                                return response;
                            }
                            if let Err(_) = file.write_all(&part.body) {
                                let error_page = get_error_page(500, error_pages_path);
                                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                                response.set_body(&error_page);
                                return response;
                            }
                            println!("File written successfully");
                        }
                        Err(e) => {
                            eprintln!("Failed to create file: {}", e);
                            let error_page = get_error_page(500, error_pages_path);
                            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
                            response.set_body(&error_page);
                            return response;
                        }
                    }
                } else {
                    println!("No filename found in Content-Disposition");
                }
            } else {
                println!("No Content-Disposition header found");
            }
        }
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok);
        response.set_body("File uploaded successfully");
        println!("Sending success response for multipart");
        return response;
    } else {
        println!("No multipart data detected");
    }

    // Handle non-multipart POST requests
    let filename = request.headers.get("file").unwrap_or(&"".to_string()).to_string();

    if filename.is_empty() {
        let error_page = get_error_page(400, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
        response.set_body(&error_page);
        return response;
    }

    let requested_file = format!("{}/{}", root_directory, filename);
    println!("Requested file: {}", requested_file);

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
            println!("Sending success response for non-multipart");
            response
        }
        Err(e) => {
            eprintln!("Failed to create file: {}", e);
            let error_page = get_error_page(500, error_pages_path);
            let mut response = HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError);
            response.set_body(&error_page);
            response
        }
    }
}

fn extract_filename(content_disposition: &str) -> Option<String> {
    content_disposition
        .split(';')
        .find(|part| part.trim().starts_with("filename="))
        .and_then(|filename_part| {
            filename_part
                .split('=')
                .nth(1)
                .map(|filename| filename.trim_matches('"').to_string())
        })
}
