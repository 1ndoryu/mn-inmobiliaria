use crate::services::marketplace::{
    FormaBorrador, PromptSeguro, ARRANQUE_CIERRE, CIERRE_BORRADOR, CONTACTO_TEL, CONTACTO_WA,
    CONTACTOS_VARIANTE, FALLBACK_BORRADOR, FORMA_BORRADOR, PREGUNTA_MONTO,
};

use super::sujeto::{cifra_sin_simbolo, normalizar_sujeto, sujeto_en_frase, sujeto_inicial};
use super::variante::contacto_de;

/// [07AA-8] Garantía determinista del formato: si el texto generado no trae
/// el cierre canónico, se agrega. [21AA-2] El cierre es un solo párrafo con
/// teléfono y enlace (`CIERRE_BORRADOR`), así que basta con que aparezca el
/// teléfono: el enlace va dentro. Solo se aplica al borrador de IA, nunca al
/// texto manual de la dueña. [GW-22] En `Variantes` el cierre es solo la
/// fórmula del teléfono del hilo (`semilla`).
#[must_use]
pub fn asegurar_contacto(texto: &str, semilla: &str) -> String {
    asegurar_contacto_con(texto, semilla, FORMA_BORRADOR)
}

/// La misma garantía con la forma explícita: los tests de los moldes clásicos
/// la fijan a `Clasica` sin depender del interruptor global.
pub(in crate::services::marketplace) fn asegurar_contacto_con(
    texto: &str,
    semilla: &str,
    forma: FormaBorrador,
) -> String {
    use std::fmt::Write as _;
    let mut t = texto.trim_end().to_string();
    if !t.contains(CONTACTO_TEL) {
        let cierre = match forma {
            FormaBorrador::Clasica => CIERRE_BORRADOR.to_string(),
            FormaBorrador::Variantes => contacto_de(semilla).to_string(),
        };
        let _ = write!(t, "\n{cierre}");
    }
    t
}

/// [20AA-1] Apertura que impone la ficha: la cifra publicada sin el `$`
/// (`"86.000"`) y el primer párrafo de los dos moldes del prompt, construido
/// aquí. `None` solo cuando no hay precio que decir (un `0` no es un precio).
/// Sin `nombre_corto` se cita «Este inmueble»: antes devolvía `None` y la IA
/// podía dejar la cifra fuera sin que nadie la pusiera (caso Emperatriz).
pub(in crate::services::marketplace) fn apertura_de_ficha(
    ficha: &PromptSeguro,
) -> Option<(Vec<String>, String)> {
    let cifra = cifra_sin_simbolo(&ficha.precio_publico);
    if !cifra.chars().any(|c| c.is_ascii_digit() && c != '0') {
        return None;
    }
    /* [GW-16] Decisión de ella 2026-11-21: el sujeto lleva artículo y el tipo
     * completo («La casa en Las Orquídeas», «El apartamento en Resd. Kama
     * Merú»). «Casa en Las Orquídeas sigue disponible…» suena a ficha. */
    let nombre = sujeto_inicial(&ficha.nombre_corto);
    let nombre = nombre.as_str();
    let operacion = ficha.operacion.trim();
    // [25AA-7] «Ambas» cita las dos cifras: la venta y el canon mensual.
    let alquiler = ficha.precio_alquiler_publico.as_deref().map(cifra_sin_simbolo);
    let (cifras, molde) = match (operacion, alquiler) {
        ("ambas", Some(canon)) => (
            vec![cifra.clone(), canon.clone()],
            format!("{nombre} sigue disponible en {cifra}$ negociable, o en alquiler por {canon}$ al mes."),
        ),
        _ if operacion.eq_ignore_ascii_case("alquiler") => (
            vec![cifra.clone()],
            format!(
                "El canon mensual es de {cifra}$ para {}.",
                sujeto_en_frase(&ficha.nombre_corto)
            ),
        ),
        _ => (
            vec![cifra.clone()],
            format!("{nombre} sigue disponible en {cifra}$ negociable."),
        ),
    };
    Some((cifras, molde))
}

