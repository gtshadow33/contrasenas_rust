use std::fs;
use std::path::Path;

use crate::secure::encrypt::hash_password;

use serde::{Serialize, Deserialize};

const MASTER_FILE: &str = "master.json";
const DATA_FILE: &str = "passwords.json";

#[derive(Serialize, Deserialize, Clone)]
pub struct PasswordEntry {
    pub service: String,
    pub username: String,
    pub password: String, // cifrada
}

// Contraseña maestra
pub fn verify_or_create_master(input: &str) -> bool {
    if !Path::new(MASTER_FILE).exists() {
        let hash = hash_password(input);
        fs::write(MASTER_FILE, hash).unwrap();
        return true;
    }

    let saved_hash = fs::read_to_string(MASTER_FILE).unwrap();
    hash_password(input) == saved_hash
}

pub fn change_master_password(old: &str, new: &str) -> bool {
    if verify_or_create_master(old) {
        let new_hash = hash_password(new);
        fs::write(MASTER_FILE, new_hash).unwrap();
        true
    } else {
        false
    }
}

// Guardar una contraseña
pub fn save_password(entry: &PasswordEntry) {
    let mut data = load_passwords();
    data.push(entry.clone());
    let json = serde_json::to_string_pretty(&data).unwrap();
    fs::write(DATA_FILE, json).unwrap();
}

// Cargar todas las contraseñas
pub fn load_passwords() -> Vec<PasswordEntry> {
    if !Path::new(DATA_FILE).exists() {
        return Vec::new();
    }
    let content = fs::read_to_string(DATA_FILE).unwrap();
    serde_json::from_str(&content).unwrap_or(Vec::new())
}

// Eliminar contraseña por servicio
pub fn delete_password(service: &str) {
    let mut data = load_passwords();
    data.retain(|x| x.service != service);
    let json = serde_json::to_string_pretty(&data).unwrap();
    fs::write(DATA_FILE, json).unwrap();
}
