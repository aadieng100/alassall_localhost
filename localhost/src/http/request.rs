use std::collections::HashMap;

#[derive(Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub multipart_data: Option<Vec<MultipartPart>>,
}

#[derive(Debug)]
pub struct MultipartPart {
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn parse(request: &str) -> Result<HttpRequest, &'static str> {
        println!("Parsing request: \n{}", request);

        let mut lines = request.lines();
        let request_line = lines.next().ok_or("Request line missing")?;
        println!("Request line: {}", request_line);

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

        println!("Headers: {:?}", headers);

        let body_str = lines.collect::<Vec<&str>>().join("\n");
        let mut body = if body_str.is_empty() {
            None
        } else {
            Some(body_str)
        };

        let mut multipart_data = None;
        if let Some(content_type) = headers.get("Content-Type") {
            println!("Content-Type: {}", content_type);
            if content_type.starts_with("multipart/form-data") {
                println!("Multipart form data detected");
                println!("Raw multipart body:\n{}", body.as_deref().unwrap_or(""));
                multipart_data = Some(Self::parse_multipart(
                    body.as_deref().unwrap_or(""),
                    content_type,
                )?);
                println!("Multipart data parsed: {:?}", multipart_data);
                body = None;
            }
        }

        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
            multipart_data,
        })
    }

    fn parse_multipart(body: &str, content_type: &str) -> Result<Vec<MultipartPart>, &'static str> {
        println!("Parsing multipart body");
        let boundary = content_type
            .split(';')
            .find(|part| part.trim().starts_with("boundary="))
            .ok_or("Boundary not found in Content-Type")?
            .split('=')
            .nth(1)
            .ok_or("Invalid boundary format")?
            .trim_matches(|c| c == '"' || c == '\'')
            .trim();

        println!("Boundary: {}", boundary);

        let parts: Vec<&str> = body.split(&format!("--{}", boundary)).collect();
        let mut multipart_data = Vec::new();

        for (i, part) in parts.iter().enumerate().skip(1) {
            println!("Processing part {}", i);
            if part.trim() == "--" {
                break;
            }

            let mut lines = part.lines();
            let mut headers = HashMap::new();
            let mut body = Vec::new();
            let mut reading_body = false;

            // Parse headers
            for line in lines {
                if reading_body {
                    body.extend_from_slice(line.as_bytes());
                    body.push(b'\n');
                } else if line.is_empty() {
                    reading_body = true;
                } else {
                    let mut header_parts = line.splitn(2, ':');
                    if let (Some(key), Some(value)) = (header_parts.next(), header_parts.next()) {
                        headers.insert(key.trim().to_string(), value.trim().to_string());
                    }
                }
            }

            println!("Part headers: {:?}", headers);
            println!("Part body length: {}", body.len());

            multipart_data.push(MultipartPart { headers, body });
        }

        Ok(multipart_data)
    }
}