/// [28AA-cache] true si la ficha tiene precio y el texto no trae todas sus
/// cifras: ese borrador no sirve (fallback o cifra ajena) y no debe servirse
/// desde la caché ni como reserva. Sin precio en la ficha nunca es falta.
#[must_use]
pub fn falta_precio(texto: &str, ficha: &PromptSeguro) -> bool {
    apertura_de_ficha(ficha).is_some_and(|(cifras, _)| {
        !cifras.iter().all(|c| texto.contains(c.as_str()))
    })
}

/// Garantía determinista de forma sobre el texto crudo de la IA. `ficha` es la
/// que se le dio al modelo (si la hay): con precio conocido, el primer párrafo
/// lo lleva siempre. [GW-22] En `Variantes` el cuerpo lo escribe Rust entero
/// (`forma_variante`): de la IA solo se reaprovecha un dato concreto.
#[must_use]
pub fn imponer_forma_borrador(ia: &str, ficha: Option<&PromptSeguro>, semilla: &str) -> String {
    imponer_forma_borrador_con(ia, ficha, semilla, FORMA_BORRADOR)
}

/// Igual que `imponer_forma_borrador` con la forma explícita: los tests de los
/// moldes clásicos no dependen del interruptor global.
pub(in crate::services::marketplace) fn imponer_forma_borrador_con(
    ia: &str,
    ficha: Option<&PromptSeguro>,
    semilla: &str,
    forma: FormaBorrador,
) -> String {
    if forma == FormaBorrador::Variantes {
        return super::forma_variante::cuerpo(ia, ficha, semilla);
    }
    let apertura = ficha.and_then(apertura_de_ficha);
    let norm = formatear_parrafos(ia);
    let ps: Vec<String> = norm
        .split("\n\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if ps.is_empty() {
        return borrador_minimo_con(apertura.as_ref().map(|(_, m)| m.as_str()), semilla, forma);
    }
    /* Ancla final: último párrafo con contacto o CTA (lo que la IA haya
     * puesto ahí se descarta igual; el final se reconstruye canónico). */
    let fin = ps
        .iter()
        .rposition(|p| {
            p.contains(CONTACTO_WA) || p.contains(CONTACTO_TEL) || p.contains("qué estás buscando")
        })
        .unwrap_or(ps.len() - 1);
    /* [GW-16] El sujeto lo escribe Rust: aunque el modelo copie `nombre_corto`
     * («Apart. en Resd. Kama Merú»), lo que sale es «El apartamento en Resd.
     * Kama Merú». Se aplica antes de comprobar la cifra, así que da igual si
     * luego se sustituye el párrafo entero por el molde. */
    let p1 = ficha.map_or_else(
        || sanear_p1(&ps[0]),
        |f| normalizar_sujeto(&sanear_p1(&ps[0]), &f.nombre_corto),
    );
    /* [20AA-1] La cifra no se le confía al modelo: el mismo inmueble, con la
     * ficha en `datos` y el mismo hilo, dio el fallback a las 03:42 y el
     * precio correcto a las 11:02 (base de la 89, `mp_respuestas_cache`). Si
     * su primer párrafo no trae el precio publicado (fallback, cifra de otro
     * inmueble o frase sin cifra), lo pone Rust. */
    let p1 = match &apertura {
        Some((cifras, molde)) if !cifras.iter().all(|c| p1.contains(c.as_str())) => molde.clone(),
        _ => p1,
    };
    if !p1_valido(&p1, apertura.is_some()) {
        return borrador_minimo_con(apertura.as_ref().map(|(_, m)| m.as_str()), semilla, forma);
    }
    /* Medios = párrafos entre P1 y el ancla; se conserva como máximo UNA
     * frase que sea dato útil (respuesta a pregunta concreta no cubierta). */
    let mut medio: Option<String> = None;
    for m in ps.iter().skip(1).take(fin.saturating_sub(1)) {
        for f in partir_frases(m) {
            // Una ubicación solo sale completa, con la forma pedida («El inmueble se ubica…»):
            // un trozo suelto («Principal de Villa…») no es un dato útil.
            if es_dato_util(&f)
                && (!f.to_lowercase().contains("ubic") || f.starts_with("El inmueble se ubica"))
            {
                medio = Some(f);
                break;
            }
        }
        if medio.is_some() {
            break;
        }
    }
    /* [21AA-2] Un solo párrafo de apertura: el dato útil (la ubicación) va
     * pegado al molde, como en el mensaje que ella aprobó, y el final es
     * solo `CIERRE_BORRADOR` — sin la invitación «Cuéntame qué estás
     * buscando», que ella quitó el 2026-10-21. */
    let apertura = match medio {
        Some(m) => format!("{p1} {m}"),
        None => p1,
    };
    formatear_parrafos(&format!("{apertura}\n\n{CIERRE_BORRADOR}"))
}

