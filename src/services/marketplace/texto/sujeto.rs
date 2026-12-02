//! [GW-16] Cómo se nombra un inmueble dentro de una frase. El `nombre_corto`
//! guardado («Casa en Las Orquídeas», «Apart. en Resd. Kama Merú») es una
//! etiqueta; aquí se convierte en sujeto con artículo y tipo completo. Estaba
//! en `forma.rs`, que llegó al tope de tamaño del gate.

/// [GW-16] El `nombre_corto` guardado como sujeto de una frase: con artículo y
/// el tipo entero («La casa en…», «El apartamento en…»). Sin nombre guardado,
/// «Este inmueble». El `nombre_corto` en sí no se toca: sigue siendo la
/// etiqueta corta de la ficha y del panel.
#[must_use]
pub fn sujeto_inicial(nombre_corto: &str) -> String {
    let n = nombre_corto.trim();
    if n.is_empty() {
        return "Este inmueble".to_string();
    }
    let Some((palabra, femenino, resto)) = partir_nombre(n) else {
        /* Un tipo que no reconocemos se cita tal cual: mejor literal que
         * inventarle un artículo. */
        return n.to_string();
    };
    if palabra == "inmueble" {
        return "Este inmueble".to_string();
    }
    format!("{} {palabra}{resto}", if femenino { "La" } else { "El" })
}

/// [GW-16] El tipo de `nombre_corto` como palabra completa, su género y el
/// resto del nombre («Casa en Las Orquídeas» → (`casa`, true, ` en Las
/// Orquídeas`)). `None` si el tipo no está en el allowlist: se cita literal.
fn partir_nombre(n: &str) -> Option<(&'static str, bool, &str)> {
    /* El tipo va delante de « en »: es lo único que se traduce. El resto (la
     * residencia) se cita tal cual, que es lo que ella reconoce. */
    let (tipo, resto) = match n.find(" en ") {
        Some(i) => (&n[..i], &n[i..]),
        None => (n, ""),
    };
    let (palabra, femenino) = match tipo.trim().trim_end_matches('.').to_lowercase().as_str() {
        "apart" | "apartamento" => ("apartamento", false),
        "casa" => ("casa", true),
        "townhouse" => ("townhouse", false),
        "local" => ("local", false),
        "terreno" => ("terreno", false),
        "inmueble" => ("inmueble", false),
        _ => return None,
    };
    Some((palabra, femenino, resto))
}

/// [GW-16] El mismo sujeto a mitad de frase («para el apartamento en…»): el
/// artículo va en minúscula cuando no abre la oración.
#[must_use]
pub(in crate::services::marketplace) fn sujeto_en_frase(nombre_corto: &str) -> String {
    en_minuscula(sujeto_inicial(nombre_corto))
}

/// [GW-16] La primera letra en minúscula, sin tocar el resto.
fn en_minuscula(s: String) -> String {
    let mut s = s;
    if let Some(p) = s.get(0..1) {
        s.replace_range(0..p.len(), &p.to_lowercase());
    }
    s
}

/// [GW-16] Reescribe el `nombre_corto` que la IA (o una fila de caché ya
/// guardada) usa como sujeto: «Casa en Las Orquídeas sigue disponible…» pasa a
/// «La casa en Las Orquídeas sigue disponible…». [GW-15] El cierre no lo lleva,
/// así que el resto del texto no se toca. Case-sensitive a propósito: el texto
/// ya reescrito lleva el tipo en minúscula y no vuelve a coincidir, de modo que
/// aplicarlo dos veces da lo mismo.
#[must_use]
pub fn normalizar_sujeto(texto: &str, nombre_corto: &str) -> String {
    let n = nombre_corto.trim();
    if n.is_empty() || !texto.contains(n) {
        return texto.to_string();
    }
    let abre = texto.starts_with(n);
    let mut t = texto.replace(n, &sujeto_en_frase(n));
    /* El sujeto que abre la frase lleva el artículo en mayúscula. */
    if abre {
        if let Some(p) = t.get(0..1) {
            t.replace_range(0..p.len(), &p.to_uppercase());
        }
    }
    t
}

/// [GW-16] Cifra publicada sin el `$` ni espacios (`"$86.000"` → `"86.000"`).
#[must_use]
pub(in crate::services::marketplace) fn cifra_sin_simbolo(precio: &str) -> String {
    precio.trim().trim_start_matches('$').trim().to_string()
}
