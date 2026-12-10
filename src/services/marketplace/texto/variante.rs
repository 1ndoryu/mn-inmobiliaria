//! [GW-22] Variación controlada del borrador de apertura.
//!
//! Decisión de ella 2026-12-08: Facebook la baneó por mandar el mismo texto
//! en todos los hilos. El borrador deja de nombrar al comprador y al inmueble
//! y cambia SOLO dos piezas: el saludo (cuatro formas, una es ninguna) y la
//! fórmula del teléfono (tres). El resto —precio y pregunta del monto— es
//! fijo.
//!
//! La elección sale de una semilla (el hilo) y es determinista: el cuerpo se
//! guarda en caché por firma y volver a servir el mismo hilo con otra fórmula
//! parecería un error. Dos hashes con sal distinta, así combinaciones como
//! «sin saludo + Te dejo mi número» también salen.

use crate::services::marketplace::sha_hex;

use super::constantes::{AVISO_ADVERBIOS, AVISO_OPCIONES, CONTACTOS_VARIANTE};

/// Saludos posibles; la variante 0 es «sin saludo». La franja de la hora de
/// Venezuela entra en las dos últimas: mandar «buenos días» de noche sería un
/// error visible.
const SALUDOS: usize = 4;

/// Elige un índice estable a partir de la semilla y una sal. Sin azar: el
/// texto que ve la dueña no debe cambiar entre dos lecturas del mismo hilo.
fn indice(semilla: &str, sal: &str, modulo: usize) -> usize {
    let h = sha_hex(&format!("{sal}\n{semilla}"));
    /* Los 8 primeros hex son 32 bits: sobra para repartir 3-4 opciones. El
     * `unwrap_or(0)` evita un pánico por una cadena que nunca es rara. */
    usize::from_str_radix(h.get(..8).unwrap_or("0"), 16).unwrap_or(0) % modulo
}

/// Fórmula del teléfono de este hilo. Siempre lleva el número.
#[must_use]
pub fn contacto_de(semilla: &str) -> &'static str {
    CONTACTOS_VARIANTE[indice(semilla, "contacto", CONTACTOS_VARIANTE.len())]
}

/// [GW-23] Cómo se dice «ahora mismo» en el aviso de no disponible.
#[must_use]
pub fn aviso_adverbio_de(semilla: &str) -> &'static str {
    AVISO_ADVERBIOS[indice(semilla, "aviso-adverbio", AVISO_ADVERBIOS.len())]
}

/// [GW-23] La frase de las alternativas del aviso.
#[must_use]
pub fn aviso_opciones_de(semilla: &str) -> &'static str {
    AVISO_OPCIONES[indice(semilla, "aviso-opciones", AVISO_OPCIONES.len())]
}

/// Prefijo del saludo con su separador final (`"Hola, "`, `"buenos días, "`),
/// `"Hola. "` o vacío. Las franjas de la tarde y la noche sustituyen a
/// «buenos días» cuando toca.
#[must_use]
pub fn saludo_de(semilla: &str, franja: &str) -> String {
    match indice(semilla, "saludo", SALUDOS) {
        0 => String::new(),
        1 => "Hola. ".to_string(),
        2 => format!("{franja}, "),
        _ => format!("Hola, {franja}, "),
    }
}

/// Pega el saludo al cuerpo: en minúscula cuando hay saludo que lo precede y
/// en mayúscula cuando abre el mensaje. El cuerpo se guarda siempre en
/// minúscula (así lo sirven los cuatro saludos sin reescribirlo).
#[must_use]
pub fn con_saludo_variante(cuerpo: &str, semilla: &str, franja: &str) -> String {
    let saludo = saludo_de(semilla, franja);
    let mut chars = cuerpo.chars();
    let Some(primera) = chars.next() else {
        return String::new();
    };
    /* «Hola. » cierra frase, así que lo siguiente va en mayúscula; el resto de
     * saludos llevan coma y piden minúscula. */
    let abre = saludo.is_empty() || saludo.ends_with(". ");
    let inicial = if abre {
        primera.to_uppercase().to_string()
    } else {
        primera.to_lowercase().to_string()
    };
    format!("{saludo}{inicial}{}", chars.as_str())
}

/// Quita un saludo de variante que traiga el cuerpo (una corrección de la
/// dueña o una fila ya guardada). Deja el cuerpo en minúscula, como lo
/// guarda la caché.
#[must_use]
pub fn quitar_saludo_variante(texto: &str) -> String {
    let t = texto.trim_start();
    /* Los saludos más largos primero: «hola, buenos días, » antes que «hola. »,
     * o quedaría «buenos días, …» dentro del cuerpo. */
    let mut candidatos: Vec<String> = vec!["Hola. ".to_string()];
    for franja in ["buenos días", "buenas tardes", "buenas noches"] {
        candidatos.push(format!("Hola, {franja}, "));
        candidatos.push(format!("{franja}, "));
    }
    candidatos.sort_by_key(|c| std::cmp::Reverse(c.chars().count()));
    let doblado = t.to_lowercase();
    for c in &candidatos {
        if doblado.starts_with(&c.to_lowercase()) {
            let resto = t[c.len()..].trim_start();
            return con_inicial_minuscula(resto);
        }
    }
    con_inicial_minuscula(t)
}