/// P1 trae disponibilidad o precio (o el fallback): si la IA alucinó otro
/// texto, se descarta todo y va el mínimo. [20AA-1] Con ficha no vale el
/// fallback: hay precio que decir y el párrafo ya es el molde con la cifra.
pub(in crate::services::marketplace) fn p1_valido(p1: &str, hay_ficha: bool) -> bool {
    if hay_ficha {
        return p1.contains('$');
    }
    p1.contains("disponible") || p1.contains('$') || p1.contains(&FALLBACK_BORRADOR[..10])
}

/// Sanea el primer párrafo a nivel frase: fuera interrogativas (ofertas de
/// fotos / preguntas pegadas) y frases de relleno que no aporten el dato
/// central (el cual trae `$`, «disponible» o el fallback y por eso sobrevive).
pub(in crate::services::marketplace) fn sanear_p1(p1: &str) -> String {
    let frases: Vec<String> = partir_frases(p1)
        .into_iter()
        .filter(|f| {
            /* [GW-15] Las frases con enlace se descartan: el cierre ya no lo
             * lleva y antes se conservaban a propósito, porque el enlace era
             * parte del final canónico. */
            !f.contains("wa.me")
                && !f.contains('?')
                && !f.contains('¿')
                && (!es_relleno(f)
                    || f.contains('$')
                    || f.contains("disponible")
                    || f.contains(&FALLBACK_BORRADOR[..10]))
        })
        .collect();
    let unido = frases.join(" ");
    unido.chars().take(400).collect()
}

/// Una frase sobrevive en el medio solo si es dato concreto (dígito o
/// sustantivo de ficha), sin preguntas, sin contacto y sin relleno.
pub(in crate::services::marketplace) fn es_dato_util(frase: &str) -> bool {
    let t = frase.trim();
    (3..=140).contains(&t.chars().count())
        && !t.contains('?')
        && !t.contains('¿')
        && !t.contains("wa.me")
        && !t.contains(CONTACTO_TEL)
        && !es_relleno(t)
        && tiene_dato_concreto(t)
}

/// Relleno por intención (actos de habla), no por frases: ofertas, preguntas,
/// reafirmaciones de estado/precio y meta-coordinación. En minúsculas.
pub(in crate::services::marketplace) fn es_relleno(frase: &str) -> bool {
    const RELLENO: &[&str] = &[
        "foto",
        "compart",
        "enví",
        "envi",
        "interesa",
        "dispon",
        "vige",
        "publica",
        "precio",
        "$",
        "mensual",
        "canon",
        "cuesta",
        "vale",
        "estatus",
        "ficha",
        "negociable",
        "visita",
        "coordin",
        "confirm",
        "busca",
        "ayudo",
        "gusto",
        "encanta",
        "oferta",
        "descuento",
        "oportunidad",
        "aprovecha",
        "anímate",
        "animate",
        "escríbeme",
        "escribeme",
        "llámame",
        "llamame",
        "contáctame",
        "contactame",
        "dueña",
        "duena",
    ];
    let min = frase.to_lowercase();
    RELLENO.iter().any(|r| min.contains(r))
}

/// Dato concreto = dígito o sustantivo de ficha (baños, m2, ubicación...).
pub(in crate::services::marketplace) fn tiene_dato_concreto(frase: &str) -> bool {
    const DATOS: &[&str] = &[
        "bañ",
        "habit",
        "dormitorio",
        "m2",
        "m²",
        "metro",
        "terreno",
        "puesto",
        "amobl",
        "ubic",
        "financ",
        "cuota",
        "cocina",
        "estaciona",
        "piscina",
        "pozo",
        "planta",
        "sala",
        "comedor",
        "vista",
        "colegio",
        "centro",
        "cerca",
        "villa",
        "residenc",
    ];
    if frase.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    let min = frase.to_lowercase();
    DATOS.iter().any(|d| min.contains(d))
}

