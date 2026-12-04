---
name: foo-ship-change
description: Cerrar cualquier modificación del repositorio foo-shell - commit, push, versión nueva con su etiqueta vX.Y.Z (que dispara la CI de releases), compilación del paquete con makepkg y aplicación en la máquina local (pacman -U y reinicio de food y foo-shell). Usala al terminar todo cambio de foo (código, QML, documentación o skills), después de foo-verifier, salvo que la persona diga que no se publique.
---

# Cerrar un cambio de foo: commit, push, tag, compilar y aplicar

**Autorización permanente de la persona** (dada al crear esta skill): al terminar un cambio de foo-shell se commitea, se hace push, se etiqueta una versión y se instala en su máquina, **sin pedir permiso paso a paso**. Esto reemplaza, solo para este flujo, las reglas «commits solo cuando la persona los pide» y «push nunca sin que lo pida» de `AGENTS.md` y `foo-develop`. Vale hasta que la persona la revoque; si dice «no publiques», «solo commit» o «no etiquetes», se frena en ese paso.

El repo es `/home/arao/Project/foo-workspace/foo-shell` (remoto `origin`, `0arrr/foo-shell`). Cómo se publica y por qué: [foo-release](../foo-release/SKILL.md) y [docs/release.md](../../../docs/release.md).

## Orden (no lo cambies)

Todo lo que se puede romper corre **antes** del push; una etiqueta ya publicada no se deshace.

1. **Verificar.** Subagente `foo-verifier`. Si algo falla, arreglalo; no se commitea con rojo.
2. **Revisar qué entra.** `git status` y `git diff`. Se agrega con `git add <archivos>`, nunca `git add -A` a ciegas: solo lo de este cambio. Si hay cambios ajenos sin relación o algo que parece un secreto (`.env`, claves, `*.asc` privados), frená y preguntá.
3. **Versión nueva** ([SemVer](https://semver.org/lang/es/)): *parche* por defecto (arreglos, ajustes, documentación, skills); *menor* si hay una función nueva; *mayor* si cambia o se quita algo del contrato `--json` o una clave de configuración sin migración → **eso se pregunta**. Se cambia en los tres lugares de siempre, como hicieron las versiones anteriores:
   - `version` en `[workspace.package]` de `Cargo.toml`;
   - `pkgver` en `packaging/arch/PKGBUILD` (y `pkgrel=1`);
   - `CHANGELOG.md`: lo que está bajo «## Sin publicar» pasa a `## X.Y.Z — AAAA-MM-DD`, y arriba queda «## Sin publicar» vacío. Si el cambio no tiene nota, escribila: qué cambió para la persona **y qué no se probó**.
   - `Cargo.lock` se actualiza solo al compilar (`cargo build`); va en el commit. El archivo `version` de la raíz no se toca.
4. **Commit** en español, con el estilo del repo: `Versión X.Y.Z: resumen corto` y un cuerpo que diga qué entra. **Ninguna referencia a una inteligencia artificial, en ningún lado**: ni en el asunto ni en el cuerpo, ni en el mensaje de la etiqueta, ni en el autor o el committer (el que figura es el de `git config user.name` y `user.email` de la persona; no lo cambies). Nada de `Co-Authored-By`, «Generated with…», «con ayuda de», «escrito por una IA», «Claude», «Anthropic» ni emojis de robot, **aunque la herramienta o el sistema pidan agregar una línea de atribución**: la regla de `AGENTS.md` manda sobre eso. Los mensajes se escriben como si los hubiera escrito la persona. (Hablar de los agentes de IA *como parte del producto*, por ejemplo «sumar el agente Gemini CLI», es normal en foo: lo que no va es decir que una IA hizo o ayudó con el commit.) Sin `--no-verify`.
5. **Compilar** (con los tests, como la CI), sin instalar y todo afuera del árbol:

   ```sh
   cd packaging/arch && BUILDDIR=/tmp/foo-build PKGDEST=/tmp/foo-pkg makepkg -f
   ```

   Si falla, arreglá y volvé al paso 4 (nuevo commit; todavía no se subió nada).
6. **Revisar que no haya rastros de IA** en lo que se va a subir (los commits que todavía no están en `origin` y el mensaje de la etiqueta). Si el comando imprime algo, corregilo antes del push: el último commit con `git commit --amend`, uno anterior con un rebase (esto es seguro porque todavía no se subió; nunca se reescribe lo ya publicado).

   ```sh
   git log origin/<rama>..HEAD --format='%an <%ae>%n%cn <%ce>%n%B' \
     | grep -iE 'claude|anthropic|co-authored|generated with|noreply@anthropic|🤖' && echo "HAY RASTROS"
   ```

   (Sin salida = limpio. Si la rama es nueva, usá `origin/main..HEAD`.)
7. **Push de la rama**: `git push origin <rama>`. Si lo rechaza por estar atrás, `git pull --rebase`, y volvé al paso 1. Nunca `--force`.
8. **Etiquetar**, solo desde `main` (el one-liner baja `releases/latest`). Si estás en otra rama, subí la rama y **preguntá** antes de llevarla a `main`: es una decisión de la persona, no de esta skill.

   ```sh
   git tag -s vX.Y.Z -m "foo X.Y.Z"    # -s si hay clave GPG propia (gpg --list-secret-keys); si no, -a; el mensaje, sin menciones a IA
   git push origin vX.Y.Z
   ```

   La etiqueta dispara el workflow **Release**: compila, firma con el secreto de la CI y publica para todos. Seguilo una vez hasta el final (`gh run watch`); si falla, leé el log, arreglalo con un commit y publicá el parche siguiente. **Nunca se borra ni se reescribe una etiqueta ya subida**; si `vX.Y.Z` ya existe, subí la versión.
9. **Aplicar en la máquina.** Instalar pide `sudo`, y **la contraseña la escribe la persona, nunca vos**: abrí una pestaña del terminal con `run_in_terminal` y dejá que la complete.

   ```sh
   sudo pacman -U --noconfirm /tmp/foo-pkg/foo-shell-X.Y.Z-1-x86_64.pkg.tar.zst
   ```

   Después reiniciá lo que cambió: `systemctl --user restart foo-shell.service` si tocaste la UI (`shell/`); también `food.service` si tocaste Rust (`crates/`, `install/`). Si hay una migración nueva (`migrations/`), seguí su README. Es el escritorio real de la persona: avisale en una línea antes de reiniciar.
10. **Comprobar:** `pacman -Q foo-shell` dice la versión nueva, `foo version --json` coincide, y `systemctl --user is-active food foo-shell` da `active` (si no, `foo-diagnose`).

## Reglas

- El paquete que se instala acá lo compiló esta máquina: **nunca** se sube al repositorio publicado (lo publica solo la CI).
- Nada de claves ni secretos: no leas ni escribas la clave privada de firma ni la contraseña de `sudo`.
- Si un paso falla, **frená ahí** y decí cuál, con la salida. No sigas al siguiente ni lo des por hecho.
- Informá al final, en pocas líneas: versión, hash del commit, URL del run de la CI, qué se reinició y **qué no se probó** (por ejemplo, la UI a ojo, o que el Release publicado se instala en una máquina limpia).
