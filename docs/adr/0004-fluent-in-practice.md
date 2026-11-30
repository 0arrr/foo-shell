# 0004 — Fluent en la práctica: lo que encontró el spike de idiomas

- Estado: aceptada
- Fecha: 2026-11-30
- Completa: [ADR 0002](0002-i18n.md)

## Contexto

El ADR 0002 eligió Fluent para Rust y QML, con un paso que compila los catálogos a JS para la UI, y dejó «a validar en la fase 0» si eso andaba. Este ADR cuenta qué se armó y qué se encontró.

## Decisión

- **Crate `foo-i18n`.** Lee `i18n/<locale>/*.ftl` con `fluent-bundle` y los mete en el binario al compilar (`build.rs`), así `foo`, `food` y `fooos` no dependen de archivos aparte. API: `t!("id", nombre = valor)`, `set_language(...)` (global, lo llama cada binario al arrancar y `food` al recargar la config), `Localizer` para usar un idioma sin tocar el global, `resolve`, `languages()`.
- **Ids con guiones, no con puntos.** Fluent no acepta `.` en los ids (son para atributos), así que los ids son `power-menu-title`, no `power-menu.title`. El ADR 0002 decía puntos; manda este.
- **Un archivo por área** (`shell.ftl`, `settings.ftl`, `cli.ftl`, `installer.ftl`, `core.ftl`, `system.ftl`, `apps.ftl`, `food.ftl`, `foodies.ftl`, `common.ftl`), no uno solo: deja trabajar en paralelo y ubica cada id. Un id no puede estar en dos archivos.
- **La UI:** `foo-i18n` compila los catálogos a `shell/i18n/catalogs.js` (cada mensaje es una función de JS, con plurales, variantes, términos y `NUMBER()`). El archivo **está en el repo** y una prueba exige que esté al día (`tools/i18n-export.sh`): así la UI corre desde el repo sin pasos de compilación. Lo que el generador no sabe traducir (atributos, otras funciones) es un error, no un texto distinto.
- **Las reglas de plural en JS** van a mano en `plural.rs` (el motor de QML no tiene `Intl.PluralRules`): hoy `en`, `es`, `ru`, `pl` y `ar`. Sumar un idioma exige su regla (hay una prueba).
- **Textos que cambian solos de idioma:** lo que manda `food` a la UI son datos (estado, `activity: { kind, target }`), no frases; la UI los traduce. Así un cambio de idioma en vivo cambia todo sin esperar al daemon.
- **Sin aislamiento bidi** (`set_use_isolating(false)`): los caracteres invisibles U+2068/2069 alrededor de cada argumento ensucian la salida de la terminal. Si con un idioma de derecha a izquierda hiciera falta, se activa solo para la UI.
- **`hotkey-overlay-title` de niri** queda en inglés: la lista de atajos de niri no se traduce y la config es un archivo estático (ver ADR 0005).

- **Las traducciones al inglés las hizo un modelo** (al pasar a ids los textos de Fu): se tomó `shell/i18n/en.js` de Fu donde había, y el resto (CLI, `fooos`, errores de los crates, avisos de `food`, foodies) se tradujo de cero. Hay que revisarlas con alguien que hable inglés; el español es el texto original.

## Consecuencias

- Cada texto nuevo es un id en dos catálogos y, si es de la UI, regenerar `catalogs.js`. Las pruebas lo hacen difícil de olvidar.
- `t!` con la llamada partida por rustfmt se detecta igual (el escáner acepta el id en la línea siguiente).
- En las pruebas de cada crate, el idioma global es `es` y no se cambia: el inglés se prueba con `Localizer::new("en")`.

## Cómo se probó

- `cargo test -p foo-i18n`: catálogos sin errores ni ids repetidos, `es` = `en`, resolución del idioma (`auto`, variantes regionales, `C`), caída a `en` y al id, plurales de ruso, polaco y árabe con catálogos de prueba, pseudo-idioma `en-XA` (≥ 30 % más largo y entre `⟦ ⟧`), cambio de idioma en ejecución.
- **Paridad Rust = QML:** la prueba corre el módulo generado en `qml6` (offscreen) y compara cada mensaje de cada idioma con 21 juegos de argumentos (números de 0 a 111, decimales y textos). Coinciden todos, salvo lo de abajo.
- **Encontrado:** `intl_pluralrules` 7 (la que usa `fluent-bundle`) calcula mal el plural del árabe para 100 o más: mira la parte entera en vez de `n % 100` para `few` y `many` (103 da `other`, CLDR dice `few`). El JS sigue a CLDR. Una prueba deja registrado el error; el árabe no viene con foo todavía.
- La UI de los foodies, en español, inglés y `en-XA`, con capturas offscreen (`tools/foodie-capture.sh`).

**No se probó:** la UI espejada con un idioma de derecha a izquierda de verdad (no hay catálogo `ar`); fuentes de respaldo para CJK y árabe; el cambio de idioma en vivo dentro de Quickshell en una sesión real (solo offscreen con `qml6`).