/// Parte en frases por `.`/`?`/`!`/salto; el punto entre dígitos ($43.000)
/// no parte para no romper cifras, ni el de una abreviatura («Av.», «Sr.»):
/// si no, «Se ubica en Av. Principal…» queda en «Se ubica en Av.» y ese
/// trozo pasa como dato útil, cortando la ubicación del borrador.
pub(in crate::services::marketplace) fn partir_frases(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut act = String::new();
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        act.push(c);
        let corta = match c {
            '?' | '!' | '\n' => true,
            '.' => !matches!(it.peek(), Some(n) if n.is_ascii_digit()) && !es_abreviatura(&act),
            _ => false,
        };
        if corta {
            let f = act.trim().to_string();
            if !f.is_empty() {
                out.push(f);
            }
            act.clear();
        }
    }
    let f = act.trim().to_string();
    if !f.is_empty() {
        out.push(f);
    }
    out
}

/// Abreviaturas habituales en direcciones y tratamientos: su punto no cierra
/// frase. En minúsculas.
const ABREVIATURAS: &[&str] = &[
    "av", "avda", "sr", "sra", "dr", "dra", "ing", "lic", "prof", "cra", "nro", "urb", "edif",
    "blvd", "prol", "gral", "sta", "sto",
];

/// `act` termina en «.»: true si la palabra que lo precede es abreviatura.
fn es_abreviatura(act: &str) -> bool {
    let base = act.trim_end_matches('.');
    let palabra = base
        .rsplit(|c: char| !c.is_alphabetic())
        .next()
        .unwrap_or("");
    ABREVIATURAS.contains(&palabra.to_lowercase().as_str())
}

/// Mínimo servible cuando la IA devolvió basura: fallback + contacto + wa.
/// [20AA-1] `apertura` es el molde con la cifra cuando hay ficha: el mínimo
/// nunca cae al fallback si hay precio que dar. [GW-22] En `Variantes` la
/// apertura la compone `forma_variante`; aquí `apertura` llega ya armada.
/// No hay variante pública sin `forma`: sus dos llamadores (`imponer` y
/// `reserva`) pasan la suya, y el interruptor global lo lee `_con` solo si
/// nadie la fija.
fn borrador_minimo_con(
    apertura: Option<&str>,
    semilla: &str,
    forma: FormaBorrador,
) -> String {
    if forma == FormaBorrador::Variantes {
        let primera = format!(
            "{}. {PREGUNTA_MONTO}",
            apertura.unwrap_or(FALLBACK_BORRADOR).trim_end_matches('.')
        );
        return formatear_parrafos(&format!("{primera}\n\n{}", contacto_de(semilla)));
    }
    formatear_parrafos(&format!(
        "{}\n\n{CIERRE_BORRADOR}",
        apertura.unwrap_or(FALLBACK_BORRADOR)
    ))
}

/// [20AA-1] Reserva: la IA no respondió (relay caído o respuesta sin texto, que
/// en la base de la 89 pasa varias veces al día). Pasa por la misma autoridad de
/// forma que el camino feliz: con la ficha en `datos`, un fallo del relay no
/// puede borrar el precio ya conocido — el 2026-10-20 la reserva del hilo de
/// Kama Merú salió con el fallback y sin la cifra, con la ficha emparejada.
#[must_use]
pub fn borrador_de_reserva(ficha: Option<&PromptSeguro>, semilla: &str) -> String {
    borrador_de_reserva_con(ficha, semilla, FORMA_BORRADOR)
}

/// Igual que `borrador_de_reserva` con la forma explícita (tests de la clásica).
pub(in crate::services::marketplace) fn borrador_de_reserva_con(
    ficha: Option<&PromptSeguro>,
    semilla: &str,
    forma: FormaBorrador,
) -> String {
    if forma == FormaBorrador::Variantes {
        return super::forma_variante::cuerpo("", ficha, semilla);
    }
    let apertura = ficha.and_then(apertura_de_ficha);
    borrador_minimo_con(apertura.as_ref().map(|(_, m)| m.as_str()), semilla, forma)
}

