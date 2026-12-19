use laravel::http::client;
use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;

#[derive(Queueable)]
pub struct SincronizarCatastro {
    pub inmueble_id: i64,
    pub referencia_catastral: String,
}

/// Trabajo asíncrono en cola (UD7/UD8): consulta la sede externa del Catastro con timeout.
#[job]
impl SincronizarCatastro {
    pub async fn handle(self) -> laravel::Result<()> {
        let url = format!(
            "https://catastro.ejemplo.daw/api/v1/parcelas/{}",
            self.referencia_catastral
        );

        let respuesta = client::get(&url).timeout(5.seconds()).await?;

        tracing::info!(
            inmueble_id = self.inmueble_id,
            referencia = %self.referencia_catastral,
            status = respuesta.status().as_u16(),
            "Sincronización catastral completada"
        );

        Ok(())
    }
}
