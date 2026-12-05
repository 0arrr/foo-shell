# Textos de installer (ver la tabla de la skill foo-i18n).
# Los textos de `fooos`: la ayuda, `setup`, `usb`, `install` y su asistente. Lo que se escribe en los
# archivos del sistema nuevo (comentarios de .bashrc, config.kdl…) no está acá: va en inglés en el código.

## La línea de comandos

installer-help =
    fooos: el instalador de foo

    USO:
        fooos setup [opciones]    Instala foo en un Arch Linux o CachyOS que ya está instalado
        fooos usb [opciones]      Baja la última ISO de Arch Linux o CachyOS, la verifica y la escribe en un pendrive
        fooos install [opciones]  Desde el live ISO: instala el sistema en un disco (BORRA el disco) y le pone foo
        fooos help                Esta ayuda
        fooos version             La versión

    OPCIONES PARA TODOS:
        --lang <código>          El idioma de fooos (es, en); sin esto, el del sistema. Con `install`,
                                 también el de foo en el sistema nuevo

    OPCIONES DE setup:
        --compositor niri|hyprland|none
                                 Qué compositor instalar (por defecto niri; none: ya tenés uno)
        --source <carpeta>       El código de foo (la carpeta con packaging/arch/PKGBUILD);
                                 por defecto, el repositorio desde donde lo corrés
        --installed              foo-shell ya está instalado con pacman (lo usa el instalador de una
                                 línea): no busca el código, no construye nada y no instala base-devel
        --minimal                Solo lo que foo necesita y el compositor, sin los paquetes recomendados
        --sddm                   Instala sddm y activa el tema de inicio de sesión de foo (foo-sddm enable)
        --with <a,b,c>           Paquetes extra a instalar (terminal, navegador...); los que no estén en pacman se saltean
        --dry-run                Muestra qué haría y no cambia nada
        -y, --yes                No pregunta (y le pasa --noconfirm a pacman y makepkg)

    OPCIONES DE usb:
        --distro arch|cachyos    Qué ISO (sin esto, pregunta)
        --device <disco>         El pendrive, por ejemplo /dev/sdb (no una partición como /dev/sdb1).
                                 Sin esto elegís de una lista; con --yes es obligatorio
        --cache <carpeta>        Dónde guardar las ISO bajadas (por defecto ~/.cache/fooos)
        --dry-run                Muestra qué haría y no baja ni escribe nada
        -y, --yes                No pregunta (con --device, tampoco pide escribir la ruta del disco)

    `usb` BORRA el pendrive. Solo escribe en discos extraíbles o USB que no sean del sistema, verifica la
    suma y la firma PGP de la ISO antes de tocar nada, y comprueba la copia al terminar.

    OPCIONES DE install:
        --disk <disco>           El disco entero, por ejemplo /dev/sda o /dev/nvme0n1. Sin esto elegís de una lista
                                 que muestra qué tiene cada uno; con --yes es obligatorio
        --user <nombre>          El usuario (tiene sudo; la cuenta de root queda bloqueada)
        --password-stdin         Lee la contraseña del usuario de la entrada (si no, la pregunta dos veces);
                                 con --no-sudo, la de root va en la línea siguiente
        --no-tui                 No abre el asistente: pregunta de a una cosa, en texto
        --no-sudo                El usuario no tiene sudo; root queda activo con su propia contraseña
                                 (por defecto: sudo para el usuario y root bloqueado)
        --shell bash|zsh|fish    La shell del usuario (bash por defecto); se instala de fondo oh-my-bash, oh-my-zsh u oh-my-fish
        --prompt foo|starship    El prompt: el de foo (estilo «ys», como el de Taurus, con los colores de foo) o Starship
        --agents <a,b,c>         Agentes de IA a instalar: claude-code, codex, gemini-cli, opencode (terminal);
                                 claude-desktop, codex-app (escritorio). Con alguno de terminal se instala y
                                 configura Engram, y se enlazan las skills de foo
        --terminal <nombre>      alacritty (por defecto), kitty, foot, wezterm o ghostty
        --minimal                Solo lo que foo necesita, sin los paquetes recomendados
        --sddm                   Instala sddm y activa el tema de inicio de sesión de foo (sin esto, el asistente pregunta)
        --with <a,b,c>           Paquetes extra (navegador, editor...); los que no estén en pacman se saltean
        --hostname <nombre>      Nombre de la máquina (por defecto foo)
        --timezone <zona>        Por ejemplo America/Argentina/Buenos_Aires (por defecto UTC)
        --locale <idioma>        Por ejemplo es_AR.UTF-8 (por defecto en_US.UTF-8)
        --keymap <teclado>       Teclado de la consola, por ejemplo la-latin1 (por defecto us)
        --compositor niri|hyprland|none
                                 Qué escritorio (por defecto niri, que queda configurado con foo)
        --distro arch|cachyos    Qué se instala (por defecto, el del live ISO)
        --kernel-params <texto>  Parámetros extra del kernel
        --source <carpeta>       El código de foo que se instala (por defecto, el repositorio donde lo corrés)
        --dry-run                Muestra todo lo que haría y no cambia nada
        -y, --yes                No pregunta (con --disk, tampoco pide escribir la ruta del disco)

    `install` BORRA el disco entero. Solo corre desde el live ISO, en UEFI y como root; no ofrece ni acepta
    discos que estén en uso; y te pide escribir la ruta del disco antes de empezar.

    No lo corras como root: pide la contraseña con sudo cuando hace falta. No toca la configuración de
    tu compositor: al terminar te dice qué agregarle.

    CÓDIGOS DE SALIDA:
        0 ok · 1 error o cancelado · 2 uso incorrecto
