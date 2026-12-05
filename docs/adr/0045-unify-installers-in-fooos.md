# 0045 — Un solo instalador: `fooos install`

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

Había dos instaladores que hacían lo mismo desde un live ISO: `foo-installer` (bash, solo CachyOS, con su TUI de whiptail/gum) y `fooos install` (Rust, Arch y CachyOS, con asistente propio). Mantenían por separado el catálogo de programas, el `pacman.conf` de CachyOS y la lista de paquetes, y se desincronizaban: por ejemplo, `fooos install` ya sabía instalar `aur:` y `any:` pero no tenía el catálogo curado de `foo-installer`, que sí tenía `gh:` (releases de GitHub).

## Decisión

- **Converger en `fooos install`** como el único instalador de sistema completo.
- El catálogo de programas y el `pacman.conf` de CachyOS pasan a `install/fooos/catalog/` y se embeben en el binario (`include_str!`). El `packages.conf` (paquetes base, servicios del sistema y servicios de usuario) va también ahí: sus paquetes se suman al `pacstrap` y sus servicios se habilitan. Esa lista se aplica solo con CachyOS (de ahí salió): en Arch se mantiene la base mínima de fooos. Lo que decide una opción (kernel, compositor, terminal, SDDM) no se duplica.
- El asistente muestra los grupos del catálogo (navegadores, gestores de archivos, multimedia, oficina, drivers de GPU/CPU/firmware) como pantallas de casillas; lo que viene marcado sale de `on`/`off` y de `auto:TAG`, con el hardware detectado (`lspci` y `/proc/cpuinfo`). Los agentes de IA conservan sus pantallas propias y el AUR se construye con `makepkg`, sin helper.
- Se suma `gh:OWNER/REPO`: el tar.gz x86_64 del último release de GitHub se baja desde el live y se extrae en el sistema nuevo.
- Si el live no trae `[cachyos]` en su `pacman.conf`, se usa el del catálogo en vez de negarse a instalar.
- `foo-installer` queda **archivado** como referencia: no se borra, pero no recibe cambios.

## Consecuencias

- Una sola lógica de instalación, un solo catálogo y una sola lista de paquetes.
- `fooos install` depende ahora de `curl` y `tar` en el live para las apps `gh:` (ya los usaba `fooos usb`).
- El catálogo se edita en un archivo con formato de bash (`apps.conf`); cambiar una entrada no requiere tocar Rust.
- Las notas de las entradas se muestran solo cuando existe su traducción: hoy, las que ya tenía el asistente. El resto se puede sumar con claves `installer-catalog-<clave>-note` marcadas `# @dynamic`.
- Las instalaciones nuevas no usan `foo-installer`; el repositorio viejo queda como documentación del sistema relevado.

## Cómo se probó

- `cargo test -p fooos`: 120 pruebas, incluidas las del parser del catálogo (grupos, estados, `aur:`/`gh:`/`-`, hardware), la de `packages.conf` (paquetes, servicios y servicios de usuario) y una instalación con `gh:ilyamiro/Ski` que comprueba el paso y el rechazo de nombres inválidos.
- `cargo test -p foo-i18n`, `cargo fmt --check` y `cargo clippy -p fooos --all-targets` sin avisos.

No se probó: una instalación real de punta a punta en una VM con las apps `gh:` y los drivers detectados, ni la descarga de un release de GitHub de verdad.
