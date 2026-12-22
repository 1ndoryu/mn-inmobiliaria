# Roadmap — MN-Inmobiliaria

**Contexto.** App de gestión inmobiliaria: backend Rust (`src/`), frontend (`frontend/`) y gateway de WhatsApp (`gateway/`). Se edita en el portátil y se compila, prueba y ejecuta en el VPS 89 (modo `build` por defecto: el backend sirve el front compilado en `:3110`); producción en el VPS 66 vía Coolify con el modo builder de `coolify-manager-rs`. Dev público: `mn-dev.wandori.us` (Cloudflare Access). Stack y comandos: `README.md`. Cada ítem enlaza su plan en su entrada; detalle íntegro del roadmap anterior: `Agente/planes/completados/roadmap-detalle-2026-10-12.md`; cierres por fecha: `Agente/completados/tareas-YYYY-MM-DD.md`.

## Siguiente bloque

- [ ] `MN-CI-1` — **Piloto Pista 2 (`Sengi Basic` → `GHCR` → `coolify-manager --image`).** Workflow
  `.github/workflows/build-image.yml`, `.dockerignore` y caché BuildKit en `Dockerfile.rust`
  para compilar en `sengi-basic-4-ubuntu-2404`, publicar en `ghcr.io/1ndoryu/mn-inmobiliaria`
  y desplegar sin compilar en la 66. Hecho cuando `inmobiliaria` corra la imagen GHCR con
  `coolify-manager health` verde y tiempos registrados en `sentinela`.

## Pendientes

- [ ] `GW-16` — **Desplegar en prod la forma nueva de los borradores.** En `main` y en la 89: el
  sujeto con artículo («La casa en Las Orquídeas») en los disponibles, cerrando con el enlace de
  WhatsApp y sin invitación (GW-19); el aviso corto de GW-23 («… este inmueble no está
  disponible para verse», sin teléfono y con variación pequeña: adverbio, frase de opciones y
  saludo); el espejo de `marketplace_id` tomado de la cuenta principal (GW-17); y la
  forma `Variantes` de GW-22 (sin nombres, con la pregunta del monto y el teléfono variable).
  Hecho cuando prod tenga esa imagen, un borrador real de un vendido salga en la forma de GW-23,
  un disponible salga en la forma de GW-22 y el panel de sync no ofrezca reemplazar ningún
  vínculo bueno.
- [ ] `30AA-18` — **Publicar la v0 (fotos originales) en las 26 fichas.** El export ya la
  sirve (grupo 0 con las 314 originales y su texto propio, distinto del de la v1, generado el
  2026-11-18) y el modal tiene su pestaña «Originales». Hecho cuando las 26 estén publicadas en
  Marketplace con su `marketplace_id` pegado (hoy `faltan_avisos` las da todas por pendientes) y
  el escritorio las deje en `version 0/publicados`.
- [ ] `30AA-20` — **La sesión de Gemini se renueva con la cookie que falta (`__Secure-OSID`).** Con
  solo `__Secure-1PSID`+`__Secure-1PSIDTS` Google sirve la página de invitado y `batchexecute`
  devuelve 400, así que el pase de variantes nunca se autorrepara y pide pasos a mano. Hecho cuando
  `renovar-cookies.mjs` extraiga y **valide** la `__Secure-OSID` (host-only de
  `gemini.google.com`), el worker la pase al cliente, y el pase completo (`pase.py`) renueve solo,
  genere una foto y cierre sin instrucciones para ella.
- [ ] `30AA-16` — **Lote continuo de variantes hasta la v5 en todos los inmuebles.** Pase cada dos
  horas (`pase.py`, tarea programada `variantes-mn-cada-2h`) que renueva cookies de Gemini si
  hacen falta y genera solo las variantes que faltan, con el tope de 140/día. Hecho cuando los 26
  inmuebles tengan sus 314 fotos en v2, v3, v4 y v5 (993 pendientes al 2026-11-18), cada versión
  con su propio texto generado (`textos` del pase, 30AA-17), el manifiesto lo refleje por versión
  y la tarea programada se pueda retirar.
- [ ] `30AA-11` — **Cerrar Lechera y la v2 de los 4 inmuebles pequeños.** Hecho cuando
  `apartamento-amoblado-en-villa-sol-suites-lechera` (5/19), Villa Tocoma, Vista Hermosa, Coronado
  Plaza piso 4 y Las Peoñas estén con su v2 completa, medida con `medir.py`, con el texto de cada
  v2 generado (`POST /versiones` + `estado: lista`) y subido a la carpeta `Downloads\MN Inmobiliaria`
  por el exe.
- [ ] `30AA-5` — **Pestaña propia por versión en el modal de inmueble.** Hoy todas las pestañas
  v2+ comparten `PestanaFotos`: cambiar de pestaña no cambia lo que ya se generó y no hay forma de
  decir «esta foto tiene v2 y v3» desde la UI del modal. Hecho cuando cada versión tenga su propio
  estado y el botón de generar sepa a cuál escribe.
- [ ] `30AA-3` — **Extender `push` a versiones y variantes.** Hecho cuando `inmueble.mjs push --slug`
  suba la v2 (`inmueble_versiones`) y sus `fotos_variantes` a prod con el mismo `orden` de su
  original, `--dry-run` informe el diff de ambas y `verificar` las compare por sha256. Antes hay
  que desplegar la 30AA-1 (hoy prod da 404 en `/versiones` y `/configuracion/versiones`).
- [ ] `GW-21` — **Dejar `clippy --all-targets -D warnings` limpio en el crate.** El clippy de la
  89 es más nuevo que el último paso por el crate y da 37 errores en 34 sitios (35 únicos) que
  hoy no bloquean el gate porque son de archivos que nadie tocó: `config/ia.rs`,
  `services/sync/*`, `models/*`, `services/exportacion/mod.rs`, `handlers/whatsapp.rs`,
  `tope_uso.rs`, `versiones/comparacion.rs`, `marketplace/{compartida,hilo/cache,vuelo}.rs`,
  `handlers/marketplace/perfil.rs` y `handlers/ia/ia_borrador.rs`. Son lints de estilo
  (`doc_markdown`, `duration_suboptimal_units`, `explicit_iter_loop`, `cast_possible_truncation`,
  `must_use_candidate`…), no defectos. Hecho cuando la lista quede vacía y el gate pueda correr
  clippy como etapa.

- [ ] `16CA-1` — **Bajar a cero los 380 hallazgos de `sentinela check --all`.** Plan: `../Agente/planes/plan-hallazgos-productos-2026-12-16.md` (ola 5). Bloques en orden: seguridad (54), async/red/BD (109), estructura (144), CSS (49), front (22). Hecho cuando `sentinela check --all` da 0, la compilación o el type-check pasan y las pruebas de lo tocado están en verde. · prioridad: media · urgencia: normal

## Bloqueos

- Ninguno.

## Planes activos

- `../Agente/planes/plan-hallazgos-productos-2026-12-16.md` — `16CA-1` — bajar a cero los hallazgos del gate; ola 5.
