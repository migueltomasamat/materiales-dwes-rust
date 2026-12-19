---
hide:
  - navigation
---

# Pruebas objetivas

## Descripción

Exámenes individuales de evaluación destinados a comprobar de forma objetiva la adquisición de los conocimientos teóricos y prácticos correspondientes a los criterios de evaluación del módulo.

## Diseño adaptado a Rust en el aula

Para evitar que un único error de tipos o del *borrow checker* en un apartado impida evaluar el resto del examen, todas las pruebas prácticas presenciales en Rust siguen tres garantías:

1. **Repositorio esqueleto precompilado:** el alumnado parte siempre de un proyecto que **ya compila** y tiene el `Cargo.lock` bloqueado (con caché local preparada para trabajar con `cargo test --offline`).
2. **Ejercicios en módulos y tests independientes:** cada ejercicio cuenta con su propio módulo o prueba (`cargo test --test ej01`), permitiendo compilar y verificar apartados por separado.
3. **Política progresiva de `clippy`:** en UD2–UD4 se evalúa corrección y formato (`cargo fmt`) sin penalizar avisos de `clippy` ni el uso de `.clone()`; a partir de UD5 y UD7–UD9 se exige `cargo clippy --all-targets -- -D warnings` limpio.

---

[:lucide-arrow-left: Volver a la guía didáctica](../index.md#instrumentos-de-evaluacion)
