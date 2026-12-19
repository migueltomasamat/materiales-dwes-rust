use app::domain::{ErrorDominio, ReferenciaCatastral, precio_por_metro_cuadrado};
use app::http::guards::ApiTokens;
use app::jobs::SincronizarCatastro;
use app::models::{Ciudad, Inmueble, Perfil, Provincia, User};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
fn referencia_catastral_y_precio_m2_validan_invariantes() {
    let valid = ReferenciaCatastral::parse("  9872023vh5797s0001wx ");
    assert!(valid.is_ok());
    assert_eq!(valid.unwrap().as_str(), "9872023VH5797S0001WX");

    assert_eq!(
        ReferenciaCatastral::parse("CORTA"),
        Err(ErrorDominio::ReferenciaCatastralInvalida)
    );
    assert_eq!(precio_por_metro_cuadrado(250_000, 100), Ok(2_500));
    assert_eq!(
        precio_por_metro_cuadrado(0, 100),
        Err(ErrorDominio::PrecioInvalido)
    );
}

#[laravel::test]
async fn listar_inmuebles_filtra_y_precarga_relaciones(app: Application) -> laravel::Result<()> {
    let agente = User::factory().create().await?;
    let provincia = Provincia::factory().create().await?;
    let ciudad = create!(Ciudad {
        provincia_id: provincia.id,
        nombre: "Alicante",
        codigo_postal: "03001",
    })
    .await?;

    let piso = create!(Inmueble {
        user_id: agente.id,
        ciudad_id: ciudad.id,
        referencia_catastral: "1111111AB2222C0001DE",
        titulo: "Ático luminoso centro Alicante",
        descripcion: Some("Terraza 40 m2".to_string()),
        tipo: "atico",
        operacion: "venta",
        precio: 240_000_i64,
        metros_cuadrados: 96,
        habitaciones: 3,
    })
    .await?;

    create!(Perfil {
        inmueble_id: piso.id,
        certificado_energetico: "A",
        orientacion: "sureste",
        garaje: true,
        ascensor: true,
    })
    .await?;

    create!(Inmueble {
        user_id: agente.id,
        ciudad_id: ciudad.id,
        referencia_catastral: "2222222AB3333C0002FG",
        titulo: "Estudio alquiler playa",
        tipo: "piso",
        operacion: "alquiler",
        precio: 850_i64,
        metros_cuadrados: 42,
        habitaciones: 1,
    })
    .await?;

    app.get("/api/inmuebles?operacion=venta&precio_max=250000")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.titulo", "Ático luminoso centro Alicante")
        .assert_json_path("0.ciudad.nombre", "Alicante")
        .assert_json_path("0.perfil.certificado_energetico", "A");

    Ok(())
}

