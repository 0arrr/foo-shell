---
name: foo-i18n
description: Idiomas de foo Shell - sumar un idioma nuevo, agregar, cambiar o renombrar textos de la interfaz (UI, globos de los foodies, CLI, notificaciones, instalador fooos), traducir lo que falta, pasar a ids los textos sueltos, plurales, fechas, escritura de derecha a izquierda y el pseudo-idioma de prueba. Usala cada vez que un cambio agrega o toca un texto que ve la persona, o cuando se pide otro idioma.
---

# Idiomas en foo

Decisión completa: [ADR 0002](../../../docs/adr/0002-i18n.md) y lo que encontró el spike en [ADR 0004](../../../docs/adr/0004-fluent-in-practice.md). Resumen: en el código solo hay **ids en inglés**; los textos viven en catálogos **Fluent** (`i18n/<locale>/<área>.ftl`); `es` y `en` siempre completos; `--json` nunca se traduce.

## Dónde va cada texto

| Archivo (`i18n/es/` e `i18n/en/`) | Prefijo del id | Quién lo usa |
|---|---|---|
| `common.ftl` | `common-`, `language-name`, `-brand` | Todos |
| `shell.ftl` | `bar-`, `launcher-`, `power-`, `osd-`, `notifications-`, `welcome-`, `wallpaper-`, `tray-`, `polkit-`… | La UI (`shell/`), menos Ajustes |
| `settings.ftl` | `settings-` | La ventana de Ajustes y su búsqueda |
| `foodies.ftl` | `foodie-` | Los foodies (UI y `foo agent`) |
| `cli.ftl` | `cli-` | `foo` (crate `foo-cli`) |
| `food.ftl` | `food-` | Los avisos del daemon (`food`) |
| `system.ftl` | `system-` | `foo-system` |
| `apps.ftl` | `apps-` | `foo-apps` |
| `core.ftl` | `config-`, `agent-`, `compositor-`, `notify-` | `foo-config`, `foo-agent`, `foo-compositor`, `foo-notify` |
| `installer.ftl` | `installer-` | `fooos` |

Un mismo id no puede estar en dos archivos (hay una prueba).

## Agregar o cambiar un texto

1. **Id:** `<área>-<pantalla>-<qué>`, en inglés, minúsculas y **guiones** (Fluent no acepta puntos): `power-menu-confirm-title`, `foodie-state-waiting`. Primero buscá si ya hay uno que diga lo mismo **en el mismo contexto**; si el contexto es otro, va otro id («Cerrar» una ventana no es «Cerrar sesión»).
2. **Catálogo `es`** (el texto del autor, rioplatense) y **catálogo `en`**, los dos en el mismo cambio, en el mismo orden.
3. **Frases enteras**, nunca pedazos pegados. Lo variable va como argumento en `snake_case` (`{ $file_name }`) y los plurales con variantes:

   ```ftl
   foodie-bar-working = { $count ->
       [one] 1 trabajando
      *[other] { $count } trabajando
   }
   ```

4. **En el código:**
   - Rust: `t!("cli-theme-applied", name = theme)` (crate `foo-i18n`; el binario llama `foo_i18n::set_language(config.language.as_str())` al arrancar).
   - QML: `Tr.t("bar-clock-tooltip", { date: d })`. Un id armado en tiempo de ejecución (`Tr.t("foodie-state-" + state)`) obliga a marcar cada mensaje posible con `# @dynamic` en el catálogo.
5. **Después de tocar un `.ftl`:** `tools/i18n-export.sh` (regenera `shell/i18n/catalogs.js`).
6. **Fechas y números:** con el idioma elegido (`Tr.locale` en QML, `NUMBER()` en Fluent), nunca armados a mano.
7. Si **cambia el significado** de un texto, cambiá el id: así los demás idiomas quedan marcados como faltantes.

## Pruebas que tocan textos

En cada crate, las pruebas que miran un texto fijan el español al empezar (`foo_i18n::set_language("es")`). Es global al proceso de pruebas del crate: **en las pruebas solo se fija `es`**. Para mirar el inglés, `foo_i18n::Localizer::new("en").format(…)`, que no toca nada global.

## Sumar un idioma

1. `i18n/<locale>/` (BCP 47: `pt-BR`, `de`, `ar`) con los mismos archivos; empezá copiando `en`. Lo que no se traduzca cae a `en`.
2. Su `language-name` en su propio idioma («Português (Brasil)»): el selector de Ajustes lo toma de ahí.
3. Su regla de plural en JS en `crates/foo-i18n/src/plural.rs` (la prueba `every_locale_has_a_js_plural_rule` la pide y la de paridad la compara con Rust).
4. **Derecha a izquierda** (`ar`, `he`, `fa`…): ya se espeja solo (`Tr.rtl` + `LayoutMirroring`); mirá las capturas.
5. **Tipografía:** que la fuente de respaldo cubra el alfabeto (`fc-list :lang=<código>`).
6. Capturas con el idioma nuevo → subagente **`foo-screenshots`**.
7. Una traducción hecha por un modelo **se dice como tal** en el ADR (no en el commit, que no menciona agentes de IA), para que alguien que hable el idioma la revise.

## Pasar textos sueltos a ids

Si encontrás un texto escrito directo, como `Tr.t("texto en español", arg1…)` o en `shell/i18n/en.js`, por cada uno: id nuevo, el texto en `es`, la traducción de `en.js` en `en`, y en el QML `Tr.t("<id>", { nombre: valor })`. Los `%1` pasan a argumentos con nombre (`{ $minutes }`). Lo mismo con los textos fijos del Rust (`format!("…")` → `t!("id", …)`).

## Comprobar

`cargo test -p foo-i18n` corre todo:
- los catálogos se leen sin errores y sin ids repetidos; `es` y `en` tienen los mismos mensajes;
- el código usa solo ids que existen, y todo mensaje se usa en algún lado;
- ningún texto suelto en el QML (`text: "…"`) ni texto en español en el Rust fuera de los catálogos (lo que va a propósito lleva `// i18n: no`);
- `shell/i18n/catalogs.js` está al día, y el JS da **lo mismo que Rust** en cada mensaje (corre en `qml6`).

Herramientas: `cargo run -p foo-i18n -- missing` (lo que falta en cada idioma) y `… -- show es <id> count=3`.

**Pseudo-idioma `en-XA`** (`foo config set language en-XA`): textos ~40 % más largos y entre `⟦ ⟧`. Lo que se corta o aparece sin corchetes es un error.

## Reglas

- `--json`, los ids, los estados, los nombres de archivo y las claves de configuración **no se traducen**.
- Ningún texto para personas en el código: si lo ves, pasalo a un id.
- Las skills y la documentación para quien desarrolla siguen en español.
