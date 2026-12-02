//! [GW-16] Aviso de un inmueble que ya no está disponible: texto
//! determinista. Salía de `forma.rs`, que llegó al tope de tamaño del gate.

use crate::services::marketplace::AVISO_NO_DISPONIBLE;

/// [GW-20] Borrador de un inmueble que ya no está disponible (sin IA ni
/// caché: el estado cambia y no debe quedar guardado un texto que ofrezca lo
/// que ya no está).
///
/// Decisiones de ella que se conservan: no se nombra el estado («vendido»,
/// «alquilado» y «reservado» dicen lo mismo) ni el inmueble pedido, y no hay
/// enlace, porque el comprador ya está en el hilo.
///
/// [GW-20] Decisión de ella 2026-12-02: fuera la alternativa concreta. Antes
/// el aviso buscaba en la BD un parecido del mismo tipo y lo nombraba con su
/// precio; ahora el texto es uno solo, pregunta el monto y ofrece mandar las
/// opciones. Menos datos que envejecen y un solo molde que revisar.
#[must_use]
pub fn borrador_no_disponible() -> String {
    AVISO_NO_DISPONIBLE.to_string()
}