installer-usage-error =
    fooos: { $message }
    probá con `fooos help`
installer-usage-lang = --lang necesita un idioma, por ejemplo es o en
installer-unknown-language = no conozco el idioma «{ $language }» (hay: { $available })
installer-unknown-command = no conozco el comando «{ $command }»
installer-unknown-option = no conozco la opción «{ $option }»
installer-usage-compositor = --compositor es niri, hyprland o none
installer-usage-source = --source necesita una carpeta
installer-usage-with-aur = los paquetes del AUR (aur:nombre, any:nombre) solo los instala `fooos install`
installer-usage-with = --with necesita nombres de paquetes separados por comas (por ejemplo kitty,firefox)
installer-usage-distro = --distro es arch o cachyos
installer-usage-device = --device necesita un disco, por ejemplo /dev/sdb
installer-usage-cache = --cache necesita una carpeta
installer-usage-disk = --disk necesita un disco, por ejemplo /dev/sda
installer-usage-user = --user necesita un nombre
installer-usage-hostname = --hostname necesita un nombre
installer-usage-timezone = --timezone necesita una zona horaria
installer-usage-locale = --locale necesita un idioma, por ejemplo es_AR.UTF-8
installer-usage-keymap = --keymap necesita un teclado, por ejemplo la-latin1
installer-usage-kernel-params = --kernel-params necesita un texto
installer-usage-shell = --shell necesita bash, zsh o fish
installer-usage-prompt = --prompt necesita foo o starship
installer-usage-agents = --agents necesita agentes separados por comas (por ejemplo claude-code,codex)
installer-usage-terminal = --terminal necesita una terminal, por ejemplo kitty

## Errores y preguntas de todos los comandos

installer-cancelled = cancelado: no se cambió nada
installer-step-failed = falló «{ $step }» (código { $code }); lo que ya se instaló queda
installer-cannot-run = no pude correr `{ $command }`: { $error }
installer-cannot-read = no pude leer { $path }: { $error }
installer-cannot-write = no pude escribir { $path }: { $error }
installer-cannot-create = no pude crear { $path }: { $error }
installer-missing-tool = falta `{ $tool }` en el PATH
installer-missing-tool-sgdisk = falta `sgdisk` en el PATH (en el live ISO: pacman -S gptfdisk)
installer-missing-tool-gpg = falta `gpg` en el PATH (en Arch: pacman -S gnupg): sin él no puedo verificar la firma de la ISO
installer-ask-yes-no = { $question } [s/N]
installer-dry-run-done = (simulación: no se cambió nada)
installer-plan-steps = Pasos:
installer-choose-number = Elegí [1-{ $count }]:
installer-not-an-option = «{ $answer }» no es una opción
installer-confirm-path = Para confirmar, escribí la ruta del disco ({ $path }):

## fooos setup

