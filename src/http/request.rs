use std::collections::HashMap;
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub multipart_data: Option<Vec<MultipartPart>>,
    pub is_chunked: bool,
    pub host: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MultipartPart {
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn parse(request: &str) -> Result<HttpRequest, &'static str> {
        // println!("Parsing request: \n{}", request);

        let mut lines = request.lines();
        let request_line = lines.next().ok_or("Request line missing")?;
        // println!("Request line: {}", request_line);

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

        // println!("Headers: {:?}", headers);

        let is_chunked = headers
            .get("Transfer-Encoding")
            .map(|encoding| encoding.to_lowercase().contains("chunked"))
            .unwrap_or(false);

        let body_str = lines.collect::<Vec<&str>>().join("\n");
        let body = if is_chunked {
            Some(Self::parse_chunked_body(&body_str)?)
        } else if body_str.is_empty() {
            None
        } else {
            Some(body_str)
        };

        let mut multipart_data = None;
        if let Some(content_type) = headers.get("Content-Type") {
            // println!("Content-Type: {}", content_type);
            if content_type.starts_with("multipart/form-data") {
                // println!("Multipart form data detected");
                // println!("Raw multipart body:\n{}", body.as_deref().unwrap_or(""));
                multipart_data = Some(Self::parse_multipart(
                    body.as_deref().unwrap_or(""),
                    content_type,
                )?);
                // println!("Multipart data parsed: {:?}", multipart_data);
            }
        }
        let host = headers.get("Host").cloned();
        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
            host,
            multipart_data,
            is_chunked,
        })
    }

    fn parse_chunked_body(body: &str) -> Result<String, &'static str> {
        let mut parsed_body = String::new();
        let mut lines = body.lines();

        while let Some(size_line) = lines.next() {
            let size =
                usize::from_str_radix(size_line.trim(), 16).map_err(|_| "Invalid chunk size")?;

            if size == 0 {
                break;
            }

            for _ in 0..size {
                if let Some(line) = lines.next() {
                    parsed_body.push_str(line);
                    parsed_body.push('\n');
                } else {
                    return Err("Unexpected end of chunked body");
                }
            }

            // Consume the empty line after each chunk
            lines.next();
        }

        Ok(parsed_body)
    }

    fn parse_multipart(body: &str, content_type: &str) -> Result<Vec<MultipartPart>, &'static str> {
        // println!("Parsing multipart body");
        let boundary = content_type
            .split(';')
            .find(|part| part.trim().starts_with("boundary="))
            .ok_or("Boundary not found in Content-Type")?
            .split('=')
            .nth(1)
            .ok_or("Invalid boundary format")?
            .trim_matches(|c| c == '"' || c == '\'')
            .trim();

        // println!("Boundary: {}", boundary);

        let parts: Vec<&str> = body.split(&format!("--{}", boundary)).collect();
        let mut multipart_data = Vec::new();

        for (i, part) in parts.iter().enumerate().skip(1) {
            // println!("Processing part {}", i);
            if part.trim() == "--" {
                break;
            }

            let lines = part.lines();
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

            // println!("Part headers: {:?}", headers);
            // println!("Part body length: {}", body.len());

            multipart_data.push(MultipartPart { headers, body });
        }

        Ok(multipart_data)
    }
}
