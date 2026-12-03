# Publicar foo

Decisión: [ADR 0003](adr/0003-prebuilt-packages.md). La CI compila, firma y publica los paquetes; en las máquinas no se compila nada.

## Una sola vez

1. **La clave de firma.** Quien mantiene el proyecto corre, en su máquina:

   ```sh
   tools/make-signing-key.sh ~/foo-signing-key
   ```

   Crea una clave ed25519 (vence en 3 años), deja la pública en `packaging/keys/foo.asc` y pone su huella en `install/get.sh`. La privada queda en `~/foo-signing-key/foo-private.asc`.
2. **Los secretos** en GitHub (*Settings › Secrets and variables › Actions*): `FOO_GPG_PRIVATE_KEY` con el contenido de `foo-private.asc` y `FOO_GPG_PASSPHRASE` con la frase. Después, guardá la carpeta offline y borrala de la máquina.
3. **GitHub Pages** (*Settings › Pages*): fuente «GitHub Actions». Publica `https://oarvyn.github.io/foo-shell/install.sh`.
4. Commit de `packaging/keys/foo.asc` e `install/get.sh`.

## Cada versión

1. `foo-verifier` y `foo-vm-test` en verde.
2. La versión en `Cargo.toml` (workspace) y las notas en `CHANGELOG.md`.
3. `git tag -s vX.Y.Z -m "foo X.Y.Z"` y `git push origin vX.Y.Z`.
4. El workflow **Release** compila con `makepkg` en un contenedor de Arch (con las pruebas), firma el paquete y la base con `repo-add --sign`, y sube todo al Release de la etiqueta: `foo-shell-X.Y.Z-1-x86_64.pkg.tar.zst` (+ `.sig`), `foo.db`, `foo.files` (+ firmas), `foo.asc` y `SHA256SUMS`.

## Cómo lo usan las máquinas

`get.sh` agrega a `/etc/pacman.conf`:

```ini
[foo]
SigLevel = Required
Server = https://github.com/oarvyn/foo-shell/releases/latest/download
```

`latest/download` redirige al último Release; pacman sigue la redirección. Actualizar es `sudo pacman -Syu`.

## Lo que todavía no se probó

- Que pacman sincronice `[foo]` siguiendo la redirección de `latest/download` con la base firmada. El Release `v0.1.0` se publicó (2026-11-30) y se comprobó con `curl -L` por `latest/download`: la base y el paquete bajan, sus firmas son válidas con `packaging/keys/foo.asc` y el `SHA256SUMS` coincide; pacman en sí no se probó.
- El one-liner en una VM limpia midiendo el tiempo (objetivo: menos de un minuto sin los agentes).