installer-source-not-foo = { $path } no tiene packaging/arch/PKGBUILD: no es el código de foo
installer-source-not-found = no encuentro el código de foo (una carpeta con packaging/arch/PKGBUILD): corré `fooos setup` dentro del repositorio o pasá --source <carpeta>
installer-package-not-in-repos = `{ $package }` no está en los repositorios de pacman (¿sincronizaste con `sudo pacman -Sy`?)
installer-sddm-not-in-repos = `sddm` no está en los repositorios de pacman
installer-setup-step-packages = Instalar las dependencias
installer-setup-step-build = Construir el paquete foo-shell
installer-setup-step-install-built = Instalar foo-shell
installer-setup-step-enable-units = Habilitar food y foo-shell en tu sesión
installer-setup-step-sddm = Activar el tema de foo en SDDM
installer-setup-step-sddm-unit = Habilitar SDDM al arrancar
installer-setup-step-theme-export = Generar los colores del tema para niri
installer-setup-step-niri-config = Configurar niri con foo (layout, reglas de ventanas y atajos)
installer-setup-step-niri-config-detail = copia foo-layout.kdl, foo-rules.kdl y foo-binds.kdl a ~/.config/niri/ y los incluye en config.kdl (comenta los atajos que choquen; copia en config.kdl.foo-backup)
installer-setup-as-root = no lo corras como root: `makepkg` se niega a construir paquetes como root. Corré `fooos` con tu usuario (pide la contraseña con sudo cuando hace falta)
installer-setup-confirm = ¿Seguimos?
installer-setup-plan-title = fooos setup: instala foo en { $distro }
installer-setup-plan-arch-based = (una derivada de Arch: usa pacman y los mismos paquetes, pero no se probó)
installer-setup-plan-source = código de foo:  { $path }
installer-setup-plan-no-compositor = ninguno (ya tenés uno)
installer-setup-plan-compositor = compositor:    { $compositor }
installer-setup-plan-packages = paquetes:      { $packages }
installer-setup-plan-skipped = no están en los repositorios (se saltean): { $packages }
installer-setup-plan-untouched = Fuera de lo que dicen los pasos, no toca tu configuración. Si cambia el config.kdl de niri, deja una copia en config.kdl.foo-backup.
installer-theme-export-failed = aviso: no pude generar los colores del tema ({ $error }): niri sigue con los suyos. Hacelo después: foo theme export
installer-niri-config-failed = aviso: no pude configurar niri ({ $error }). Tu config.kdl quedó como estaba; probá de nuevo con `fooos setup`
installer-niri-config-already = ya estaba: { $path } ya incluye la config de foo
installer-niri-config-done = listo: { $path } incluye foo-layout.kdl, foo-rules.kdl y foo-binds.kdl
installer-niri-config-no-theme = (todavía no están los colores del tema, ~/.config/foo/export/niri.kdl: después de `foo theme export`, agregá al final de config.kdl su `include` con la ruta completa)
installer-exit-code = `{ $command }` terminó con código { $code }
installer-makepkg-no-package = `makepkg` terminó pero no dejó el paquete en { $path }
installer-sddm-failed = aviso: no pude activar el tema de SDDM. Hacelo después: { $command }
installer-units-failed = aviso: no pude habilitar las unidades (¿hay una sesión de systemd del usuario?). Hacelo después: { $command }
installer-setup-done = foo está instalado.
installer-setup-compositor-todo = Falta una cosa tuya: decirle a tu compositor que use foo (`fooos` no toca su configuración).
installer-setup-hyprland = Hyprland: pegá las líneas de /usr/share/foo/compositors/hyprland/foo.conf en tu configuración.
installer-setup-niri =
    niri: ~/.config/niri/config.kdl ya incluye la config de foo (foo-layout.kdl, foo-rules.kdl y foo-binds.kdl).
          Tus atajos que usaban las mismas teclas que foo quedaron comentados con `// foo:`, y el original está en config.kdl.foo-backup.
          La lista de atajos: Mod+Shift+/ dentro de niri.
installer-setup-no-compositor = mirá /usr/share/foo/compositors/ (hay un fragmento para niri y otro para Hyprland).
installer-setup-relogin = Después cerrá sesión y volvé a entrar (o, dentro de la sesión: systemctl --user start food foo-shell).
installer-setup-tray-hint = Si tenías otro servidor de notificaciones o bandeja, cerralo o apagá lo de foo: foo config set tray.enabled false

## fooos install: los pasos

