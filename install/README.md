# install

`fooos`, el instalador de foo. Decisiones: [ADR 0037 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0037-instalador-fuos.md).

Va en tres etapas, todas hechas.

| Etapa | Comando | Qué hace | Estado |
|---|---|---|---|
| 1 | `fooos setup` | Instala foo en un Arch Linux o CachyOS que **ya está instalado** | Hecha |
| 2 | `fooos usb` | Baja la última ISO de Arch o CachyOS, verifica suma y firma, y la escribe en un pendrive | Hecha |
| 3 | `fooos install` | Desde el live ISO: particiona el disco, instala el sistema base y aplica `fooos setup` | Hecha |

## Un solo comando: `get.sh`

```sh
curl -fsSL https://0x0ar.github.io/foo/install.sh | sh
sh install/get.sh update              # actualizar (trae el código nuevo y repite `fooos setup`)
sh install/get.sh install -- --dry-run --compositor none   # lo que sigue a `--` va a `fooos setup`
```

Baja el código a `~/.local/share/foo/src`, compila `fooos` y corre `fooos setup`. **En el live ISO de Arch o CachyOS** (un equipo sin nada instalado, como root) corre `fooos install`, que instala el sistema completo. Si foo ya está, pregunta si actualizar o reinstalar. `FOO_REF` fija una rama, etiqueta o commit; `FOO_SRC` cambia la carpeta. Decisiones: [ADR 0044 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0044-instalacion-de-una-linea.md).

## `fooos install`

Con una terminal de verdad abre un **asistente** (pantalla con teclas: ↑↓, Espacio para marcar, Enter para seguir, Esc para volver) donde se elige el teclado, el escritorio, la terminal, los navegadores, los gestores de archivos y editores, los extras, el usuario (**con o sin `sudo`**), las contraseñas, el nombre de la máquina, la zona, el idioma y el disco. Elegir ahí **no borra nada**: después se muestra el plan y hay que escribir la ruta del disco. `--no-tui` (o `--yes`, o sin terminal) pregunta en texto como siempre. Decisiones: [ADR 0045 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0045-instalador-guiado.md).

Opciones nuevas: `--no-sudo` (root queda activo con su contraseña; con `--password-stdin`, la de root va en la segunda línea), `--terminal alacritty|kitty|foot|wezterm|ghostty`, `--minimal` y `--shell bash|zsh|fish`, `--prompt foo|starship` y `--agents claude-code,codex,gemini-cli,opencode,claude-desktop,codex-app` (con alguno de terminal se instala y configura Engram y se enlazan las skills de foo; ver [ADR 0048 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0048-agentes-engram-y-skills.md)), `--with a,b,c` (paquetes extra; los que no estén en pacman se saltean con aviso; `aur:nombre`, por ejemplo `aur:zen-browser-bin`, se construye con `makepkg`).

Corre **desde el live ISO** (el pendrive que hace `fooos usb`), como root, y deja un sistema completo con foo.

```sh
fooos install --dry-run                 # muestra todo lo que haría, sin cambiar nada
fooos install                           # pregunta el disco, el usuario, la contraseña, etc.
echo 'mi-clave' | fooos install --disk /dev/nvme0n1 --user ana --password-stdin \
    --hostname mi-pc --timezone America/Argentina/Buenos_Aires --locale es_AR.UTF-8 --keymap la-latin1 --yes
```

**Borra el disco entero.** Para que un error no cueste datos:

- **Solo corre en un live ISO** (marca de archiso), **en UEFI y como root.** Corrido en un sistema instalado se niega.
- **El disco:** entero (no una partición), de al menos 20 GiB, y **nunca uno en uso** (nada montado, sin swap activa ni LVM o cifrado abiertos). Sin `--disk` elegís de una lista que **muestra qué tiene cada disco** (`ntfs «Windows», ext4`...); con `--yes` el `--disk` es obligatorio. **Nunca elige solo.** Hay que escribir la ruta del disco para confirmar (salvo `--yes --disk`).
- **Valida todo antes de tocar el disco:** el usuario no puede ser `root` ni un nombre del sistema; la zona horaria tiene que existir; la contraseña va a `chpasswd` por la entrada estándar y **nunca aparece** en un comando ni en pantalla.

Lo que deja instalado:

| | |
|---|---|
| Disco | GPT: arranque de 1 GiB (FAT32, `/boot`) + raíz ext4 con el resto. Sin cifrado ni swap. |
| Arranque | `systemd-boot` (solo UEFI) |
| Sistema | `base`, el kernel (`linux` o `linux-cachyos`), `linux-firmware`, microcódigo según el procesador, NetworkManager, `sudo`, `base-devel`, `git`, `alacritty` |
| Usuario | el que pediste, en `wheel` con `sudo`; **la cuenta de root queda bloqueada** |
| foo | `fooos setup` corrido adentro: niri, `food`, la barra y los paquetes recomendados; las unidades habilitadas para todos |
| Niri | su configuración ya hecha en la carpeta del usuario: la que trae niri con los atajos que redefine foo comentados, más `foo-layout.kdl`, `foo-rules.kdl`, `foo-binds.kdl` y los colores del tema ([ADR 0005](../docs/adr/0005-niri-config-from-this-machine.md)); al entrar por la **consola 1** arranca `niri-session` |

