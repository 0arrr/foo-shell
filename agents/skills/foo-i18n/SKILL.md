---
name: foo-i18n
description: Idiomas de foo Shell - sumar un idioma nuevo, agregar, cambiar o renombrar textos de la interfaz (UI, globos de los foodies, CLI, notificaciones, instalador fooos), traducir lo que falta, pasar a claves los textos de Fu, plurales, fechas, escritura de derecha a izquierda y el pseudo-idioma de prueba. Usala cada vez que un cambio agrega o toca un texto que ve la persona, o cuando se pide otro idioma.
---

# Idiomas en foo

Decisión completa: [ADR 0002](../../../docs/adr/0002-i18n.md). Resumen: en el código solo hay **claves en inglés**; los textos viven en catálogos **Fluent** (`i18n/<locale>/foo.ftl`); `es` y `en` siempre completos; `--json` nunca se traduce.

## Agregar o cambiar un texto

1. **Clave:** `<pantalla-o-módulo>.<qué>`, en inglés, en minúsculas con `-` (`power-menu.confirm.title`, `foodie.state.waiting`). Primero buscá si ya existe una que diga lo mismo **en el mismo contexto**. Si el contexto es otro, va una clave aparte: «Cerrar» en una ventana no es «Cerrar sesión».
2. **Catálogo `es`** (el texto del autor, rioplatense) y **catálogo `en`**, los dos en el mismo cambio.
3. **Frases enteras**, nunca pedazos pegados. Los datos variables van como argumentos (`{ $name }`) y los plurales con variantes:

   ```ftl
   foodie.bar.working = { $count ->
       [one] 1 trabajando
      *[other] { $count } trabajando
   }
   ```

4. **Fechas y números:** se formatean con el idioma elegido (`NUMBER()`, `DATETIME()` o el locale de Qt), nunca a mano.
5. Si **cambia el significado** de un texto, cambiá la clave: así los demás idiomas quedan marcados como faltantes y nadie se queda con una traducción vieja.

## Sumar un idioma

1. `i18n/<locale>/foo.ftl` (BCP 47: `pt-BR`, `de`, `ar`). Empezá copiando `en` y traducí; lo que no se traduzca cae a `en`.
2. Registralo en la lista de idiomas (el núcleo y el selector de Ajustes) con su nombre **en su propio idioma** («Português (Brasil)»).
3. **Derecha a izquierda** (`ar`, `he`, `fa`…): marcá el idioma como RTL y mirá la UI espejada.
4. **Tipografía:** comprobá que la fuente de respaldo cubra el alfabeto (`fc-list :lang=<código>`).
5. Capturas con el idioma nuevo → subagente **`foo-screenshots`**.
6. Una traducción hecha por un modelo **se dice como tal** en el ADR (no en el commit, que no menciona agentes de IA), para que alguien que hable el idioma la revise.

## Portar textos de Fu

Fu usa `Tr.t("texto en español")` y `shell/i18n/en.js`. Por cada uno: clave nueva en inglés, el texto en `es`, la traducción de `en.js` en `en`, y en el QML `Tr.t("<clave>")`. Los `%1` pasan a argumentos con nombre (`{ $minutes }`).

## Comprobar

- La prueba de catálogos: todas las claves que usa el código existen en `es` y en `en`, y no sobran claves sin uso.
- La prueba de textos sueltos: ningún `text: "…"` literal en el QML ni texto para personas en el Rust fuera de los catálogos.
- **Pseudo-idioma `en-XA`** (`foo config set language en-XA`): textos 40 % más largos y entre `⟦ ⟧`. Lo que se corta o aparece sin corchetes es un error.
- Todo eso lo corre **`foo-verifier`**.

## Reglas

- `--json`, los ids, los estados, los nombres de archivo y las claves de configuración **no se traducen**.
- Ningún texto para personas en el código: si lo ves, pasalo a una clave.
- Las skills y la documentación para quien desarrolla siguen en español.
