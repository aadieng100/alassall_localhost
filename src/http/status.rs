/*
Ce fichier définit l'énumération StatusCode qui représente
les codes de statut HTTP courants et fournit des méthodes
pour les convertir en chaînes de caractères et obtenir leur code numérique.
*/

#[derive(Debug, Clone, Copy)]
pub enum StatusCode {
    Ok = 200,
    BadRequest = 400,
    NotFound = 404,
    InternalServerError = 500,
    UnsupportedMediaType = 415,
}

impl StatusCode {
    pub fn reason_phrase(&self) -> &str {
        match *self {
            StatusCode::Ok => "OK",
            StatusCode::BadRequest => "Bad Request",
            StatusCode::NotFound => "Not Found",
            StatusCode::InternalServerError => "Internal Server Error",
            StatusCode::UnsupportedMediaType => "Unsupported Media Type"
        }
    }

    pub fn code(&self) -> u16 {
        *self as u16
    }

    pub fn from_code(code: u16) -> Option<StatusCode> {
        match code {
            200 => Some(StatusCode::Ok),
            400 => Some(StatusCode::BadRequest),
            404 => Some(StatusCode::NotFound),
            500 => Some(StatusCode::InternalServerError),
            415 => Some(Self::UnsupportedMediaType),
            _ => None,
        }
    }
}

impl std::fmt::Display for StatusCode {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {}", self.code(), self.reason_phrase())
    }
}
