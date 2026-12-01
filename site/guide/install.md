---
titulo: Instalar foo
nav: Instalar
orden: 1
resumen: Tres formas de instalar foo con el instalador fooos: sobre un Arch o CachyOS que ya tenés, en un pendrive, o el sistema completo en un disco.
---

# Instalar foo

foo se instala con **`fooos`**, un instalador que viene en el mismo repositorio. Tiene tres comandos, de menos a más riesgo. Elegí según dónde estés parado:

| Si... | Usá | Qué hace | ¿Borra datos? |
|---|---|---|---|
| Ya tenés **Arch Linux o CachyOS** instalado | [`fooos setup`](#ya-tengo-arch-o-cachyos-fooos-setup) | Instala foo y todo lo que necesita | No |
| Querés **instalar un sistema nuevo** y te falta el pendrive | [`fooos usb`](#un-pendrive-de-instalación-fooos-usb) | Baja la ISO oficial, la verifica y la escribe en un pendrive | **El pendrive** |
| Querés el **sistema completo** con foo | [`fooos install`](#el-sistema-completo-fooos-install) | Desde el pendrive: particiona, instala Arch o CachyOS y le pone foo | **El disco entero** |

> **Antes de seguir:** `fooos` es software nuevo. `setup`, `usb` e `install` se probaron de punta a punta con las **ISO oficiales de Arch y de CachyOS en una máquina virtual con UEFI**, pero **no en hardware real** todavía. Los comandos que borran algo piden confirmación y se pueden ensayar con `--dry-run`, que muestra todo lo que harían sin cambiar nada. Usalo siempre primero.

## Lo que necesitás

- El código: `git clone https://github.com/0x0ar/foo && cd foo`
- Para compilar `fooos` en una máquina que ya tiene Arch o CachyOS: `cargo` (en Arch, `sudo pacman -S rust`).
- Conexión a internet.

## El camino corto: un comando

Sobre un Arch o CachyOS ya instalado:

```sh
curl -fsSL https://0x0ar.github.io/foo/install.sh | sh
```

Baja el código, compila `fooos` y corre `fooos setup` (te pregunta antes de instalar). Para **actualizar**, corré lo mismo: si foo ya está, te pregunta si actualizar o reinstalar; o `sh install/get.sh update`. Con `-- --dry-run` al final solo muestra qué haría. Si preferís leerlo antes, [`install/get.sh`](https://github.com/0x0ar/foo/blob/main/install/get.sh) es corto.

## Ya tengo Arch o CachyOS: `fooos setup`

```sh
git clone https://github.com/0x0ar/foo && cd foo
cargo build --release -p fooos
target/release/fooos setup --dry-run     # mirá qué haría, sin cambiar nada
target/release/fooos setup               # lo hace (te pregunta antes)
```

Con `pacman` instala las herramientas de compilación, el compositor y los paquetes recomendados (red, audio, Bluetooth, emojis, tipografía, colores del fondo y videos de fondo). Después construye el paquete `foo-shell` con `makepkg` desde el código que tenés, lo instala y habilita `food` y `foo-shell` para tu sesión.

| Opción | Qué hace |
|---|---|
| `--compositor niri\|hyprland\|none` | Qué compositor instalar (por defecto `niri`; `none` si ya tenés uno) |
| `--source <carpeta>` | El código de foo; por defecto, el repositorio desde donde lo corrés |
| `--installed` | `foo-shell` ya está instalado con pacman (lo usa el comando de una línea): no busca el código ni construye nada |
| `--minimal` | Solo lo que foo necesita y el compositor, sin los recomendados |
| `--dry-run` | Muestra el plan y no cambia nada |
| `-y`, `--yes` | No pregunta (y le pasa `--noconfirm` a `pacman` y `makepkg`) |

Cosas que conviene saber:

- **No lo corras como root:** `makepkg` se niega a construir paquetes como root. `fooos` pide la contraseña con `sudo` solo cuando hace falta.
- **Deja niri configurado con foo:** incluye sus archivos en tu `config.kdl`, comenta los atajos tuyos que choquen y guarda el original en `config.kdl.foo-backup` (ver [primeros pasos](first-steps.md)). La configuración de Hyprland no la toca: al terminar te dice qué agregarle.
- **Se puede repetir:** no reinstala lo que ya está, y sirve para actualizar foo.
- Los paquetes que no estén en los repositorios se saltean y se avisa; el compositor es obligatorio.

Si preferís hacerlo a mano, esto es lo principal de `fooos setup` (la configuración de niri va aparte: mirá [compositors/](../../compositors/README.md)):

```sh
cd packaging/arch && makepkg -si
systemctl --user enable --now food.service foo-shell.service
```

## Un pendrive de instalación: `fooos usb`

```sh
target/release/fooos usb --dry-run                              # qué ISO bajaría y qué pendrives ve
target/release/fooos usb                                        # pregunta la distro y el pendrive
target/release/fooos usb --distro cachyos --device /dev/sdb     # CachyOS en ese pendrive
```

Baja la **última ISO de Arch Linux o de CachyOS**, la verifica y la escribe. **Borra el pendrive.** Para que un error no cueste datos:

- **Solo escribe en discos extraíbles o USB que no sean del sistema.** Rechaza un disco fijo, una partición (`/dev/sdb1`; hay que nombrar el disco entero), uno de solo lectura y cualquiera que tenga montado `/`, `/home`, `/boot` o la swap (por ejemplo, si arrancaste desde ese pendrive).
- **Nunca elige el disco solo:** con `--yes`, `--device` es obligatorio.
- **Verifica antes de tocar nada:** la suma SHA-256 y la **firma PGP** de la ISO, contra una huella **fijada dentro de `fooos`** (la de Arch es la de Pierre Schmitz; la de CachyOS, la de `admin@cachyos.org`) y con la clave pública guardada en el repositorio. Una ISO con la firma mala, de otra clave o sin firma se rechaza.
- **Recién después** te muestra qué disco se borra y te pide escribir su ruta exacta.
- **Comprueba la copia** al terminar, comparando la ISO con el disco.

Las ISO se guardan en `~/.cache/fooos/`; si ya están enteras no se vuelven a bajar, y si se corta la descarga se retoma. Hacen falta `curl`, `sha256sum`, `gpg`, `lsblk`, `dd`, `cmp` y `sudo`.

## El sistema completo: `fooos install`

Corre **desde el pendrive** (la ISO en vivo), como root, y deja un sistema entero con foo andando. **Borra el disco entero.**

### Llevar `fooos` y foo a la ISO

Hoy `fooos` y el código de foo hay que llevarlos a la ISO en vivo (cuando haya versiones publicadas, un solo comando los va a bajar). Una forma que funciona es copiarlos por red desde otra computadora:

```sh
# En la ISO en vivo (arrancada en UEFI):
passwd                      # ponele una contraseña a root, solo para esta sesión
systemctl start sshd
ip -br a                    # anotá la IP

# En la otra computadora, dentro del repositorio de foo:
RUSTFLAGS='-C target-feature=+crt-static' \
  cargo build --release -p fooos --target x86_64-unknown-linux-gnu
scp target/x86_64-unknown-linux-gnu/release/fooos root@IP:/root/
tar --exclude=target --exclude=.git -cf - . | ssh root@IP 'mkdir -p /root/foo && tar -C /root/foo -xf -'
```

(El binario estático evita problemas de versiones de librerías entre tu computadora y la ISO.)

> **Un equipo pelado, un comando.** Con la ISO en vivo arrancada y conexión, `curl -fsSL https://0x0ar.github.io/foo/install.sh | sh` reconoce que está en la ISO, baja el código, compila `fooos` en memoria y abre el asistente de abajo. Necesita espacio en memoria para compilar (si falta, arrancá con «copytoram» o llevá el binario como se explica arriba).

### El asistente

`fooos install` abre una pantalla con teclas (↑↓ mover, Espacio marcar, Enter seguir, Esc volver) donde elegís, en este orden:

1. **Teclado** (se carga al instante, para que escribas bien las contraseñas)
2. **Escritorio:** niri (queda configurado con foo), Hyprland o ninguno
3. **Terminal:** alacritty, kitty, foot, wezterm o ghostty (`Mod+Return` abre la que elijas), la **shell** (bash, zsh o fish; se instala de fondo oh-my-bash, oh-my-zsh u oh-my-fish) y el **prompt**: el de foo (estilo «ys», como el de Taurus, con los colores de foo, que cambian con el fondo) o Starship
4. **Navegadores:** Firefox, **Zen Browser** (del AUR: se baja y se construye con `makepkg` al instalar), Chromium, qutebrowser, GNOME Web
5. **Archivos y editores:** Thunar, Nautilus, Nemo, yazi, Neovim, Helix, micro, Vim
6. **Extras:** sonido, Bluetooth, portapapeles y emojis, tipografías, colores del fondo, videos de fondo, impresoras...
7. **Agentes de IA**, separados en **terminal** (Claude Code, Codex CLI, Gemini CLI, OpenCode) y **escritorio** (Claude Desktop, Codex app). Con alguno de terminal se instala **Engram** (la memoria de los agentes) y se configura para ellos, y se enlazan las **skills** de foo en cada uno
8. **Usuario**, si **tiene `sudo`** o no, y sus contraseñas
9. Nombre de la máquina, y la **zona horaria** y el **idioma**, que se eligen de una **lista** (escribís para buscar: «buenos», «es_ar»)
10. **El disco** (con lo que tiene cada uno) y un resumen

Elegir acá **no borra nada**: después de «Resumen» se muestra el plan completo y hay que escribir la ruta del disco. Sin terminal de verdad, con `--yes` o con `--no-tui`, pregunta en texto. Lo que no esté en los repositorios de pacman (un navegador, por ejemplo) se saltea con un aviso. Lo del AUR (Zen Browser) lo construye `makepkg` como tu usuario: si falla, la instalación sigue y te avisa. Podés pedir otro paquete del AUR con `--with aur:nombre`.

**Sin `sudo`:** el usuario no entra a `wheel` y **root queda activo con su propia contraseña** (en vez de bloqueado). Para administrar el sistema, entrás como root.

### Instalar

```sh
# En la ISO en vivo:
./fooos install --dry-run                    # el plan completo, sin cambiar nada
./fooos install                              # abre el asistente
./fooos install --no-tui                     # pregunta en texto, de a una cosa

# Sin preguntas (la contraseña se lee de la entrada, nunca va en un argumento):
echo 'mi-clave' | ./fooos install --disk /dev/nvme0n1 --user ana --password-stdin \
    --hostname mi-pc --timezone America/Argentina/Buenos_Aires \
    --locale es_AR.UTF-8 --keymap la-latin1 --source /root/foo --yes

# Opciones para elegir qué queda: sin sudo (la contraseña de root va en la segunda línea),
# otra terminal y paquetes extra (--minimal: sin la lista recomendada completa).
printf 'clave-usuario\nclave-root\n' | ./fooos install --disk /dev/vda --user ana --password-stdin \
    --no-sudo --terminal kitty --minimal --with firefox,neovim,bluez --yes
```

Las reglas que protegen tus datos:

- **Solo corre desde un live ISO, en UEFI y como root.** En un sistema ya instalado se niega.
- **El disco:** entero (no una partición), de al menos 20 GiB, y **nunca uno en uso** (nada montado, sin swap activa, sin LVM ni cifrado abiertos). Sin `--disk` elegís de una lista que **muestra qué tiene cada disco** (por ejemplo `ntfs «Windows», ext4`). Con `--yes`, `--disk` es obligatorio: **nunca elige solo.**
- **Confirmación escrita:** hay que escribir la ruta del disco para empezar (salvo `--yes --disk`).
- **Valida todo antes de tocar el disco:** el usuario no puede ser `root`, la zona horaria tiene que existir, y la contraseña **nunca aparece** en un comando ni en pantalla.
- **Si algo falla a mitad,** se borra lo temporal (incluido un `sudo` sin contraseña que se usa un rato), se desmonta todo y se dice qué paso falló.

Lo que deja instalado:

| | |
|---|---|
| **Disco** | GPT: arranque de 1 GiB (FAT32, en `/boot`) + raíz ext4 con el resto. Sin cifrado ni swap. |
| **Arranque** | `systemd-boot` (solo UEFI) |
| **Sistema** | `base`, el kernel (`linux`, o `linux-cachyos`), `linux-firmware`, el microcódigo de tu procesador, NetworkManager, `sudo`, `base-devel`, `git`, la terminal que elijas (`alacritty` por defecto) |
| **Usuario** | El que pediste, con `sudo` y **la cuenta de root bloqueada** (o, con `--no-sudo`, sin `sudo` y con root activo) |
| **foo** | Niri, `food`, la barra y los paquetes recomendados, con las unidades habilitadas |
| **Niri** | Su configuración ya hecha en tu carpeta personal (la que trae niri, con los atajos que redefine foo comentados, más los archivos de foo y los colores del tema). Al entrar por la **consola 1**, arranca solo. |

**Arch o CachyOS:** la distro se detecta sola de la ISO en vivo. El CachyOS instalado queda con su kernel y sus repositorios (y las claves para actualizarlos), sobre una base de Arch; no incluye `cachyos-settings` ni lo demás del instalador gráfico de CachyOS.

Con `--compositor hyprland` o `none` no se escribe ninguna configuración del compositor (se dice qué agregar).

### Al terminar

Sacá el pendrive y reiniciá. Entrá con tu usuario en la **consola 1**: arranca niri con foo. Seguí con los [primeros pasos](first-steps.md).

## Qué se probó (y qué no)

| Se probó | No se probó |
|---|---|
| `fooos setup` en una máquina virtual de Arch, de punta a punta | Hardware real: pendrives físicos, discos NVMe, el arranque de verdad |
| `fooos usb` con las ISO reales de Arch y de CachyOS: suma, firma y escritura (contra un dispositivo de bucle) | Que la barra **se dibuje** en el sistema instalado: la máquina virtual de prueba no tenía GPU emulada (niri, `food` y la barra arrancan, pero sin pantalla donde dibujar) |
| `fooos install` con las ISO oficiales de **Arch y de CachyOS en QEMU con UEFI**: instaló, arrancó desde el disco, y se comprobó usuario, root bloqueado, `sudoers`, red, kernel, repositorios y sesión de foo | Hyprland, BIOS, cifrado de disco, instalar junto a otro sistema |
| El asistente de `fooos install` en una terminal virtual (con herramientas de disco de mentira, en `--dry-run`) y sus pruebas unitarias | **Todavía sin probar de verdad:** el asistente en la consola de Linux del live ISO, una instalación real con `--no-sudo`, otra terminal o apps extra, y el comando de una línea (`install.sh`) dentro del live ISO (si alcanza la memoria para compilar) |

Los detalles de cada prueba, incluidos los dos fallos que encontró la prueba real y se corrigieron, están en las decisiones: [ADR 0037 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0037-instalador-fuos.md), [ADR 0038 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0038-fuos-usb.md) y [ADR 0039 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0039-fuos-install.md), [ADR 0044 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0044-instalacion-de-una-linea.md) y [ADR 0045 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0045-instalador-guiado.md).
