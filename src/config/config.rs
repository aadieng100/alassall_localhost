use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ServerConfig {
    pub servers: Vec<Server>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Server {
    pub host: String,
    pub ports: Vec<u64>,
    pub default_server_name: String,
    pub root_directory: String,
    pub global_default_files: Vec<String>,
    pub error_pages: std::collections::HashMap<u16, String>,
    pub client_body_size_limit: usize,
    pub routes: Vec<Route>,
    pub ext: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Route {
    pub path: String,
    pub methods: Vec<String>,
    pub root_directory: String,
    pub default_files: Option<Vec<String>>,
    pub cgi: Option<CGI>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CGI {
    pub extension: String,
    pub executable: String,
}

pub fn load_config(filename: &str) -> Result<ServerConfig, Box<dyn std::error::Error>> {
    // println!("OK..................");

    let content = fs::read_to_string(filename)?;
    let config: ServerConfig = serde_yaml::from_str(&content)?;
    // println!("THE CONFIG CONTENT:  {:#?}", config.servers[0]);
    Ok(config)
}

pub fn valable_ext(servers: Vec<Server>, ip_addr: String, file_path: PathBuf) -> bool {
    // let extension = file_path.split('.').last().unwrap_or("");
    let extension = file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

    for s in servers {
        if s.host == ip_addr && s.ext.contains(&format!("{}", extension)) {
            return true;
        }
    }
    false
}