#[laravel::test]
async fn crear_inmueble_valida_y_encola_sincronizacion_catastro(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    let agente = User::factory().create().await?;
    let provincia = Provincia::factory().create().await?;
    let ciudad = create!(Ciudad {
        provincia_id: provincia.id,
        nombre: "Elche",
        codigo_postal: "03201",
    })
    .await?;

    // Invitado no autenticado recibe 401
    app.post("/api/inmuebles")
        .json(json!({ "titulo": "Sin sesión" }))
        .await
        .assert_unauthorized();

    // Datos inválidos reciben 422
    app.post("/api/inmuebles")
        .acting_as(&agente)
        .json(json!({
            "ciudad_id": ciudad.id,
            "referencia_catastral": "INVALIDA",
            "titulo": "No",
            "tipo": "castillo",
            "operacion": "permuta",
            "precio": -50,
            "metros_cuadrados": 5,
            "habitaciones": 1
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["referencia_catastral", "titulo", "tipo", "operacion", "precio"]);

    // Alta válida con Bearer token real crea registro y encola SincronizarCatastro
    let mut agente = agente;
    let token_plano = "dawmobiliaria-token-prueba-2026";
    let token_hash = ApiTokens::hash_token(token_plano);
    update!(agente { api_token: Some(token_hash) }).await?;

    app.post("/api/inmuebles")
        .token(token_plano)
        .json(json!({
            "ciudad_id": ciudad.id,
            "referencia_catastral": "9872023vh5797s0001wx",
            "titulo": "Dúplex reformado junto al palmeral",
            "descripcion": "Incluye plaza de garaje",
            "tipo": "piso",
            "operacion": "venta",
            "precio": 195000,
            "metros_cuadrados": 105,
            "habitaciones": 3
        }))
        .await
        .assert_created()
        .assert_json_path("referencia_catastral", "9872023VH5797S0001WX")
        .assert_json_path("user_id", agente.id);

    queue.assert_pushed_where::<SincronizarCatastro>(|job| {
        job.referencia_catastral == "9872023VH5797S0001WX"
    });

    Ok(())
}

#[laravel::test]
async fn policy_impide_borrar_inmueble_ajeno_pero_permite_admin(
    app: Application,
) -> laravel::Result<()> {
    let dueno = User::factory().create().await?;
    let intruso = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let provincia = Provincia::factory().create().await?;
    let ciudad = create!(Ciudad {
        provincia_id: provincia.id,
        nombre: "Valencia",
        codigo_postal: "46001",
    })
    .await?;

    let inmueble = create!(Inmueble {
        user_id: dueno.id,
        ciudad_id: ciudad.id,
        referencia_catastral: "3333333AB4444C0003HI",
        titulo: "Chalet independiente en Rocafort",
        tipo: "chalet",
        operacion: "venta",
        precio: 420_000_i64,
        metros_cuadrados: 210,
        habitaciones: 4,
    })
    .await?;

    // Otro agente recibe 403 Forbidden
    app.delete(format!("/api/inmuebles/{}", inmueble.id))
        .acting_as(&intruso)
        .await
        .assert_forbidden();

    // Un administrador sí puede eliminarlo gracias a InmueblePolicy::before
    app.delete(format!("/api/inmuebles/{}", inmueble.id))
        .acting_as(&admin)
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test]
async fn job_sincronizar_catastro_consume_api_externa_falsa(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake().with(
        "catastro.ejemplo.daw/api/v1/parcelas/*",
        json!({ "verificado": true, "superficie": 105 }),
    );

    app.job(SincronizarCatastro {
        inmueble_id: 1,
        referencia_catastral: "9872023VH5797S0001WX".to_string(),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|req| req.url().contains("9872023VH5797S0001WX"));

    Ok(())
}

#[laravel::test]
async fn endpoint_bi_mercado_calcula_ranking_por_ciudad(app: Application) -> laravel::Result<()> {
    let agente = User::factory().create().await?;
    let alicante_prov = create!(Provincia {
        nombre: "Alicante",
        codigo_ine: "03",
    })
    .await?;
    let madrid_prov = create!(Provincia {
        nombre: "Madrid",
        codigo_ine: "28",
    })
    .await?;

    let alicante = create!(Ciudad {
        provincia_id: alicante_prov.id,
        nombre: "Alicante",
        codigo_postal: "03001",
    })
    .await?;
    let madrid = create!(Ciudad {
        provincia_id: madrid_prov.id,
        nombre: "Madrid",
        codigo_postal: "28001",
    })
    .await?;

    create!(Inmueble {
        user_id: agente.id,
        ciudad_id: alicante.id,
        referencia_catastral: "4444444AB5555C0004JK",
        titulo: "Piso Alicante",
        tipo: "piso",
        operacion: "venta",
        precio: 200_000_i64,
        metros_cuadrados: 100,
        habitaciones: 3,
    })
    .await?;

    create!(Inmueble {
        user_id: agente.id,
        ciudad_id: madrid.id,
        referencia_catastral: "5555555AB6666C0005LM",
        titulo: "Piso Salamanca",
        tipo: "piso",
        operacion: "venta",
        precio: 500_000_i64,
        metros_cuadrados: 100,
        habitaciones: 3,
    })
    .await?;

    app.get("/api/bi/mercado")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.ciudad", "Madrid")
        .assert_json_path("0.ranking_precio", 1)
        .assert_json_path("1.ciudad", "Alicante")
        .assert_json_path("1.ranking_precio", 2);

    Ok(())
}