/// Primera letra en minúscula; el resto intacto.
fn con_inicial_minuscula(texto: &str) -> String {
    let mut chars = texto.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_lowercase(), chars.as_str()),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_eleccion_es_estable() {
        for hilo in ["comprador|aviso", "otro|aviso", "zule|kama meru"] {
            assert_eq!(contacto_de(hilo), contacto_de(hilo), "{hilo}");
            assert_eq!(saludo_de(hilo, "buenos días"), saludo_de(hilo, "buenos días"));
        }
    }

    #[test]
    fn las_tres_formulas_salen_y_todas_llevan_el_numero() {
        let vistos: std::collections::BTreeSet<&str> =
            (0..200).map(|i| contacto_de(&format!("hilo-{i}"))).collect();
        assert_eq!(vistos.len(), CONTACTOS_VARIANTE.len(), "{vistos:?}");
        for f in vistos {
            assert!(f.contains("04249208855"), "{f}");
            assert!(!f.contains("http"), "{f}");
        }
    }

    #[test]
    fn salen_los_cuatro_saludos_y_la_franja_se_respeta() {
        let vistos: std::collections::BTreeSet<String> = (0..300)
            .map(|i| saludo_de(&format!("hilo-{i}"), "buenas tardes"))
            .collect();
        assert_eq!(vistos.len(), SALUDOS, "{vistos:?}");
        assert!(vistos.contains(""));
        assert!(vistos.contains("Hola. "));
        assert!(vistos.contains("Hola, buenas tardes, "));
        assert!(vistos.contains("buenas tardes, "));
        /* Ninguna otra franja se cuela. */
        assert!(vistos.iter().all(|s| !s.contains("buenos días")));
    }

    #[test]
    fn el_saludo_y_el_cuerpo_casan() {
        /* Con saludo de coma, el cuerpo va en minúscula; si abre, en mayúscula. */
        let con_coma = con_saludo_variante("disponible 86.000$ negociable", "x", "buenos días");
        assert!(con_coma.contains("disponible 86.000$"), "{con_coma}");
        let mut alguno_abre = false;
        for i in 0..300 {
            let t = con_saludo_variante("disponible 86.000$", &format!("h-{i}"), "buenos días");
            if t.starts_with("Disponible") {
                alguno_abre = true;
                assert!(!t.contains(", D"), "{t}");
            }
        }
        assert!(alguno_abre, "algún hilo tiene que abrir sin saludo");
    }

    /* [GW-22] El servido completo (quitar saludo + saludo del hilo) siempre
     * cumple lo que ella pidió: el número, la pregunta del monto y ni un
     * nombre. Y las combinaciones de saludo cubren las cuatro formas. */
    #[test]
    fn el_servido_siempre_lleva_numero_y_pregunta_sin_nombres() {
        use super::super::constantes::PREGUNTA_MONTO;
        use super::super::forma_variante;
        use crate::services::marketplace::PromptSeguro;
        let ficha = PromptSeguro {
            titulo: "Planta baja con patio en Residencias Kama Merú".to_string(),
            precio_publico: "$86.000".to_string(),
            precio_alquiler_publico: None,
            operacion: "venta".to_string(),
            zona: "Puerto Ordaz".to_string(),
            m2: 120.0,
            habitaciones: 3,
            descripcion_corta: "Planta baja".to_string(),
            nombre_corto: "Apart. en Resd. Kama Merú".to_string(),
            inmueble_id: uuid::Uuid::nil(),
            estado: "disponible".to_string(),
        };
        let mut saludos = std::collections::BTreeSet::new();
        for i in 0..300 {
            let semilla = format!("zule|kama meru {i}");
            let cuerpo = forma_variante::cuerpo("", Some(&ficha), &semilla);
            let servido = con_saludo_variante(&quitar_saludo_variante(&cuerpo), &semilla, "buenos días");
            assert!(servido.contains("04249208855"), "{servido}");
            assert!(servido.contains(PREGUNTA_MONTO), "{servido}");
            assert!(servido.contains("86.000$"), "{servido}");
            for prohibido in ["Kama", "Apart.", "Zule", "zule"] {
                assert!(!servido.contains(prohibido), "«{prohibido}» en {servido}");
            }
            /* El teléfono cierra el mensaje, en su propio párrafo. */
            let ultimo = servido.rsplit("\n\n").next().unwrap_or("");
            assert!(ultimo.contains("04249208855"), "{servido}");
            /* La apertura completa (saludo + arranque) es una de ocho: cuatro
             * saludos por dos contactos; ningún otro texto se cuela. */
            saludos.insert(servido.split("86.000$").next().unwrap_or("").to_string());
        }
        /* Cuatro saludos: vacío, «Hola. », «buenos días, » y «Hola, buenos
         * días, », y ni uno más. */
        assert!(
            saludos.contains("Disponible ")
                && saludos.contains("Hola. Disponible ")
                && saludos.contains("buenos días, disponible ")
                && saludos.contains("Hola, buenos días, disponible "),
            "{saludos:?}"
        );
    }

    #[test]
    fn quitar_el_saludo_devuelve_el_cuerpo_y_no_lo_dobla() {
        for i in 0..300 {
            let semilla = format!("h-{i}");
            let servido = con_saludo_variante("disponible 86.000$ negociable", &semilla, "buenas noches");
            assert_eq!(
                quitar_saludo_variante(&servido),
                "disponible 86.000$ negociable",
                "{servido}"
            );
        }
        /* Un cuerpo sin saludo se queda como está (ya en minúscula). */
        assert_eq!(
            quitar_saludo_variante("El inmueble por el momento no está disponible."),
            "el inmueble por el momento no está disponible."
        );
    }
}
