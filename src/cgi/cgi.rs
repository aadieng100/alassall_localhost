use std::{
    fs,
    io::{self, Write},
    net::TcpStream,
    path::Path,
    process::Command,
};

use crate::config::ServerConfig;
use crate::http::response::HttpResponse;
use crate::http::status::StatusCode;
// use crate::http::{HttpRequest, HttpResponse, StatusCode};

pub fn serve_static(
    file_path: &str,
    stream: &mut TcpStream,
    config: ServerConfig,
    hosts: &Vec<&str>,
) {
    if !Path::new(file_path).exists() {
        serve_404(stream, config, hosts);
        return;
    }
    match fs::read(file_path) {
        Ok(content) => {
            let extension = file_path.split('.').last().unwrap_or("");
            let content_type = match extension {
                "html" => "text/html",
                "txt" => "text/plain",
                "php" => {
                    execute_php(file_path, stream, config, hosts);
                    return;
                }
                "py" => {
                    execute_python(file_path, stream, config, hosts);
                    return;
                }
                "css" => "text/css",
                _ => "application/octet-stream", // type par défaut
            };
            // ADD THE COOKIE IN THE HEADER
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n",
                content_type,
                content.len()
            );
            stream.write(response.as_bytes()).unwrap();
            stream.write(&content).unwrap();
        }
        Err(_) => {
            // serve_404(stream);
            println!("Servir 404");
        }
    }
}

fn execute_php(
    file_path: &str,
    stream: &mut TcpStream,
    config: ServerConfig,
    hosts: &Vec<&str>,
) -> io::Result<()> {
    let output = Command::new("php")
        .arg(file_path)
        .output()
        .expect("Échec de l'exécution du script PHP");
    if output.status.success() {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n",
            output.stdout.len()
        );
        stream.write(response.as_bytes()).unwrap();
        stream.write(&output.stdout)?;
    } else {
        eprintln!(
            "Erreur dans l'exécution de PHP : {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serve_500(stream, config, hosts); // Serve 500 error if PHP execution fails
    }
    Ok(())
}
fn execute_python(
    file_path: &str,
    stream: &mut TcpStream,
    config: ServerConfig,
    hosts: &Vec<&str>,
) -> io::Result<()> {
    let output = Command::new("python3")
        .arg(file_path)
        .output()
        .expect("Échec de l'exécution du script Python");
    if output.status.success() {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n",
            output.stdout.len()
        );
        stream.write(response.as_bytes()).unwrap();
        stream.write(&output.stdout)?;
    } else {
        eprintln!(
            "Erreur dans l'exécution de Python : {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serve_500(stream, config, hosts); // Serve 500 error if Python execution fails
    }
    Ok(())
}

pub fn serve_404(stream: &mut TcpStream, config: ServerConfig, hosts: &Vec<&str>) {
    // let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound);
    // response.set_body("Not found");
    // let response_str = response.to_string();
    // stream.write_all(response_str.as_bytes()).unwrap();
    // let hosts: Vec<&str> = request.host.as_ref().unwrap().split(":").collect();
    let mut err_path = Some(String::new());
    for serv in config.servers {
        if hosts[0] == serv.host {
            err_path = serv.error_pages.get(&404).cloned();
        }
    }
    let status_line = "HTTP/1.1 404 NOT FOUND";
    let mut contents = String::new();
    if err_path.is_some() {
        contents = match fs::read_to_string(err_path.unwrap()) {
            Ok(c) => c,
            Err(_) => String::new(),
        }
    }
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
    }
}

pub fn serve_400(stream: &mut TcpStream, config: ServerConfig) {
    // let mut response = HttpResponse::new("HTTP/1.1", StatusCode::BadRequest);
    // response.set_body("Bad request");
    // let response_str = response.to_string();
    // stream.write_all(response_str.as_bytes()).unwrap();
    let err_path: Option<String> = config
        .servers
        .iter()
        .find_map(|ser| ser.error_pages.get(&400).cloned());

    let status_line = "HTTP/1.1 400 BAD REQUEST";
    let mut contents = String::new();
    if err_path.is_some() {
        contents = match fs::read_to_string(err_path.unwrap()) {
            Ok(c) => c,
            Err(_) => String::new(),
        }
    }
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    // stream.write_all(response.as_bytes()).expect("Error");
    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
    }
}