/// [28AD-1] true si el estado saca al inmueble del mercado: su borrador no
/// ofrece el inmueble, avisa y propone otro.
#[must_use]
pub fn no_disponible(estado: &str) -> bool {
    matches!(estado.trim(), "reservado" | "vendido" | "alquilado")
}

/// [08AA-11] Párrafos coherentes para el borrador que se copia a
/// `WhatsApp`: la IA a veces devuelve líneas sueltas (venía de pedirle
/// "máximo 6 líneas") o pega el contacto al final de la frase anterior.
/// Reglas deterministas: cada salto simple dentro de un párrafo se vuelve
/// espacio; los bloques se separan con una línea en blanco; la invitación
/// de contacto y el enlace wa.me siempre abren su propio párrafo; los
/// ítems de lista (`1. `, `- `, `• `) quedan en párrafo propio.
#[must_use]
pub fn formatear_parrafos(texto: &str) -> String {
    let plano = texto.replace("\r\n", "\n").replace('\r', "\n");
    /* [21AA-2] Una sola marca: el cierre va en su propio párrafo.
     * [GW-15] La marca es el arranque del cierre, no el cierre entero: así
     * también separa el cierre con enlace que siguen trayendo la caché y los
     * hilos viejos. [GW-22] Las tres fórmulas de teléfono de `Variantes`
     * también abren párrafo propio. */
    let mut con_wa = partir_pegado(&plano, ARRANQUE_CIERRE);
    for contacto in CONTACTOS_VARIANTE {
        con_wa = partir_pegado(&con_wa, contacto);
    }
    let mut parrafos: Vec<String> = Vec::new();
    let mut actual = String::new();
    for linea in con_wa.lines() {
        let l = linea.trim();
        if l.is_empty() {
            vaciar_parrafo(&mut actual, &mut parrafos);
            continue;
        }
        if es_item_lista(l) {
            vaciar_parrafo(&mut actual, &mut parrafos);
            parrafos.push(l.to_string());
            continue;
        }
        if !actual.is_empty() {
            actual.push(' ');
        }
        actual.push_str(l);
    }
    vaciar_parrafo(&mut actual, &mut parrafos);
    parrafos.join("\n\n")
}

/// Vacía el párrafo en curso a la lista (sin el cierre no se puede usar
/// cierre + `push` directo: doble préstamo mutable del acumulador).
pub(in crate::services::marketplace) fn vaciar_parrafo(
    actual: &mut String,
    parrafos: &mut Vec<String>,
) {
    if !actual.trim().is_empty() {
        parrafos.push(actual.trim().to_string());
        actual.clear();
    }
}

/// Corta `marca` a su propia línea cuando viene pegada a texto previo
/// (con espacio simple). Si ya abre línea se deja intacta.
pub(in crate::services::marketplace) fn partir_pegado(texto: &str, marca: &str) -> String {
    let mut fuera = String::with_capacity(texto.len() + 8);
    let mut resto = texto;
    while let Some(pos) = resto.find(marca) {
        let antes = &resto[..pos];
        fuera.push_str(antes);
        if !(antes.is_empty() || antes.ends_with('\n')) {
            fuera.push_str("\n\n");
        }
        fuera.push_str(marca);
        resto = &resto[pos + marca.len()..];
    }
    fuera.push_str(resto);
    fuera
}

/// Ítem de lista al inicio de la línea: `1. `, `2) `, `- ` o `• `.
/// Siempre por `chars` (nunca por bytes: `•` es multibyte).
pub(in crate::services::marketplace) fn es_item_lista(linea: &str) -> bool {
    let mut letras = linea.chars();
    match letras.next() {
        Some('-' | '•') => letras.next() == Some(' '),
        Some(c) if c.is_ascii_digit() => {
            let mut cola = linea.chars();
            cola.next();
            let mut cola = cola.peekable();
            while cola.peek().is_some_and(char::is_ascii_digit) {
                cola.next();
            }
            match cola.next() {
                Some('.' | ')') => matches!(cola.next(), Some(' ') | None),
                _ => false,
            }
        }
        _ => false,
    }
}
