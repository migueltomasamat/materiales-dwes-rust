use crate::domain::ErrorCatalogo;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand::rngs::OsRng;
use rand::RngCore;

/// Genera un hash seguro Argon2id con sal aleatoria (equivalente a `password_hash()` en PHP).
pub fn hash_password(password_plano: &str) -> Result<String, ErrorCatalogo> {
    if password_plano.len() < 8 {
        return Err(ErrorCatalogo::Validacion(
            "La contraseña debe tener al menos 8 caracteres".into(),
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password_plano.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ErrorCatalogo::Validacion(format!("No se pudo cifrar la contraseña: {e}")))
}

/// Verifica una contraseña en texto plano frente a su hash PHC (equivalente a `password_verify()`).
pub fn verificar_password(password_plano: &str, hash_guardado: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash_guardado) else {
        return false;
    };
    Argon2::default()
        .verify_password(password_plano.as_bytes(), &parsed)
        .is_ok()
}

/// Genera un identificador criptográficamente seguro de sesión (32 bytes = 64 hex chars).
pub fn generar_token_sesion() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Escapa caracteres especiales HTML para prevenir XSS (equivalente a `htmlspecialchars()`).
pub fn escapar_html(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for ch in texto.chars() {
        match ch {
            '&' => salida.push_str("&amp;"),
            '<' => salida.push_str("&lt;"),
            '>' => salida.push_str("&gt;"),
            '"' => salida.push_str("&quot;"),
            '\'' => salida.push_str("&#x27;"),
            otro => salida.push(otro),
        }
    }
    salida
}
