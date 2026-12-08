//! [GW-22] Cuerpo del borrador en forma `Variantes`: sin nombres, con el
//! precio, la pregunta del monto y una fórmula de teléfono por hilo.
//!
//! Se construye en Rust y no se le confía a la IA el molde: la variación
//! tiene que ser pequeña y previsible (ella: «que no varíe tanto»). De la IA
//! solo se aprovecha, si lo hay, un dato concreto que el comprador haya
//! preguntado (baños, m2), en una frase y en el mismo párrafo.

use crate::services::marketplace::{FALLBACK_BORRADOR, PromptSeguro, PREGUNTA_MONTO};

use super::forma::{es_dato_util, partir_frases};
use super::sujeto::cifra_sin_simbolo;
use super::variante::contacto_de;

/// Apertura con la cifra: «disponible 86.000$ negociable» (o el canon, o las
/// dos operaciones). Sin precio conocido sale el fallback, como en `Clasica`.
#[must_use]
pub fn apertura(ficha: Option<&PromptSeguro>) -> String {
    let Some(f) = ficha else {
        return FALLBACK_BORRADOR.to_string();
    };
    let cifra = cifra_sin_simbolo(&f.precio_publico);
    if !cifra.chars().any(|c| c.is_ascii_digit() && c != '0') {
        return FALLBACK_BORRADOR.to_string();
    }
    let alquiler = f.precio_alquiler_publico.as_deref().map(cifra_sin_simbolo);
    match (f.operacion.trim(), alquiler) {
        ("ambas", Some(canon)) => {
            format!("disponible {cifra}$ negociable, o en alquiler por {canon}$ al mes")
        }
        _ if f.operacion.trim().eq_ignore_ascii_case("alquiler") => {
            format!("en alquiler por {cifra}$ al mes")
        }
        _ => format!("disponible {cifra}$ negociable"),
    }
}

/// El primer dato concreto que traiga la IA (una sola frase): responde a la
/// pregunta del comprador sin alargar el molde.
fn dato_de(ia: &str) -> Option<String> {
    let plano = super::forma::formatear_parrafos(ia);
    for parrafo in plano.split("\n\n") {
        for frase in partir_frases(parrafo) {
            let f = frase.trim();
            /* La ubicación solo entra con su forma completa, igual que en
             * `Clasica`: un trozo suelto («Principal de Villa…») no es dato. */
            if es_dato_util(f) && (!f.to_lowercase().contains("ubic") || f.starts_with("El inmueble se ubica"))
            {
                return Some(f.to_string());
            }
        }
    }
    None
}

/// Cuerpo completo (sin saludo: lo pone `servir_cuerpo`): apertura, el dato si
/// lo hay, la pregunta del monto y, en su párrafo, la fórmula del teléfono.
#[must_use]
pub fn cuerpo(ia: &str, ficha: Option<&PromptSeguro>, semilla: &str) -> String {
    let mut primera = apertura(ficha);
    if let Some(dato) = dato_de(ia) {
        /* El dato cierra su frase con punto; el molde antes no lo lleva. */
        if !primera.trim_end().ends_with('.') {
            primera.push('.');
        }
        primera.push(' ');
        primera.push_str(dato.trim_end_matches('.').trim());
        primera.push('.');
    } else if !primera.trim_end().ends_with('.') {
        primera.push('.');
    }
    primera.push(' ');
    primera.push_str(PREGUNTA_MONTO);
    format!("{primera}\n\n{}", contacto_de(semilla))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kama() -> PromptSeguro {
        PromptSeguro {
            titulo: "Planta baja con patio en Residencias Kama Merú".to_string(),
            precio_publico: "$86.000".to_string(),
            precio_alquiler_publico: None,
            operacion: "venta".to_string(),
            zona: "Puerto Ordaz, Residencias Kama Merú".to_string(),
            m2: 120.0,
            habitaciones: 3,
            descripcion_corta: "Planta baja con patio".to_string(),
            nombre_corto: "Apart. en Resd. Kama Merú".to_string(),
            inmueble_id: uuid::Uuid::nil(),
            estado: "disponible".to_string(),
        }
    }

    #[test]
    fn sin_nombres_y_con_lo_que_ella_pidio() {
        let c = cuerpo("Hola, Fabio, buenas noches, la Casa en Riberas está disponible.", Some(&kama()), "hilo-1");
        assert!(c.contains("86.000$"), "{c}");
        assert!(c.contains(PREGUNTA_MONTO), "{c}");
        assert!(c.contains("04249208855"), "{c}");
        assert!(!c.contains("Kama"), "{c}");
        assert!(!c.contains("Fabio"), "{c}");
        assert!(!c.contains("Apart."), "{c}");
        assert!(!c.contains("http"), "{c}");
        assert_eq!(c.split("\n\n").count(), 2, "{c}");
    }

    #[test]
    fn el_dato_concreto_cabe_en_el_primer_parrafo() {
        let c = cuerpo("Tiene 2 baños y 3 habitaciones.", Some(&kama()), "hilo-1");
        assert!(c.contains("2 baños"), "{c}");
        assert_eq!(c.split("\n\n").count(), 2, "{c}");
    }

    #[test]
    fn canon_y_ambas_tienen_su_molde() {
        let mut f = kama();
        f.operacion = "alquiler".to_string();
        assert!(apertura(Some(&f)).starts_with("en alquiler por 86.000$"), "{}", apertura(Some(&f)));
        f.operacion = "ambas".to_string();
        f.precio_alquiler_publico = Some("2.800".to_string());
        let a = apertura(Some(&f));
        assert!(a.contains("86.000$") && a.contains("alquiler por 2.800$"), "{a}");
    }

    #[test]
    fn sin_precio_sale_el_fallback_con_la_pregunta_y_el_contacto() {
        let mut f = kama();
        f.precio_publico = "$0".to_string();
        let c = cuerpo("", Some(&f), "hilo-1");
        assert!(c.contains(FALLBACK_BORRADOR), "{c}");
        assert!(c.contains(PREGUNTA_MONTO), "{c}");
        assert!(c.contains("04249208855"), "{c}");
    }
}
