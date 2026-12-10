/// Versión del strip aceptada (`strip_vN` del plan).
/// [08AA-25] v2 suma `operacion` al allowlist: sin ella la IA presentaba
/// los alquileres como ventas (testigo: Townhouse Arivana, hilo cristo).
/// [18AA-5] v3 suma `nombre_corto`: el sujeto de la frase lo monta Rust en
/// vez de la IA, que lo componía con el título entero.
pub const STRIP_VERSION: &str = "v3";
/// Fallback exacto cuando no hay ficha o falla la IA.
/// [09AA-2] Sin «confirmo»: el prompt prohíbe anunciar confirmaciones y el
/// texto anterior («te confirmo precio/entrega») minaba ese veto.
pub const FALLBACK_BORRADOR: &str = "Lo reviso y te escribo el precio por aquí";
/// [07AA-8] Contacto fijo de los borradores (decisión de ella 2026-10-07):
/// la IA no lo inventa, el prompt lo exige literal y `asegurar_contacto`
/// lo agrega si falta. [08AA-14] Sin matriz negativa por decisión de ella
/// 2026-10-08: el texto (propio o de la IA) pasa tal cual.
pub const CONTACTO_TEL: &str = "04249208855";
/// Enlace de `WhatsApp` con el número en formato internacional (sin el `0`
/// inicial). [GW-19] Ella lo devolvió al cierre el 2026-11-28 y pidió
/// verificar que funcionara: responde 200 y abre `whatsapp.com/send` con el
/// número cargado.
pub const CONTACTO_WA: &str = "https://wa.me/584249208855";

/// [21AA-2] Cierre del borrador de un inmueble disponible. [GW-19] Decisión
/// de ella 2026-11-28: vuelve el enlace de `WhatsApp` y sale la invitación
/// final. Teléfono a la vista y el enlace, nada más.
pub const CIERRE_BORRADOR: &str = "Puede llamarnos al 04249208855 para cualquier consulta, o escribirnos al whatsapp: https://wa.me/584249208855";

/// [GW-16] Cierre que se emitió entre el 2026-11-21 y el 2026-11-28, con la
/// invitación pegada al teléfono. Ya no se escribe: sirve para reconocer el
/// eco propio en los hilos y las filas de caché que aún lo traen.
pub const CIERRE_BORRADOR_CON_INVITACION: &str = "Puede llamarnos al 04249208855 para cualquier consulta, o escribirnos al whatsapp. Cuéntenos qué está buscando y con gusto le ayudamos.";

/// [GW-15] Cierre recortado que se emitió entre el 2026-11-21 y el 2026-11-28
/// (sin enlace ni invitación). Ya no se escribe; se reconoce.
pub const CIERRE_BORRADOR_SIN_CTA: &str = "Puede llamarnos al 04249208855 para cualquier consulta, o escribirnos al whatsapp.";

/* [GW-23] Aviso de un inmueble que ya no está disponible. Decisión de ella
 * 2026-12-10: más corto, sin teléfono y con variación pequeña para que no se
 * detecte como spam. Fijo: «no está disponible para verse» y la pregunta del
 * monto. Variable por hilo: el adverbio, la frase de las opciones y el saludo
 * (el de `variante::saludo_de`). */

/// Lo que no cambia del aviso: el comprador no puede ir a verlo.
pub const AVISO_SIN_VER: &str = "este inmueble no está disponible para verse";

/// Cómo se dice que es ahora mismo: dos formas, nada más.
pub const AVISO_ADVERBIOS: [&str; 2] = ["ahorita", "por el momento"];

/// La oferta de alternativas, sin prometer nada concreto.
pub const AVISO_OPCIONES: [&str; 2] = ["Tengo otras opciones", "Hay otras opciones"];

/// [GW-20] El aviso anterior (2026-12-02), de un solo bloque y con teléfono
/// implícito. Ya no se escribe: sirve para reconocer su eco en los hilos y las
/// filas de caché que aún lo traen.
pub const AVISO_NO_DISPONIBLE_ANTERIOR: &str = "El inmueble por el momento no está disponible, pero tenemos más opciones: dime hasta qué monto estás buscando y te las envío por aquí o a tu whatsapp.";

