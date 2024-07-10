/*
Ce fichier définit la structure `HttpResponse` et implémente
des fonctions pour construire les réponses HTTP.
*/

use std::collections::HashMap;
use super::status::StatusCode;

pub struct HttpResponse {
    pub version: String,
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

impl HttpResponse {
    pub fn new(version: &str, status: StatusCode) -> HttpResponse {
        HttpResponse {
            version: version.to_string(),
            status,
            headers: HashMap::new(),
            body: None,
        }
    }

    pub fn set_header(&mut self, key: &str, value: &str) {
        self.headers.insert(key.to_string(), value.to_string());
    }

    pub fn set_body(&mut self, body: &str) {
        self.body = Some(body.to_string());
    }

    pub fn to_string(&self) -> String {
        let mut response = format!(
            "{} {}\r\n",
            self.version, self.status
        );
        for (key, value) in &self.headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }
        response.push_str("\r\n");
        if let Some(ref body) = self.body {
            response.push_str(body);
        }
        response
    }
}