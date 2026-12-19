# Guía rápida de asincronía con `async/await` y Tokio

← [Volver a Manuales adicionales](index.md)

## 1. Por qué necesitamos `async/await` en UD6–UD9

En `netflix-rust` (UD2–UD5) cada conexión TCP usa un hilo del sistema operativo (`std::thread::spawn`). En **Laravel for Rust** (UD6–UD9), miles de peticiones concurrentes comparten un pequeño grupo de hilos gestionados por el *runtime* **Tokio** mediante tareas cooperativas ligeras (`Future`).

## 2. Conceptos esenciales (lo que SÍ necesitas en 2.º DAW)

- **`async fn` devuelve un `Future` perezoso:** a diferencia de una `Promise` de JavaScript, llamar a una función `async` en Rust **no ejecuta nada** hasta que aplicas `.await`.
- **Composición con `?`:** `let inmuebles = Inmueble::query().get().await?;` espera el resultado y propaga errores automáticamente.
- **Concurrencia real con `tokio::try_join!`:** permite lanzar dos consultas independientes a la vez y esperar a que ambas terminen.

## 3. Las 3 reglas de oro en handlers `async`

1. **No bloquees el hilo del *runtime*:** nunca uses `std::thread::sleep` ni lectura pesada síncrona dentro de un handler `async`; usa `tokio::time::sleep` o `tokio::task::spawn_blocking`.
2. **No cruces un `.await` manteniendo un `std::sync::MutexGuard` / `RwLockGuard`:** libera el candado antes del `.await` (o usa las primitivas asíncronas de `tokio::sync`).
3. **Datos compartidos `Send`:** Tokio puede reanudar una tarea en otro hilo del *pool*, por lo que los valores vivos a través de un `.await` deben ser seguros entre hilos (`Send`).
