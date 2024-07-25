/*
Ce fichier définit la structure `HttpRequest` et implémente
des fonctions pour parser les requêtes HTTP entrantes.
*/

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub host: Option<String>,  // Add the host field
}

impl HttpRequest {
    pub fn parse(request: &str) -> Result<HttpRequest, &'static str> {
        let mut lines = request.lines();
        let request_line = lines.next().ok_or("Request line missing")?;

        let mut parts = request_line.split_whitespace();
        let method = parts.next().ok_or("Method missing")?.to_string();
        let path = parts.next().ok_or("Path missing")?.to_string();
        let version = parts.next().ok_or("Version missing")?.to_string();

        let mut headers = HashMap::new();
        for line in lines.by_ref() {
            if line.is_empty() {
                break;
            }
            let mut header_parts = line.splitn(2, ':');
            let key = header_parts
                .next()
                .ok_or("Header key missing")?
                .trim()
                .to_string();
            let value = header_parts
                .next()
                .ok_or("Header value missing")?
                .trim()
                .to_string();
            headers.insert(key, value);
        }

        let body = lines.collect::<Vec<&str>>().join("\n");
        let body = if body.is_empty() { None } else { Some(body) };
        // Extract the host from the headers
        let host = headers.get("Host").cloned();

        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
            host,
        })
    }
}
