use thiserror::Error;

/// Errores del dominio puro (sin acoplamiento a HTTP ni a la base de datos).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorDominio {
    #[error("la referencia catastral debe tener exactamente 20 caracteres alfanuméricos")]
    ReferenciaCatastralInvalida,
    #[error("el precio del inmueble debe ser mayor que cero")]
    PrecioInvalido,
}

/// Value Object DDD: Referencia Catastral española (20 caracteres alfanuméricos en mayúsculas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaCatastral(String);

impl ReferenciaCatastral {
    pub fn parse(valor: &str) -> Result<Self, ErrorDominio> {
        let normalizada = valor.trim().to_ascii_uppercase();
        if normalizada.len() != 20 || !normalizada.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(ErrorDominio::ReferenciaCatastralInvalida);
        }
        Ok(Self(normalizada))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Calcula el precio por metro cuadrado redondeado al euro.
pub fn precio_por_metro_cuadrado(precio_euros: i64, metros: i32) -> Result<i64, ErrorDominio> {
    if precio_euros <= 0 || metros <= 0 {
        return Err(ErrorDominio::PrecioInvalido);
    }
    Ok(precio_euros / i64::from(metros))
}
