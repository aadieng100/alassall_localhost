use crate::errors::error_pages::get_error_page;
use crate::http::{HttpRequest, HttpResponse, StatusCode};
use std::fs;
use std::path::Path;

pub fn handle_delete(
    request: &HttpRequest,
    root_directory: &str,
    error_pages_path: &str,
) -> HttpResponse {
    // Extraire le nom du fichier à partir du chemin de la requête
    let requested_file = format!(
        "{}/{}",
        root_directory,
        request.path.trim_start_matches('/')
    );
    // println!("Requested file to delete: {}", requested_file);

    // Vérifier si le fichier existe
    if Path::new(&requested_file).exists() {
        // Essayer de supprimer le fichier
        match fs::remove_file(&requested_file) {
            Ok(_) => {
                // Réponse de succès si la suppression a réussi
                let mut response = HttpResponse::new("HTTP/1.1", StatusCode::Ok, false);
                response.set_body(
                    r#"
                    <!DOCTYPE html>
                    <html>
                    <head>
                        <title>File Deleted</title>
                    </head>
                    <body>
                        <div class="center_div">
                            <h1 style="color: red;">File deleted successfully</h1>
                        </div>
                        <script type="text/javascript">
                            setTimeout(function() {
                                window.location.href = "/";
                            }, 100); // Redirection après 2 secondes
                        </script>
                    </body>
                    </html>
                    "#,
                );
                println!("File deleted successfully");
                return response;
            }
            Err(e) => {
                // Gestion des erreurs si la suppression échoue
                eprintln!("Failed to delete file: {}", e);
                let error_page = get_error_page(500, error_pages_path);
                let mut response =
                    HttpResponse::new("HTTP/1.1", StatusCode::InternalServerError, false);
                response.set_body(&error_page);
                return response;
            }
        }
    } else {
        // Gestion du cas où le fichier n'existe pas
        let error_page = get_error_page(404, error_pages_path);
        let mut response = HttpResponse::new("HTTP/1.1", StatusCode::NotFound, false);
        response.set_body(&error_page);
        return response;
    }
}
