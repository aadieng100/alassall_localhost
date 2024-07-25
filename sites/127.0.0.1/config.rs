use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ServerConfig {
    pub servers: Vec<Server>,
    // pub routes: Vec<Ro