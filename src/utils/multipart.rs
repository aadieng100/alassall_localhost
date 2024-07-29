use std::collections::HashMap;

pub struct MultipartFormData {
    pub fields: HashMap<String, String>,
    pub files: HashMap<String, (String, String)>, // Nom de champ => (Nom de fichier, Contenu)
}

pub fn parse_multipart(body: &str, boundary: &str) -> MultipartFormData {
    let mut fields = HashMap::new();
    let mut files = HashMap::new();

    let boundary_prefix = format!("--{}", boundary);
    let boundary_suffix = format!("--{}--", boundary);

    let mut sections = body.split(&boundary_prefix);

    // La première section est vide (avant le premier délimiteur)
    sections.next();

    for section in sections {
        if section.trim().is_empty() {
            continue;
        }

        let part = section.split("\r\n\r\n").collect::<Vec<&str>>();
        let header_section = part[0].trim();
        let body_section = part[1].trim_end_matches(&boundary_suffix).trim();

        if let Some(header) = header_section.lines().next() {
            let mut headers = header.split(';');
            let content_disposition = headers.next().unwrap_or("");
            let mut disposition_parts = content_disposition.split(";");
            let disposition_info = disposition_parts.next().unwrap_or("").trim();

            if disposition_info.starts_with("name=") {
                let name = disposition_info[5..].trim_matches('"').to_string();
                if let Some(filename_part) =
                    disposition_parts.find(|part| part.trim().starts_with("filename="))
                {
                    let filename = filename_part
                        .trim_start_matches("filename=")
                        .trim_matches('"')
                        .to_string();
                    files.insert(name, (filename, body_section.to_string()));
                } else {
                    fields.insert(name, body_section.to_string());
                }
            }
        }
    }

    MultipartFormData { fields, files }
}