installer-step-fstab = Generar /etc/fstab
installer-step-locales = Activar los idiomas
installer-step-copy-repos = Copiar los repositorios de CachyOS al sistema nuevo
installer-step-boot-entry = Escribir la entrada de arranque
installer-step-copy-foo = Copiar el código de foo al sistema nuevo
installer-step-niri-config = Configurar niri con foo para el usuario
installer-step-profile = Que niri arranque al entrar por la consola 1
installer-step-cleanup = Borrar lo temporal
installer-step-wipe-signatures = Borrar las firmas viejas del disco
installer-step-zap = Borrar la tabla de particiones
installer-step-partition = Crear las particiones (arranque 1 GiB y raíz con el resto)
installer-step-partprobe = Avisarle al kernel de las particiones nuevas
installer-step-settle = Esperar a que aparezcan
installer-step-format-esp = Formatear la partición de arranque (FAT32)
installer-step-format-root = Formatear la raíz (ext4)
installer-step-mount-root = Montar la raíz
installer-step-mount-esp = Montar la partición de arranque en /boot
installer-step-pacstrap = Instalar el sistema base (pacstrap)
installer-step-keys = Confiar en las claves de Arch y de CachyOS
installer-step-timezone = Zona horaria
installer-step-hwclock = Reloj del equipo
installer-step-locale-gen = Generar los idiomas
installer-step-locale-conf = Idioma del sistema
installer-step-vconsole = Teclado de la consola
installer-step-hostname = Nombre de la máquina
installer-step-hosts = Archivo hosts
installer-step-bootctl = Instalar systemd-boot
installer-step-loader = Configuración del arranque
installer-step-mkinitcpio = Generar la imagen inicial del kernel
installer-step-services = Habilitar los servicios del sistema
installer-step-useradd = Crear el usuario
installer-step-useradd-no-sudo = Crear el usuario (sin sudo)
installer-step-password = Contraseña del usuario
installer-step-lock-root = Bloquear la cuenta de root (se usa sudo)
installer-step-sudoers = sudo para el grupo wheel
installer-step-root-password = Contraseña de root
installer-step-temp-sudo = sudo sin contraseña mientras se instala foo
installer-step-shell-framework = Instalar el framework de la shell (oh-my-{ $shell }) de fondo
installer-step-omf = Instalar oh-my-fish para el usuario
installer-step-rc = Archivo de arranque de { $shell } con el prompt
installer-step-tmux = Configuración de tmux (bindings de Omarchy)
installer-step-kitty = Configuración de kitty (tema de foo y atajo de tmux)
installer-step-chown-source = Dueño del código copiado
installer-step-setup = Instalar foo (fooos setup, adentro del sistema nuevo)
installer-step-enable-global = Habilitar food y foo-shell para todos los usuarios
installer-step-enable-global-user = Habilitar PipeWire y sus servicios de usuario
installer-step-terminal = El terminal de Mod+Return (foo config set launcher.terminal)
installer-step-language = El idioma de foo (foo config set language)
installer-step-weather = El clima de { $city } (foo weather set-city)
installer-step-file-manager = El gestor de archivos de Mod+F (xdg-mime)
installer-step-theme-export = Generar el aspecto de las ventanas (foo theme export)
installer-step-aur = Instalar { $package } del AUR (makepkg)
installer-step-any = Instalar { $package } (pacman o AUR)
installer-step-gh = Instalar { $package } desde GitHub
installer-step-engram = Configurar Engram para { $agent } (engram setup)
installer-step-claude-hooks = Conectar Claude Code con los foodies (foo agent install-hooks)
installer-step-opencode-plugin = Conectar OpenCode con los foodies (plugin foo-agent)
installer-step-wallpaper = Encender el fondo de foo (foo wallpaper on)
installer-step-skills = Enlazar las skills de foo en los agentes (foo skills sync)
installer-step-enable-unit = Habilitar { $unit }
installer-step-sddm = Habilitar SDDM
installer-step-chown-home = Dueño de la carpeta personal
installer-step-sync = Sincronizar
installer-step-kill = Cerrar los procesos que usan el disco
installer-step-umount = Desmontar todo
installer-step-warning = aviso: `{ $command }` terminó con código { $code }; sigo
installer-no-uuid = no pude leer el UUID de { $partition } (blkid dio «{ $output }»)
installer-cannot-copy-source = no pude copiar el código de foo: { $error }
installer-cannot-copy-fooos = no pude copiar fooos: { $error }
installer-niri-config-missing = aviso: no encontré la configuración de niri o la de foo: niri va a usar la suya sin los atajos de foo
installer-niri-binds-dropped = quité de la configuración de niri los atajos que usa foo: { $keys }

## fooos install: lo que se pregunta y se valida

installer-input-closed = se cerró la entrada: pasá las opciones por la línea de comandos (o --yes con todo lo necesario)
installer-invalid-retry = no es válido, probá de nuevo
installer-ask-password-again = Repetila
installer-passwords-mismatch = no coinciden, probá de nuevo
installer-password-invalid = tiene que tener algo y no puede llevar saltos de línea ni símbolos de control
installer-choose-disk = Discos donde se puede instalar (se borra TODO lo que tenga el que elijas):
installer-arch-based-iso = el live ISO es «{ $id }», una derivada de Arch que no sé instalar: usá --distro arch o --distro cachyos
installer-yes-needs-disk = con --yes hace falta --disk: `fooos` nunca elige solo el disco que se borra
installer-no-free-disk = no veo ningún disco libre de al menos { $size } (los que están en uso no se ofrecen)
installer-invalid-hostname = «{ $hostname }» no es un nombre de máquina válido (minúsculas, números y guiones, hasta 32)
installer-ask-hostname = Nombre de la máquina
installer-invalid-user = «{ $user }» no es un nombre de usuario válido (minúsculas, números, _ y -; hasta 32; y no uno que ya exista, como root)
installer-yes-needs-user = con --yes hace falta --user
installer-ask-user = Nombre del usuario
installer-invalid-timezone = la zona horaria «{ $timezone }» no existe (por ejemplo America/Argentina/Buenos_Aires o UTC)
installer-ask-timezone = Zona horaria
installer-invalid-locale = el idioma «{ $locale }» no es válido (por ejemplo es_AR.UTF-8 o en_US.UTF-8)
installer-ask-locale = Idioma
installer-invalid-keymap = la distribución de teclado «{ $keymap }» no es válida (por ejemplo us, es o la-latin1)
installer-ask-keymap = Teclado de la consola
installer-invalid-kernel-params = --kernel-params no puede tener saltos de línea ni símbolos de control
installer-invalid-terminal = la terminal «{ $terminal }» no es una de las que se ofrecen ({ $list })
installer-invalid-package = «{ $package }» no es un nombre de paquete válido
installer-invalid-shell = la shell «{ $shell }» no es una de las que se ofrecen (bash, zsh, fish)
installer-invalid-prompt = el prompt «{ $prompt }» no es uno de los que se ofrecen (foo, starship)
installer-invalid-agent = el agente «{ $agent }» no es uno de los que se ofrecen ({ $list })
installer-root-password-invalid = la contraseña de root está vacía o tiene símbolos de control
installer-user-password-invalid = la contraseña del usuario está vacía o tiene símbolos de control
installer-yes-needs-password-stdin = con --yes hace falta --password-stdin
installer-ask-root-password = Contraseña de root
installer-ask-user-password = Contraseña del usuario

