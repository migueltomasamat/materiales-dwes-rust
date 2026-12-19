use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Inmueble;

#[model(table = "perfiles")]
pub struct Perfil {
    pub id: i64,
    pub inmueble_id: i64,
    #[default]
    pub certificado_energetico: String,
    #[default]
    pub orientacion: String,
    #[default]
    pub garaje: bool,
    #[default]
    pub ascensor: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub inmueble: BelongsTo<Inmueble>,
}
