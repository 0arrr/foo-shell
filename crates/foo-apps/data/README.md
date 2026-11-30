# Datos

## `emoji.tsv`

La tabla de emojis del lanzador ([ADR 0012](../../../docs/adr/0012-lanzador-emojis.md)): 1923 emojis, cada uno con su grupo, su nombre en español y en inglés y sus palabras clave. Va incrustada en el binario de `foo-apps`.

**No se edita a mano.** Se genera con `python3 tools/gen_emoji.py` (hace falta red; solo usa la biblioteca estándar de Python) a partir de:

- `emoji-test.txt` de Unicode (qué emojis hay, en qué orden y en qué grupo), y
- las anotaciones de CLDR en español e inglés (nombres y palabras clave).

Se dejan afuera las variantes de tono de piel y los componentes. El encabezado del archivo dice qué versión de Unicode se usó.

Los datos son © Unicode, Inc. y se distribuyen bajo la [licencia de Unicode, v3](https://www.unicode.org/license.txt), cuyo aviso va copiado en el encabezado de `emoji.tsv`. El resto de foo es MIT.
