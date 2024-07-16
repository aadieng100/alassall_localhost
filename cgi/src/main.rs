use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::{fs, io};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Serveur en marche sur http://127.0.0.1:8080/");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_request(stream),
            Err(e) => eprintln!("Erreur lors de la connexion : {}", e),
        }
    }
}

fn handle_request(mut stream: TcpStream) {
    //  Start Traitement des requêtes

    // Lecture de la requête : Nous lisons la requête envoyée par le client dans un tampon.
    // Analyse de la requête : Nous convertissons le tampon en une chaîne et obtenons la ligne de requête (par exemple, GET /).
    // Détermination du chemin : En fonction du chemin demandé, nous construisons le chemin complet du fichier à servir. Si le chemin se termine par /, nous ajoutons index.html.

    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();
    let request = String::from_utf8_lossy(&buffer);
    let request_line = request.lines().next().unwrap();

    let path = request_line.split_whitespace().nth(1).unwrap();
    if path == "/" {
        serve_static(&"./index.html", stream);
    } else if path.ends_with('/') {
        list_files(&format!(".{}", path), stream).unwrap();
    } else {
        let file_path = &format!(".{}", path);

        if let Ok(metadata) = fs::metadata(file_path) {
            if metadata.is_file() {
                // Si c'est un fichier, exécuter le CGI si nécessaire
                if file_path.starts_with("./cgi-bin/") {
                    execute_cgi(file_path, stream);
                } else {
                    serve_static(file_path, stream);
                }
            } else {
                // Si ce n'est pas un fichier (peut-être un répertoire), traiter en conséquence
                serve_404(stream);
            }
        } else {
            // Si le chemin n'existe pas, répondre avec une erreur 404
            serve_404(stream);
        }
        // serve_404(stream);
    };
}

// Fonction pour servir des fichiers statiques
// Lecture du fichier : Le contenu du fichier est lu depuis le système de fichiers.
// Détermination du type MIME : Nous utilisons mime pour déterminer le type de contenu (comme text/html).
// Envoi de la réponse : Nous construisons la réponse HTTP et l'envoyons au client.

fn serve_static(file_path: &str, mut stream: TcpStream) {
    if !Path::new(file_path).exists() {
        serve_404(stream);
        return;
    }
    match fs::read(file_path) {
        Ok(content) => {
            let extension = file_path.split('.').last().unwrap_or("");
            let content_type = match extension {
                "html" => "text/html",
                "txt" => "text/plain",
                "php" => {
                    execute_php(file_path, stream);
                    return;
                }
                "py" => {
                    execute_python(file_path, stream);
                    return;
                }
                "css" => "text/css",
                _ => "application/octet-stream", // type par défaut
            };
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

//  Fonction pour exécuter le CGI
// Exécution du script : Nous exécutons le script CGI et récupérons sa sortie.
// Envoi de la réponse : La réponse HTTP est construite avec le contenu du script CGI.

fn execute_cgi(cgi_path: &str, mut stream: TcpStream) {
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

// Gestion des erreurs 404
fn serve_404(mut stream: TcpStream) {
    let response = "HTTP/1.1 404 Not Found\r\n\r\n404 Not Found";
    stream.write(response.as_bytes()).unwrap();
}

fn serve_500(mut stream: TcpStream) {
    let response = "HTTP/1.1 500 Internal server error\r\n\r\n500 Internal server error";
    stream.write(response.as_bytes()).unwrap();
}

fn list_files(dir_path: &str, mut stream: TcpStream) -> io::Result<()> {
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
            if let Some(name) = entry.file_name() {
                content.push_str("<li><a href=\"");
                content.push_str(name.to_str().unwrap());
                content.push_str("\">");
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
        serve_404(stream);
    }

    Ok(())
}

fn execute_php(file_path: &str, mut stream: TcpStream) {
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
        stream.write(&output.stdout).unwrap();
    } else {
        eprintln!(
            "Erreur dans l'exécution de PHP : {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serve_500(stream); // Serve 500 error if PHP execution fails
    }
}

fn execute_python(file_path: &str, mut stream: TcpStream) {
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
        stream.write(&output.stdout).unwrap();
    } else {
        eprintln!(
            "Erreur dans l'exécution de Python : {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serve_500(stream); // Serve 500 error if Python execution fails
    }
}
