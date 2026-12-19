use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Ciudad, Oferta, Perfil, User};

#[model(table = "inmuebles")]
pub struct Inmueble {
    pub id: i64,
    pub user_id: i64,
    pub ciudad_id: i64,
    pub referencia_catastral: String,
    pub titulo: String,
    pub descripcion: Option<String>,
    #[default]
    pub tipo: String,
    #[default]
    pub operacion: String,
    pub precio: i64,
    pub metros_cuadrados: i32,
    #[default]
    pub habitaciones: i32,
    #[default]
    pub disponible: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[belongs_to]
    pub ciudad: BelongsTo<Ciudad>,

    #[has_one]
    pub perfil: HasOne<Option<Perfil>>,

    #[has_many]
    pub ofertas: HasMany<Oferta>,
}

pub struct InmueblePolicy;

#[policy]
impl InmueblePolicy {
    pub fn before(user: &User) -> Option<bool> {
        if user.es_admin() {
            Some(true)
        } else {
            None
        }
    }

    pub fn create(user: &User) -> bool {
        user.role == "agente"
    }

    pub fn update(user: &User, inmueble: &Inmueble) -> bool {
        user.id == inmueble.user_id
    }

    pub fn delete(user: &User, inmueble: &Inmueble) -> bool {
        user.id == inmueble.user_id
    }
}

#[factory(Inmueble)]
pub struct InmuebleFactory;

impl InmuebleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Inmueble> {
        let sufijo = fake.unique().number(100_000..=999_999_u32);
        create!(Inmueble {
            user_id: 1_i64,
            ciudad_id: 1_i64,
            referencia_catastral: format!("9872023VH5797S{sufijo}"),
            titulo: format!("Piso luminoso en {}", fake.city()),
            descripcion: Some("Vivienda exterior recién reformada con terraza.".to_string()),
            tipo: "piso",
            operacion: "venta",
            precio: fake.number(120_000..=480_000_i64),
            metros_cuadrados: fake.number(55..=180_i32),
            habitaciones: fake.number(1..=5_i32),
            disponible: true,
        })
    }
}
