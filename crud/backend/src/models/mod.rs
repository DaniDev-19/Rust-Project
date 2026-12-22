//! # Modelos (structs de datos)
//!
//! En Rust no hay clases: los datos se modelan con `struct`s y los
//! comportamientos con `impl` o traits. Este archivo (`models/mod.rs`) solo
//! declara los submódulos; cada archivo dentro de `src/models/` contiene los
//! tipos de una entidad.
//!
//! ## Sistema de módulos de Rust
//! Cuando una carpeta contiene submódulos, su archivo de declaración se llama
//! `mod.rs` y vive dentro de la propia carpeta. Aquí `pub mod nota;` hace que
//! el compilador busque `src/models/nota.rs`. De esta forma todo lo
//! relacionado con modelos queda dentro de `models/`.
//!
//! | Archivo                 | Qué contiene                                        |
//! |-------------------------|-----------------------------------------------------|
//! | `models/nota.rs`        | Structs de notas (SQL crudo con sqlx).              |
//! | `models/producto.rs`    | Entidad SeaORM de productos + DTOs de entrada.      |
//! | `models/usuario.rs`     | Usuarios y respuestas de login (nunca el hash).     |
//! | `models/paginacion.rs`  | Parámetros `?limite=&offset=` y sus límites.        |

pub mod nota;
pub mod paginacion;
pub mod producto;
pub mod usuario;