## fooos install: el plan y el final

installer-plan-title = fooos install: { $distro } en { $disk }
installer-plan-contents = hoy tiene:   { $contents }
installer-plan-partitions = particiones: { $esp } arranque (1 GiB, FAT32, /boot) · { $root } raíz (ext4, el resto del disco)
installer-plan-user-sudo = usuario:     { $user } (con sudo; la cuenta de root queda bloqueada)
installer-plan-user-no-sudo = usuario:     { $user } (SIN sudo; root queda activo con su propia contraseña)
installer-plan-terminal-starship = terminal:    { $terminal } · shell { $shell } (con oh-my-{ $shell }) · prompt Starship
installer-plan-terminal-foo-prompt = terminal:    { $terminal } · shell { $shell } (con oh-my-{ $shell }) · prompt de foo
installer-plan-agents = agentes IA:  { $agents }
installer-plan-agents-engram = agentes IA:  { $agents } + Engram
installer-plan-sddm = inicio:      pantalla de login SDDM con el tema de foo
installer-plan-apps-minimal =
    apps:        solo lo que foo necesita + { $count ->
        [0] ninguna
       *[other] { $apps }
    }
installer-plan-apps-recommended =
    apps:        los recomendados + { $count ->
        [0] ninguna
       *[other] { $apps }
    }
installer-plan-language = idioma:      { $language }
installer-plan-machine = máquina:     { $hostname } · { $locale } · teclado { $keymap } · zona { $timezone }
installer-plan-desktop-niri = escritorio:  foo con niri
installer-plan-desktop-hyprland = escritorio:  foo con hyprland (sin configurar: se te dice qué agregar)
installer-plan-desktop-none = escritorio:  foo con ninguno
installer-not-live = esto no parece un live ISO de Arch Linux o CachyOS: `fooos install` borra un disco entero y solo corre desde el ISO de instalación (arrancá desde el pendrive que hace `fooos usb`)
installer-not-uefi = esta máquina no arrancó en UEFI: por ahora `fooos install` solo instala en UEFI (en el menú de arranque elegí la opción «UEFI»)
installer-needs-root = hace falta ser root (en el live ISO ya lo sos)
installer-wipe-warning = Se va a BORRAR TODO el disco { $disk }
installer-disk-changed = el disco cambió mientras confirmabas: empezá de nuevo
installer-install-done = Listo: { $distro } está instalado en { $disk }.
installer-install-reboot-niri = Sacá el pendrive y reiniciá. Entrá con el usuario «{ $user }» en la consola 1 y arranca niri con foo.
installer-install-reboot = Sacá el pendrive y reiniciá. Entrá con el usuario «{ $user }» en la consola 1.
installer-install-no-sudo = Ese usuario no tiene sudo: para administrar el sistema, entrá como root.

## Discos y distribuciones

installer-disk-unnamed = sin nombre
installer-lsblk-failed = lsblk falló (código { $code })
installer-lsblk-cannot-run = no pude correr lsblk: { $error }
installer-disk-system = { $disk } tiene montado { $mount }: es un disco del sistema
installer-usb-not-a-disk = { $path } no es un disco que yo vea (¿escribiste la partición en vez del disco? usá /dev/sdb y no /dev/sdb1)
installer-disk-read-only = { $path } es de solo lectura
installer-usb-not-removable = { $path } no es un disco extraíble ni USB: por seguridad `fooos usb` solo escribe en pendrives (para instalar en un disco fijo está `fooos install`)
installer-usb-too-small = { $path } mide { $size } y la ISO necesita { $needed }
installer-disk-via-removable = ({ $transport }, extraíble)
installer-disk-empty = no se ven particiones ni sistemas de archivos
installer-disk-contents = tiene: { $list }
installer-disk-mounted = { $device } está montado en { $mount }
installer-disk-active-volume = { $disk } tiene un volumen activo ({ $kind } { $name }): desactivalo antes
installer-disk-fs-label = { $fstype } «{ $label }»
installer-install-not-a-disk = { $path } no es un disco que yo vea (nombrá el disco entero, como /dev/sda o /dev/nvme0n1, no una partición)
installer-disk-in-use = { $reason }: no se instala sobre un disco en uso (¿es el pendrive del que arrancaste?)
installer-disk-too-small = { $path } mide { $size } y hacen falta al menos { $needed }
installer-distro-arch-based = { $id } (derivada de Arch)
installer-distro-unknown = desconocida
installer-distro-unsupported = { $name } no es Arch Linux ni CachyOS ni una derivada: por ahora `fooos` solo instala ahí