Con `--compositor hyprland` o `none` no se escribe ninguna configuración del compositor (se dice qué agregar). Si algo falla a mitad, se borra lo temporal (incluido un `sudo` sin contraseña que se usa un rato), se desmonta todo y se dice qué paso falló; el disco queda como esté.

Hace falta que el live ISO tenga conexión y que el código de foo (`--source`) y este programa estén a mano: hasta que haya un repositorio publicado, hay que llevarlos al live ISO.

## `fooos usb`

```sh
fooos usb --dry-run                              # mira qué haría y qué pendrives ve, sin bajar ni escribir
fooos usb                                        # pregunta distro y pendrive
fooos usb --distro cachyos --device /dev/sdb     # la ISO de CachyOS en ese pendrive
```

**Borra el pendrive.** Para que un error no cueste datos:

- **Solo escribe en discos extraíbles o USB que no sean del sistema.** Rechaza un disco fijo, una partición (`/dev/sdb1`; hay que nombrar el disco), uno de solo lectura y cualquiera que tenga montado `/`, `/home`, `/boot`, la swap... (por ejemplo, si arrancaste desde ese pendrive). **Nunca elige solo el disco**: con `--yes`, `--device` es obligatorio.
- **Verifica antes de tocar nada**: la suma SHA-256 y la **firma PGP**, contra una huella fijada en `fooos` y la clave pública guardada en `keys/` (Arch: Pierre Schmitz; CachyOS: `admin@cachyos.org`). Sin `gpg` no sigue, y una ISO con la firma mala, de otra clave o sin firma se rechaza.
- **Recién después** te muestra qué disco se borra y te pide escribir su ruta exacta (con `--yes --device` ya la escribiste vos).
- **Comprueba la copia** al terminar (`cmp` entre la ISO y el disco).
- Las ISO se guardan en `~/.cache/fooos/` (`--cache` lo cambia); si ya están enteras no se vuelven a bajar, y si se corta la descarga se retoma.

Hacen falta `curl`, `sha256sum`, `gpg`, `lsblk`, `dd`, `cmp` y `sudo`.

## `fooos setup`

```sh
cargo build --release -p fooos          # desde el repositorio de foo
target/release/fooos setup --dry-run    # mira qué haría, sin cambiar nada
target/release/fooos setup              # lo hace (pregunta antes)
```

Instala con `pacman` las herramientas de compilación, el compositor y los paquetes recomendados (red, audio, Bluetooth, emojis, tipografía, colores del fondo, videos de fondo); construye `foo-shell` con `makepkg` desde el código de este repositorio (`packaging/arch`, sin dejar nada adentro del árbol); lo instala con `pacman -U`; habilita `food` y `foo-shell` en tu sesión (`systemctl --user enable`); y con niri genera los colores del tema (`foo theme export`) y deja la configuración de niri de foo (ver abajo).

Con `--installed` (lo usa `get.sh`, [ADR 0003](../docs/adr/0003-prebuilt-packages.md)) `foo-shell` ya está instalado con pacman: no busca el código, no construye nada y no instala `base-devel`.

| Opción | Qué hace |
|---|---|
| `--compositor niri\|hyprland\|none` | Qué compositor instalar (por defecto `niri`; `none` si ya tenés uno) |
| `--source <carpeta>` | El código de foo; por defecto, el repositorio desde donde lo corrés |
| `--installed` | `foo-shell` ya está instalado (con pacman): sin código, sin `makepkg` y sin `base-devel` |
| `--minimal` | Solo lo que foo necesita y el compositor, sin los recomendados |
| `--dry-run` | Muestra el plan y no cambia nada (pregunta a `pacman` qué paquetes existen, que es de solo lectura) |
| `-y`, `--yes` | No pregunta, y le pasa `--noconfirm` a `pacman` y `makepkg` |

- **No lo corras como root**: `makepkg` se niega, y `fooos` pide la contraseña con `sudo` solo cuando hace falta.
- **niri queda configurado** ([ADR 0005](../docs/adr/0005-niri-config-from-this-machine.md)): copia `foo-layout.kdl`, `foo-rules.kdl` y `foo-binds.kdl` a `~/.config/niri/` y los incluye al final de `config.kdl` (si no tenés uno, parte del de niri por defecto), seguidos de los colores del tema. Los atajos tuyos con las mismas teclas que foo y el `waybar` quedan comentados con `// foo:`, y el original se guarda en `config.kdl.foo-backup`. Correrlo de nuevo no cambia nada. Si algo falla es un aviso y `config.kdl` queda como estaba. Con `--compositor none` lo hace solo si ya tenés `~/.config/niri/config.kdl`.
- **La configuración de Hyprland no la toca:** al terminar te dice qué agregarle (el fragmento de `/usr/share/foo/compositors/hyprland/`).
- **Los paquetes que no estén en los repositorios** se saltean y se avisa; el compositor es obligatorio.
- **Se puede repetir**: `pacman -S --needed` no reinstala lo que ya está, y `foo-shell` se construye de nuevo (sirve para actualizar).
- Se salta los tests de foo al construir (`--nocheck`): son de desarrollo.
- Sin `sudo`, en una distro que no es de la familia de Arch, o sin el código de foo cerca (salvo con `--installed`), se niega con un mensaje que dice qué falta.
