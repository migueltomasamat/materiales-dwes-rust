use netflix_rust::http::{manejar_peticion, parse_request};
use netflix_rust::storage::AlmacenMemoria;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use tracing::info;

fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = TcpListener::bind(&addr)?;
    let almacen = Arc::new(AlmacenMemoria::con_datos_demo());

    info!("Netflix Rust (sin framework) escuchando en http://{addr}");

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let almacen = Arc::clone(&almacen);
        thread::spawn(move || {
            if let Some(req) = parse_request(&mut stream) {
                let res = manejar_peticion(&req, &almacen);
                let _ = res.escribir(&mut stream);
            }
        });
    }

    Ok(())
}