/// [GW-19] Cierre del aviso «no disponible» que se emitió entre el 2026-11-28
/// y el 2026-12-02, cuando el aviso proponía una alternativa concreta. Ya no
/// se escribe: sirve para reconocer el eco propio en los hilos y las filas de
/// caché que aún lo traen.
pub const CIERRE_AVISO_CON_ALTERNATIVA: &str =
    "Si le interesa se la envío por aquí o a su whatsapp, o me comenta hasta qué monto está buscando.";

/// [GW-15] Arranque común de los dos cierres (`CIERRE_BORRADOR` y el que
/// llevaba enlace). Es la marca que separa el cierre en su propio párrafo
/// cuando la IA lo pega a la frase anterior, sin depender de que el texto
/// termine igual que el cierre vigente.
pub const ARRANQUE_CIERRE: &str = "Puede llamarnos al";

/* [GW-22] Wording del borrador de apertura. Decisión de ella 2026-12-08:
 * Facebook la baneó por mensajes idénticos («el mismo texto 40 veces»), así
 * que el borrador deja de nombrar al comprador y al inmueble, siempre pregunta
 * el monto y cambia la fórmula del teléfono. `Clasica` es el wording de
 * GW-19/GW-20 tal cual estaba: cambiar la constante de abajo lo devuelve sin
 * tocar nada más (las llaves de caché llevan la etiqueta, así que el cambio
 * tampoco sirve filas viejas). */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormaBorrador {
    /// Nombre del hilo en el saludo, sujeto con artículo y cierre «Puede
    /// llamarnos al …».
    Clasica,
    /// Sin nombres, pregunta el monto y contacto en tres fórmulas.
    Variantes,
}

impl FormaBorrador {
    /// Etiqueta que entra en las llaves de caché (`clave_cache_hilo` y
    /// `mensaje_clave_de`): cambiar de forma las invalida solo.
    #[must_use]
    pub const fn etiqueta(self) -> &'static str {
        match self {
            Self::Clasica => "clasica",
            Self::Variantes => "variantes",
        }
    }
}

/// Interruptor del wording: `Variantes` (GW-22) o `Clasica` (lo anterior).
pub const FORMA_BORRADOR: FormaBorrador = FormaBorrador::Variantes;

/// [GW-22] La pregunta que lleva SIEMPRE el borrador de apertura: saber el
/// monto del comprador abre la conversación y no repite el mismo párrafo que
/// los otros hilos.
pub const PREGUNTA_MONTO: &str = "¿Hasta qué monto está buscando?";

/// [GW-22] Las tres formas de dar el teléfono. Siempre el número; rota por
/// hilo (`variante::contacto_de`) para no copiar el mismo bloque en todos.
pub const CONTACTOS_VARIANTE: [&str; 3] = [
    "Mi número 04249208855",
    "Te dejo mi número 04249208855",
    "Puede llamar o escribir al whatsapp al 04249208855",
];

/// [09AA-2] Invitación canónica del final; [21AA-2] ya NO se emite (ella la
/// quitó el 2026-10-21: el mensaje va apertura + cierre). Se conserva para
/// reconocer el eco propio y las filas de caché viejas que aún la traen.
pub const CTA_FIJO: &str = "Cuéntame qué estás buscando y con gusto te ayudo.";

/* [09AA-2] La invariante de forma la impone Rust, no el wording: el prompt
 * mismo ORDENABA el relleno (±08AA-36/37/38) y esa orden positiva siempre le
 * ganó al veto. Cualquier párrafo intermedio con pregunta, oferta de fotos o
 * reafirmación se poda (lo hace `imponer_forma_borrador`). No toca texto
 * manual de la dueña ni la rama `reserva`. El `CTA_FIJO` de arriba queda solo
 * como reconocimiento (eco propio y filas de caché viejas). */
