use std::collections::HashMap;

pub fn parse_cookies(headers: &HashMap<String, String>) -> HashMap<String, String> {
    let mut cookies = HashMap::new();
    if let Some(cookie_header) = headers.get("Cookie") {
        for cookie in cookie_header.split(';') {
            let parts: Vec<&str> = cookie.split('=').collect();
            if parts.len() == 2 {
                cookies.insert(parts[0].trim().to_string(), parts[1].trim().to_string());
            }
        }
    }
    cookies
}

pub fn set_cookie(name: &str, value: &str, path: &str, max_age: i64) -> String {
    format!(
        "Set-Cookie: {}={}; Path={}; Max-Age={}; HttpOnly",
        name, value, path, max_age
    )
}

