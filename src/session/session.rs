use rand::{distributions::Alphanumeric, Rng};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::cookie::{parse_cookies, set_cookie};

type SessionStore = Arc<Mutex<HashMap<String, HashMap<String, String>>>>;

pub fn generate_session_id() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(30)
        .map(char::from)
        .collect()
}

pub fn create_session(store: &SessionStore) -> String {
    let session_id = generate_session_id();
    let mut sessions = store.lock().unwrap();
    sessions.insert(session_id.clone(), HashMap::new());
    session_id
}

pub fn get_session(store: &SessionStore, session_id: &str) -> Option<HashMap<String, String>> {
    let sessions = store.lock().unwrap();
    sessions.get(session_id).cloned()
}

pub fn set_session_data(store: &SessionStore, session_id: &str, key: &str, value: &str) {
    let mut sessions = store.lock().unwrap();
    if let Some(session) = sessions.get_mut(session_id) {
        session.insert(key.to_string(), value.to_string());
    }
}

pub fn handle_request(store: &SessionStore, headers: &HashMap<String, String>) -> String {
    let cookies = parse_cookies(headers);
    let session_id = if let Some(session_id) = cookies.get("session_id") {
        session_id.clone()
    } else {
        let new_session_id = create_session(store);
        new_session_id
    };
    set_cookie("session_id", &session_id, "/", 3600)
}

pub fn handle_authenticated_request(
    store: &SessionStore,
    headers: &HashMap<String, String>,
) -> String {
    let cookies = parse_cookies(headers);
    if let Some(session_id) = cookies.get("session_id") {
        if let Some(session) = get_session(store, session_id) {
            "Authenticated request handled".to_string()
        } else {
            "Invalid session".to_string()
        }
    } else {
        "Unauthenticated request".to_string()
    }
}
