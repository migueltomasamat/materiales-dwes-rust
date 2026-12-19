use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Inmueble, Provincia};

#[model(table = "ciudades")]
pub struct Ciudad {
    pub id: i64,
    pub provincia_id: i64,
    pub nombre: String,
    pub codigo_postal: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub provincia: BelongsTo<Provincia>,

    #[has_many]
    pub inmuebles: HasMany<Inmueble>,
}

#[factory(Ciudad)]
pub struct CiudadFactory;

impl CiudadFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Ciudad> {
        create!(Ciudad {
            provincia_id: 1_i64,
            nombre: fake.city(),
            codigo_postal: format!("{:05}", fake.number(1000..=52999_u32)),
        })
    }
}
