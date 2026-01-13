use base64::{engine::general_purpose, Engine as _};

/// Cifra un texto usando XOR con la contraseña maestra
pub fn encrypt_data(master: &str, plaintext: &str) -> String {
    let master_bytes = master.as_bytes();
    let ciphertext: Vec<u8> = plaintext
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ master_bytes[i % master_bytes.len()])
        .collect();
    general_purpose::STANDARD.encode(&ciphertext)
}

/// Descifra un texto cifrado con XOR
pub fn decrypt_data(master: &str, ciphertext_b64: &str) -> Option<String> {
    let data = general_purpose::STANDARD.decode(ciphertext_b64).ok()?;
    let master_bytes = master.as_bytes();
    let plaintext: Vec<u8> = data
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ master_bytes[i % master_bytes.len()])
        .collect();
    String::from_utf8(plaintext).ok()
}

/// Hash simple para la contraseña maestra (SHA256)
use sha2::{Sha256, Digest};
pub fn hash_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    format!("{:x}", hasher.finalize())
}