## fooos usb: la ISO, la suma y la firma

installer-iso-arch-not-found = no encontré una ISO de Arch en sha256sums.txt
installer-iso-arch-no-sum = sha256sums.txt no trae la suma de la ISO
installer-iso-cachyos-no-sum = el archivo .sha256 de CachyOS no trae la suma de la ISO
installer-iso-download-failed = no pude bajar { $url } (curl terminó con código { $code })
installer-curl-cannot-run = no pude correr curl: { $error }
installer-iso-cachyos-not-found = no encontré la ISO de CachyOS en la página de descargas
installer-sha256-unexpected = sha256sum dio una respuesta que no entiendo
installer-sha256-failed = sha256sum falló (código { $code }) con { $file }
installer-sha256-cannot-run = no pude correr sha256sum: { $error }
installer-signature-invalid = la firma no es válida ({ $status })
installer-signature-unconfirmed = gpg no confirmó la firma
installer-signature-no-fingerprint = gpg no dio la huella de quien firmó
installer-signature-other-key = la firma es de otra clave ({ $signer }) y no de la esperada ({ $expected })
installer-cannot-write-key = no pude escribir la clave: { $error }
installer-gpg-import-failed = gpg no pudo importar la clave (código { $code })
installer-gpg-missing = no pude correr gpg (¿está instalado? en Arch: pacman -S gnupg): { $error }
installer-gpg-cannot-run = no pude correr gpg: { $error }

## fooos usb: el pendrive

installer-usb-input-closed = no hay con quién hablar (se cerró la entrada): pasá las opciones por la línea de comandos
installer-usb-choose-distro = ¿Qué querés instalar?
installer-usb-choose-device = Pendrives que veo (se borra TODO lo que tenga el que elijas):
installer-usb-cached = Ya hay una descarga en { $path }: verifico la suma…
installer-usb-sum-ok-cached = la suma coincide: no la bajo de nuevo
installer-usb-downloading = Bajando { $url } (retoma si se corta)…
installer-usb-step-download = Bajar la ISO
installer-usb-verifying = Verificando la suma…
installer-usb-sum-mismatch = la suma SHA-256 no coincide (esperada { $expected }, la descarga da { $got }); borré el archivo. Probá de nuevo
installer-usb-sum-ok = la suma coincide
installer-usb-no-signature = no pude bajar la firma ({ $url }): sin firma no escribo nada
installer-usb-signature-failed = la firma de la ISO no se pudo verificar: { $error }. No se escribió nada
installer-usb-signature-ok = firma verificada: la hizo la clave { $fingerprint }
installer-usb-writing = Escribiendo en { $target } (no lo saques)…
installer-usb-step-write = Escribir la ISO
installer-usb-checking = Comprobando que la copia quedó igual…
installer-usb-copy-mismatch = la copia en { $target } NO coincide con la ISO: no uses ese pendrive (probá de nuevo o con otro)
installer-usb-step-check = Comprobar la copia
installer-usb-plan-iso = ISO:     { $url }
installer-usb-plan-sum = suma:    { $sum }
installer-usb-plan-signature = firma:   { $fingerprint } (huella fijada en fooos)
installer-usb-plan-target = destino: { $target }
installer-usb-plan-no-target = destino: (sin elegir)
installer-usb-plan-steps = Pasos: bajar la ISO · verificar la suma · verificar la firma · confirmar con vos · desmontar el pendrive · escribir · comprobar la copia
installer-usb-yes-needs-device = con --yes hace falta --device: `fooos` nunca elige solo el disco que se borra
installer-usb-searching = Buscando la última ISO de { $distro }…
installer-usb-no-pendrive = no veo ningún pendrive (un disco USB o extraíble que no sea del sistema): enchufalo y probá de nuevo
installer-usb-pendrives-none = Pendrives que veo: ninguno
installer-usb-pendrives-seen = Pendrives que veo:
installer-usb-pick-with-device = (elegí uno con --device)
installer-usb-dry-run-done = (simulación: no se bajó ni se escribió nada)
installer-usb-wipe-warning = Se va a BORRAR TODO lo que hay en:
installer-usb-will-unmount = (se desmonta { $mount })
installer-usb-device-changed = el dispositivo cambió mientras confirmabas: empezá de nuevo
installer-usb-unmounting = Desmontando { $mount }…
installer-usb-step-unmount = Desmontar { $mount }
installer-usb-done =
    Listo: { $distro } { $version } está en { $path } ({ $size }).
    Arrancá la computadora desde ese pendrive. Cuando termines de instalar el sistema, `fooos setup` instala foo.

## El asistente de fooos install: las opciones

