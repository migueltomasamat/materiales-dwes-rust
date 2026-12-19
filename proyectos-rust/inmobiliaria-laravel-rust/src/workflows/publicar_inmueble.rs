use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

#[derive(Queueable)]
pub struct PublicarInmueble {
    pub inmueble_id: i64,
    pub referencia_catastral: String,
}

/// Workflow duradero (UD9): cada operación con E/S vive dentro de `run.step(...)`.
#[workflow]
impl PublicarInmueble {
    async fn handle(self, run: &Run) -> laravel::Result<String> {
        let verificado = run
            .step("validar_referencia", async {
                Ok::<bool, laravel::Error>(self.referencia_catastral.len() == 20)
            })
            .await?;

        if !verificado {
            return Ok("rechazado".to_string());
        }

        let estado = run
            .step("publicar_en_portal", async {
                tracing::info!(inmueble_id = self.inmueble_id, "Inmueble publicado en portales");
                Ok::<String, laravel::Error>("publicado".to_string())
            })
            .await?;

        Ok(estado)
    }
}
