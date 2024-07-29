use super::status::StatusCode;
use std::collections::HashMap;

pub struct HttpResponse {
    pub version: String,
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub is_chunked: bool,
}

impl HttpResponse {
    pub fn new(version: &str, status: StatusCode, is_chunked: bool) -> HttpResponse {
        HttpResponse {
            version: version.to_string(),
            status,
            headers: HashMap::new(),
            body: None,
            is_chunked,
        }
    }

    pub fn set_header(&mut self, key: &str, value: &str) {
        self.headers.insert(key.to_string(), value.to_string());
    }

    pub fn set_body(&mut self, body: &str) {
        self.body = Some(body.to_string());
    }

    pub fn to_string(&self) -> String {
        let mut response = format!("{} {}\r\n", self.version, self.status);

        // Création d'une copie locale des en-têtes
        let mut headers = self.headers.clone();

        // Gestion des en-têtes en fonction du mode chunked
        if self.is_chunked {
            headers.insert("Transfer-Encoding".to_string(), "chunked".to_string());
        } else if let Some(ref body) = self.body {
            headers.insert("Content-Length".to_string(), body.len().to_string());
        }

        // Ajout des en-têtes à la réponse
        for (key, value) in headers.iter() {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }
        response.push_str("\r\n");

        // Ajout du corps de la réponse
        if self.is_chunked {
            response.push_str(&self.format_chunked_body());
        } else if let Some(ref body) = self.body {
            response.push_str(body);
        }

        response
    }

    fn format_chunked_body(&self) -> String {
        let chunk_size = 2; 
        let mut chunked_body = String::new();
        
        if let Some(ref body) = self.body {
            // Découpage du corps en chunks
            for chunk in body.as_bytes().chunks(chunk_size) {
                let chunk_len = format!("{:X}", chunk.len());
                let chunk_str = String::from_utf8_lossy(chunk);
                chunked_body.push_str(&format!("{}\r\n{}\r\n", chunk_len, chunk_str));
            }
        }

        // Indiquer la fin des chunks
        chunked_body.push_str("0\r\n\r\n");
        chunked_body
    }
}
