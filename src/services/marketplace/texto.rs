//! [08AA-8] Texto puro del asistente Marketplace (sin HTTP ni BD).
//!
//! Extraído de `marketplace.rs` (límite 700): schema M3 v1
//! (`BorradorRequest` y tipos), validación (`validar_borrador`), limpieza
//! del excerpt (`normalizar_excerpt`), precio del aviso (`precio_del_aviso`)
//! y formato de precio (`precio_publico`). `marketplace.rs` conserva strip de ficha, contacto,
//! párrafos, títulos, caché y tokens, y re-exporta estos nombres para no
//! mover sus usos externos (handlers, utoipa, sombra).

mod aviso;
pub(crate) mod constantes;
mod excerpt;
pub(crate) mod forma;
pub(crate) mod forma_variante;
mod ruido;
mod schema;
mod sujeto;
pub(crate) mod variante;

pub(in crate::services) use excerpt::sin_tilde_min;
pub use excerpt::{normalizar_excerpt, normalizar_excerpt_con_hilo};
/* [GW-16] Nombres y aviso de no disponible, partidos desde `forma.rs`. */
pub use aviso::{
    borrador_no_disponible, es_aviso_propio,
};
pub use sujeto::normalizar_sujeto;
/* Los dos no tienen uso fuera de los tests: `forma.rs` los toma de `sujeto`
 * directamente. Sin `cfg(test)` quedan como import sin uso. */
#[cfg(test)]
pub(in crate::services::marketplace) use sujeto::{sujeto_en_frase, sujeto_inicial};
#[cfg(test)]
pub(in crate::services) use schema::es_hex64;
pub use schema::{
    precio_del_aviso, precio_publico, validar_borrador, BorradorRequest, ExcerptIn, ExtrasIn,
    Largo, Tono,
};
