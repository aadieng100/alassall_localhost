use std::fs;
use std::path::Path;

pub fn get_error_page(error_code: u16, error_pages_path: &str) -> String {
    let error_page_path = format!("{}/{}.html", error_pages_path, error_code);
    if Path::new(&error_page_path).exists() {
        fs::read_to_string(&error_page_path).unwrap_or_else(|_| {
            format!(
                "<!DOCTYPE html><html><body><h1>Error {}: Page not found</h1></body></html>",
                error_code
            )
        })
    } else {
        format!(
            "<!DOCTYPE html><html><body><h1>Error {}: Page not found</h1></body></html>",
            error_code
        )
    }
}