installer-agent-opencode-note = con el plugin de los foodies
installer-agent-desktop-app-note = app de escritorio
installer-agent-unofficial-note = no oficial (AUR)
installer-keymap-us = Inglés (Estados Unidos)
installer-keymap-la-latin1 = Español latinoamericano
installer-keymap-es = Español (España)
installer-keymap-br-abnt2 = Portugués (Brasil)
installer-keymap-pt-latin9 = Portugués (Portugal)
installer-keymap-de = Alemán
installer-keymap-fr = Francés
installer-keymap-it = Italiano
installer-keymap-uk = Inglés (Reino Unido)
installer-keymap-other = Otro…
installer-keymap-other-note = escribir el nombre
# @dynamic
installer-browser-zen-note = del AUR: se construye con makepkg al instalar
# @dynamic
installer-browser-qutebrowser-note = se maneja con el teclado
# @dynamic
installer-browser-epiphany-note = liviano
installer-editor-terminal-note = editor en la terminal
# @dynamic
installer-files-thunar-note = gestor de archivos gráfico, liviano
# @dynamic
installer-files-nautilus-note = gestor de archivos de GNOME
# @dynamic
installer-files-nemo-note = gestor de archivos de Cinnamon
# @dynamic
installer-files-yazi-note = gestor de archivos en la terminal
installer-editor-micro-note = editor en la terminal, fácil
installer-extra-service-note = se activa el servicio
installer-extra-sound = Sonido
installer-extra-sound-note = PipeWire con WirePlumber y PulseAudio
installer-extra-clipboard = Portapapeles y emojis
installer-extra-clipboard-note = copiar, pegar y escribir emojis
installer-extra-tmux-note = sesiones de terminal que siguen vivas al cerrar la ventana (Super + Enter)
installer-extra-fonts = Tipografías
installer-extra-fonts-note = emojis y la tipografía de foo (Roboto Flex, del AUR)
installer-extra-wallpaper-colors = Colores del fondo
installer-extra-wallpaper-colors-note = el tema sale de la imagen de fondo
installer-extra-video-wallpapers = Videos de fondo
installer-extra-test-notifications = Notificaciones de prueba
installer-extra-printers = Impresoras
installer-extra-bluetooth-tools = Herramientas de Bluetooth
installer-compositor-niri-note = queda configurado con foo (recomendado)
installer-compositor-hyprland-note = sin configurar: se te dice qué agregar
installer-compositor-none = Ninguno
installer-compositor-none-note = ya tenés uno o lo instalás después
installer-sudo-yes = Sí, con sudo
installer-sudo-yes-note = la cuenta de root queda bloqueada (recomendado)
installer-sudo-no-note = root queda activo con su propia contraseña
installer-sddm-no-note = seguís con tu forma de iniciar sesión (la consola, si no hay otra)
installer-sddm-yes = Sí, con el tema de foo
installer-sddm-yes-note = instala sddm y le pone el tema; después activalo con `sudo systemctl enable sddm`
installer-shell-note = con { $framework }
installer-prompt-foo = Prompt de foo
installer-prompt-foo-note = estilo «ys», como el de Taurus, con los colores de foo (cambian con el fondo)
installer-prompt-starship-note = con los mismos colores de foo

## El asistente de fooos install: las pantallas