pub fn serve_500(stream: &mut TcpStream, config: ServerConfig, hosts: &Vec<&str>) {
    // let response = "HTTP/1.1 500 Internal server error\r\n\r\n500 Internal server error";
    // stream.write(response.as_bytes()).unwrap();
    let mut err_path = Some(String::new());
    for serv in config.servers {
        if hosts[0] == serv.host {
            err_path = serv.error_pages.get(&500).cloned();
        }
    }
    let status_line = "HTTP/1.1 500 INTERNAL SERVER";
    let mut contents = String::new();
    if err_path.is_some() {
        contents = match fs::read_to_string(err_path.unwrap()) {
            Ok(c) => c,
            Err(_) => String::new(),
        }
    }
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
    }
}

pub fn serve_405(stream: &mut TcpStream, error_path: Option<&String>) {
    // let response = "HTTP/1.1 405 METHOD NOT ALLOWED\r\n\r\n405 METHOD NOT ALLOWED";
    // stream.write(response.as_bytes()).unwrap();
    let status_line = "HTTP/1.1 405 METHOD NOT ALLOWED";
    let mut contents = String::new();
    if error_path.is_some() {
        contents = match fs::read_to_string(error_path.unwrap()) {
            Ok(c) => c,
            Err(_) => String::new(),
        }
    }
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
    }
}

// pub fn serve_415(stream: &mut TcpStream) {
//     let mut response = HttpResponse::new("HTTP/1.1", StatusCode::UnsupportedMediaType, false);
//     response.set_body("Unsupported Media Type");
//     let response_str = response.to_string();
//     stream.write_all(response_str.as_bytes()).unwrap();
// }

pub fn serve_415(stream: &mut TcpStream, config: ServerConfig, host: &String) {
    // let response = "HTTP/1.1 500 Internal server error\r\n\r\n500 Internal server error";
    // stream.write(response.as_bytes()).unwrap();
    let mut err_path = Some(String::new());
    for serv in config.servers {
        if *host == serv.host {
            err_path = serv.error_pages.get(&415).cloned();
        }
    }
    let status_line = "HTTP/1.1 415 Unsupported Media Type";
    let mut contents = String::new();
    if err_path.is_some() {
        contents = match fs::read_to_string(err_path.unwrap()) {
            Ok(c) => c,
            Err(_) => String::new(),
        }
    }
    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write response: {}", e);
    }
}

pub fn list_files(
    dir_path: &str,
    stream: &mut TcpStream,
    config: ServerConfig,
    hosts: &Vec<&str>,
) -> io::Result<()> {
    let path = Path::new(dir_path);

    if path.exists() && path.is_dir() {
        let mut entries = fs::read_dir(dir_path)?
            .map(|res| res.map(|e| e.path()))
            .collect::<Result<Vec<_>, io::Error>>()?;
        entries.sort();
        let mut content = String::new();
        content.push_str("<html><body><h1>Index of ");
        content.push_str(dir_path);
        content.push_str("</h1><ul>");
        for entry in entries {
            let metadata = fs::metadata(&entry)?;
            if let Some(name) = entry.file_name() {
                content.push_str("<li><a href=\"");
                content.push_str(name.to_str().unwrap());
                if metadata.is_dir() {
                    content.push_str("/\">");
                } else {
                    content.push_str("\">");
                }
                content.push_str(name.to_str().unwrap());
                content.push_str("</a></li>");
            }
        }
        content.push_str("</ul></body></html>");
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n",
            content.len()
        );
        stream.write(response.as_bytes())?;
        stream.write(content.as_bytes())?;
    } else {
        serve_404(stream, config, hosts);
    }
    Ok(())
}

pub fn execute_cgi(cgi_path: &str, stream: &mut TcpStream) {
    let output = Command::new("python")
        .arg(cgi_path)
        .output()
        .expect("Échec de l'exécution du CGI");
    if output.status.success() {
        eprintln!(
            "Erreur dans l'exécution de CGI : {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n",
        output.stdout.len()
    );
    stream.write(response.as_bytes()).unwrap();
    stream.write(&output.stdout).unwrap();
}
