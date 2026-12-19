use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Ciudad;

#[model(table = "provincias")]
pub struct Provincia {
    pub id: i64,
    pub nombre: String,
    pub codigo_ine: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub ciudades: HasMany<Ciudad>,
}

#[factory(Provincia)]
pub struct ProvinciaFactory;

impl ProvinciaFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Provincia> {
        let codigo = format!("{:02}", fake.unique().number(1..=52_u32));
        create!(Provincia {
            nombre: format!("Provincia {}", fake.unique().word()),
            codigo_ine: codigo,
        })
    }
}
