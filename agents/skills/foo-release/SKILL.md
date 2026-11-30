---
name: foo-release
description: Publicar una versión de foo Shell - número de versión, notas, etiqueta vX.Y.Z, los paquetes que arma y firma la CI, el repositorio de pacman [foo] y la verificación de que se instala sin compilar. También para revisar o arreglar el workflow de CI de releases. Usala cuando se pide sacar, preparar o revisar una versión, o cuando una instalación baja algo roto del repositorio.
---

# Publicar una versión de foo

Cómo funciona el repositorio: [ADR 0003](../../../docs/adr/0003-prebuilt-packages.md). La CI compila, firma y publica; **nadie sube paquetes a mano**.

## La primera vez (una sola vez por proyecto)

1. La persona corre `tools/make-signing-key.sh <carpeta fuera del repo>` (vos no: es su clave). Deja la pública en `packaging/keys/foo.asc` y la huella en `install/get.sh`.
2. La persona carga los secretos `FOO_GPG_PRIVATE_KEY` y `FOO_GPG_PASSPHRASE` en GitHub (Settings › Secrets › Actions) y activa GitHub Pages con «GitHub Actions» como fuente.
3. Los workflows: `.github/workflows/release.yml` (etiquetas `v*.*.*`), `ci.yml` (cada push) y `pages.yml` (la página y el one-liner).

Detalle para personas: [docs/release.md](../../../docs/release.md).

## Antes de etiquetar

1. **Todo verde:** subagente **`foo-verifier`** en la rama que se publica.
2. **Instalación real:** subagente **`foo-vm-test`**, apuntando a los paquetes de prueba (abajo), en una VM con Arch limpia y **sin `rust`**.
3. **Versión** ([SemVer](https://semver.org/lang/es/)): una **mayor** si cambia o se quita algo del contrato `--json` o una clave de configuración sin migración; una **menor** para funciones nuevas; un **parche** para arreglos. La versión se cambia en todos los lados donde figura (`Cargo.toml` del workspace, `PKGBUILD`).
4. **Notas de la versión** en `CHANGELOG.md`: qué cambió para la persona, las migraciones que corren y lo que no se probó.
5. **Migraciones:** si la versión cambia archivos de la casa de la persona, su migración está en `migrations/` y probada en `foo-vm-test` (actualizando desde la versión anterior, no solo instalando de cero).

## Publicar

1. La persona tiene que pedirlo. **Etiquetar y hacer push solo con su OK explícito**: una etiqueta publica para todos.
2. `git tag -s vX.Y.Z -m "foo X.Y.Z"` y push de la etiqueta.
3. La CI construye en un contenedor de Arch, firma, corre `repo-add` y sube a Releases. Seguí el workflow hasta el final; si falla, leé el log y arreglá en la rama, nunca a mano en el repositorio publicado.

## Después de publicar

- En una VM limpia, el one-liner sin `FOO_REF`: tiene que instalar la versión nueva **sin compilar** (`pacman -Q rust` no está) y en menos de un minuto sin contar los agentes.
- Una máquina con la versión anterior: `foo update` actualiza y corre las migraciones.

## Si algo salió mal

- **Una versión rota:** se publica un parche nuevo; no se borra ni se reescribe una etiqueta ya publicada, porque pacman lo toma como un retroceso.
- **La firma falla** en las máquinas: revisá que la huella de `get.sh` sea la de la clave con la que firmó la CI.
- **La clave se filtró:** frená las publicaciones, rotá la clave (nueva huella en `get.sh`, aviso en las notas) y avisale a la persona.

## Reglas

- La clave privada nunca sale del secreto de CI: no la pidas, no la leas, no la escribas en ningún archivo.
- Nunca subas un paquete compilado en una máquina personal al repositorio publicado.