installer-wizard-help-single = ↑↓ mover · Enter elegir · Esc volver
installer-wizard-help-multi = ↑↓ mover · Espacio marcar · Enter seguir · Esc volver
installer-wizard-help-text = Enter seguir · Esc volver
installer-wizard-language-title = Idioma
installer-wizard-language-help = El de foo y el de este instalador: al moverte, todo cambia de idioma. ↑↓ mover · Enter elegir · Esc salir
installer-wizard-keymap-title = Teclado
installer-wizard-keymap-help = Antes que nada, para que las contraseñas se escriban bien. ↑↓ mover · Enter elegir · Esc volver
installer-wizard-keymap-other-title = Teclado: otro
installer-wizard-keymap-other-help = El nombre del mapa de teclas (por ejemplo dvorak o es-cp850). Enter seguir · Esc volver
installer-wizard-compositor-title = Escritorio (compositor)
installer-wizard-terminal-title = Terminal
installer-wizard-shell-title = Shell (la línea de comandos)
installer-wizard-shell-help = Se instala de fondo oh-my-bash, oh-my-zsh u oh-my-fish. ↑↓ mover · Enter elegir · Esc volver
installer-wizard-prompt-title = Prompt
# @dynamic
installer-wizard-browsers-title = Navegadores
# @dynamic
installer-wizard-browsers-help = ↑↓ mover · Espacio marcar · Enter seguir (sin marcar ninguno, no se instala) · Esc volver
# @dynamic
installer-catalog-filemanagers-title = Gestores de archivos
# @dynamic
installer-catalog-media-title = Multimedia
# @dynamic
installer-catalog-office-title = Oficina (ArtCraft)
# @dynamic
installer-catalog-office-help = Apps libres de getartcraft.com, del AUR (paquetes de la comunidad). Casi todas están en desarrollo.
# @dynamic
installer-catalog-drivers-gpu-title = Drivers: gráficos
# @dynamic
installer-catalog-drivers-gpu-help = Lo detectado viene marcado. Los de 32 bits son para Steam y Wine.
# @dynamic
installer-catalog-drivers-cpu-title = Drivers: microcódigo del procesador
# @dynamic
installer-catalog-drivers-firmware-title = Drivers: firmware
# @dynamic
installer-catalog-drivers-firmware-help = WiFi, Ethernet, Bluetooth y GPU. Solo el de tu hardware, no los 12 subpaquetes de linux-firmware.
installer-wizard-files-title = Archivos y editores
installer-wizard-extras-title = Extras
installer-wizard-extras-help = Lo que foo aprovecha. ↑↓ mover · Espacio marcar · Enter seguir · Esc volver
installer-wizard-sddm-title = Pantalla de inicio de sesión (SDDM)
installer-wizard-sddm-help = El login gráfico con el robot de foo saludando. ↑↓ mover · Enter elegir · Esc volver
installer-wizard-agents-terminal-title = Agentes de IA · en la terminal
installer-wizard-agents-terminal-help = Con alguno se instala Engram (memoria) y se configura para ellos, y se enlazan las skills de foo. Espacio marcar · Enter seguir
installer-wizard-agents-desktop-title = Agentes de IA · aplicaciones de escritorio
installer-wizard-agents-desktop-help = Espacio marcar · Enter seguir (Gemini no tiene app de escritorio para Linux). Esc volver
installer-wizard-user-title = Usuario
installer-wizard-user-help = Minúsculas, números, _ y -. Enter seguir · Esc volver
installer-wizard-sudo-title = ¿El usuario puede administrar el sistema (sudo)?
installer-wizard-password-title = Contraseña del usuario
installer-wizard-password-help = No se muestra. Enter seguir · Esc volver
installer-wizard-password-again-title = Repetí la contraseña del usuario
installer-wizard-root-password-title = Contraseña de root
installer-wizard-root-password-help = Sin sudo, root es la forma de administrar. Enter seguir · Esc volver
installer-wizard-root-password-again-title = Repetí la contraseña de root
installer-wizard-hostname-title = Nombre de la máquina
installer-wizard-timezone-title = Zona horaria
installer-wizard-timezone-help = Escribí para buscar (por ejemplo «buenos») · ↑↓ mover · Enter elegir · Esc borra la búsqueda o vuelve
installer-wizard-locale-title = Idioma del sistema
installer-wizard-locale-help = El locale (fechas, números, mensajes de los programas). Escribí para buscar (por ejemplo «es_ar») · ↑↓ mover · Enter elegir · Esc borra la búsqueda o vuelve
installer-wizard-disk-title = Disco donde instalar (se borra TODO lo que tenga)
installer-wizard-disk-help = ↑↓ mover · Enter elegir · Esc volver. Todavía no se borra nada.
installer-wizard-summary-title = Resumen
installer-wizard-summary-help = Enter sigue con el plan completo y te pide escribir la ruta del disco · Esc volver
installer-wizard-invalid-keymap = no es un mapa de teclas válido
installer-wizard-invalid-user = no es válido: minúsculas, números, _ y - (hasta 32), y no uno que ya exista, como root
installer-wizard-invalid-hostname = no es válido: minúsculas, números y guiones, hasta 32
installer-wizard-no-match = no hay nada que coincida: borrá la búsqueda (Retroceso)
installer-wizard-no-timezone = esa zona horaria no existe
installer-wizard-no-disk = no hay ningún disco libre donde instalar
installer-wizard-password-mismatch = no coinciden: escribilas de nuevo
installer-wizard-frame-title = fooos install · paso { $current } de { $total }
installer-wizard-no-options = No hay opciones.
installer-wizard-search = Buscar: { $filter }_
installer-wizard-search-count = ({ $position } de { $total })
installer-wizard-no-results = Nada coincide con lo que escribiste.

## El asistente de fooos install: el resumen

installer-summary-agents-none = Agentes IA:  ninguno
installer-summary-agents = Agentes IA:  { $agents }
installer-summary-disk = Disco:       { $disk }  (SE BORRA TODO)
installer-summary-user-sudo = Usuario:     { $user } · con sudo
installer-summary-user-no-sudo = Usuario:     { $user } · SIN sudo (root con su contraseña)
installer-summary-language = Idioma:      { $language }
installer-summary-machine = Máquina:     { $hostname } · { $locale } · teclado { $keymap } · zona { $timezone }
installer-summary-desktop = Escritorio:  foo con { $compositor } · terminal { $terminal } · shell { $shell } · prompt { $prompt }
installer-summary-apps-none = Apps:        ninguna
installer-summary-apps = Apps:        { $apps }
installer-summary-login-sddm = Login:       SDDM con el tema de foo
installer-summary-login-default = Login:       el de siempre
installer-summary-nothing-changed = Todavía no se cambió nada. Lo que sigue muestra todos los pasos y te pide escribir la ruta del disco antes de empezar.
