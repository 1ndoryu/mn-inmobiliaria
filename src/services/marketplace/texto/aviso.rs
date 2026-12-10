//! [GW-16] Aviso de un inmueble que ya no está disponible: texto
//! determinista. Salía de `forma.rs`, que llegó al tope de tamaño del gate.

use crate::services::marketplace::PREGUNTA_MONTO;

use super::constantes::AVISO_SIN_VER;
use super::variante::{aviso_adverbio_de, aviso_opciones_de};

/// [GW-23] Borrador de un inmueble que ya no está disponible (sin IA ni
/// caché: el estado cambia y no debe quedar guardado un texto que ofrezca lo
/// que ya no está).
///
/// Decisiones de ella que se conservan: no se nombra el estado («vendido»,
/// «alquilado» y «reservado» dicen lo mismo) ni el inmueble, y no hay enlace
/// ni teléfono: el comprador ya está en el hilo.
///
/// Decisión de ella 2026-12-10: más corto y con variación pequeña (para que
/// Facebook no lo lea como spam). Fijo —«no está disponible para verse» y la
/// pregunta del monto—; variable por hilo, el adverbio y la frase de las
/// opciones. Sin saludo: lo pone `servir_cuerpo`, como en el resto.
#[must_use]
pub fn borrador_no_disponible(semilla: &str) -> String {
    /* Sin coma tras el adverbio: con el saludo delante («Hola, buenas tardes,»)
     * una tercera coma en la misma frase se lee mal. */
    format!(
        "{} {AVISO_SIN_VER}. {}. {PREGUNTA_MONTO}",
        aviso_adverbio_de(semilla),
        aviso_opciones_de(semilla)
    )
}

/// [GW-23] true si la línea es (una forma de) nuestro aviso: el comprador no
/// escribe «no está disponible para verse» y, a la vez, la pregunta del monto.
/// Sin esto, el eco del aviso en el hilo entraría como mensaje del cliente.
#[must_use]
pub fn es_aviso_propio(linea: &str) -> bool {
    linea.contains(AVISO_SIN_VER) && linea.contains(PREGUNTA_MONTO)
}
