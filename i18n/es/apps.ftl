# Textos de apps (ver la tabla de la skill foo-i18n).

## Aplicaciones

apps-app-not-found = no hay una aplicación llamada { $name }
apps-app-ambiguous = hay varias aplicaciones llamadas { $name }: usá el identificador

## Lanzar

apps-launch-no-command = { $app } no tiene un comando para ejecutar
apps-launch-app-needs-terminal = { $app } necesita un terminal y no encontré ninguno
apps-launch-missing-command = falta el comando
apps-launch-needs-terminal = hace falta un terminal y no encontré ninguno
apps-launch-path-not-found = no existe { $path }
apps-launch-spawn-failed = no pude lanzar { $program }: { $error }
apps-launch-no-terminal = no encontré ningún terminal (instalá uno: kitty, foot, alacritty...)
apps-launch-program-not-found = { $program } no está instalado (o no está en el PATH)

## Emojis

apps-emoji-unknown = { $emoji } no es un emoji conocido
apps-emoji-no-wl-copy = no encontré wl-copy: instalá wl-clipboard
apps-edit-no-wtype = no encontré wtype: instalalo para copiar, pegar y cortar con los atajos de foo
apps-edit-wtype-failed = wtype no pudo mandar las teclas a la ventana
apps-emoji-run-failed = no pude ejecutar { $program }: { $error }
apps-emoji-clipboard-write-failed = no pude escribir en el portapapeles
apps-emoji-clipboard-write-error = no pude escribir en el portapapeles: { $error }
apps-emoji-copy-failed = { $program } no pudo copiar al portapapeles
apps-emoji-typed-not-copied = se escribió en la ventana, pero no se pudo copiar al portapapeles
# $reason es lo que dijo wtype (viene en el idioma de wtype).
apps-emoji-type-failed-copied = no pude escribir el emoji en la ventana: { $reason }; el emoji quedó copiado: pegalo con Ctrl+V
apps-emoji-no-wtype-copied = no encontré wtype: instalalo para pegar el emoji directo en la ventana; el emoji quedó copiado: pegalo con Ctrl+V
apps-emoji-wtype-failed = wtype terminó con error
apps-emoji-wtype-timeout = wtype no respondió

## Ayudante privilegiado del AUR

apps-broker-empty-request = pedido vacío
apps-broker-request-not-allowed = { $request } no es un pedido permitido
apps-broker-invalid-package-names = los nombres de paquete no son válidos
apps-broker-path-without-folder = ruta sin carpeta
apps-broker-unsafe-folder = { $path } tiene que ser una carpeta del usuario que autorizó, sin permisos de escritura para otros
apps-broker-incomplete-response = el ayudante no terminó su respuesta

## Lanzador

apps-launcher-no-emoji-font = No hay una fuente de emojis instalada (por ejemplo noto-fonts-emoji): se ven como cuadros.
apps-launcher-packages-unavailable = La búsqueda de paquetes no está disponible.
apps-launcher-no-windows = No hay ventanas abiertas que coincidan.
# $key es la clave de configuración que la enciende.
apps-launcher-files-disabled = La búsqueda de archivos está apagada ({ $key }).
apps-launcher-files-indexing = Indexando archivos…
apps-launcher-files-too-short = Escribí al menos dos letras para buscar archivos.
apps-launcher-files-none = No se encontraron archivos.
apps-launcher-command-empty = Escribí un comando para ejecutarlo.
apps-launcher-command-title = Ejecutar: { $command }
apps-launcher-command-in-terminal = dentro de un terminal
apps-launcher-command-in-background = en segundo plano
apps-launcher-window-app-workspace = { $app_id } · workspace { $workspace }
apps-launcher-window-workspace = workspace { $workspace }
apps-launcher-tag-installed = instalado
apps-launcher-tag-repo = Repo
apps-launcher-clipboard-unavailable = Para ver el historial del portapapeles instalá cliphist (y que guarde lo que copiás con wl-paste --watch cliphist store).
apps-launcher-clipboard-empty = El historial del portapapeles está vacío.
apps-launcher-clipboard-none = Nada del portapapeles coincide.
apps-launcher-clip-text = Texto
# $dimensions son las medidas de la imagen (1920×1080).
apps-launcher-clip-image = Imagen · { $dimensions }
apps-launcher-clip-image-plain = Imagen
# $format es el formato (PNG) y $size el tamaño (241 KiB): cliphist no guarda el nombre del archivo.
apps-launcher-clip-image-title = Imagen { $format } de { $size }

## Portapapeles

apps-clipboard-invalid-id = { $id } no es una entrada del portapapeles
apps-clipboard-no-cliphist = no encontré cliphist: instalalo para tener historial del portapapeles
apps-clipboard-failed = no pude usar el historial del portapapeles: { $error }
apps-clipboard-not-found = no hay una entrada { $id } en el historial del portapapeles

## Paquetes: búsqueda

apps-packages-query-too-short = { $count ->
    [one] Escribí el nombre de un paquete.
   *[other] Escribí el nombre de un paquete (al menos { $count } letras).
}
apps-packages-no-manager-or-flatpak = No encontré un gestor de paquetes que foo soporte (pacman, apt, dnf, zypper o flatpak).
apps-packages-query-failed = No se pudo consultar { $manager }.
apps-packages-query-manager-failed = No se pudo consultar el gestor.
apps-packages-query-aur-failed = No se pudo consultar el AUR.
apps-packages-query-flatpak-failed = No se pudo consultar Flatpak.
apps-packages-aur-unavailable = El AUR no está disponible (falta yay o paru).

## Paquetes: de dónde se instala

apps-packages-aur-and-flatpak = { $aur } y { $flatpak } no se pueden combinar
apps-packages-aur-only-arch = el AUR solo existe en Arch Linux y derivadas
apps-packages-no-flatpak = no encontré flatpak
apps-packages-no-manager = no encontré un gestor de paquetes que foo soporte (pacman, apt, dnf o zypper)

## Paquetes: instalación (notificaciones y terminal)

apps-install-installing-title = Instalando { $name }…
apps-install-may-ask-password = Puede pedirte la contraseña.
apps-install-installed-title = { $name } instalado
apps-install-done = Listo.
apps-install-done-aur = Instalado desde el AUR (sin revisar el PKGBUILD).
apps-install-failed-title = No se pudo instalar { $name }
apps-install-see-log = Mirá el registro: { $path }
apps-install-not-authorized = No se autorizó la instalación.
apps-install-authorization-timeout = Se agotó el tiempo de la autorización.
apps-install-aur-needs-helper = Instalar del AUR necesita yay o paru.
apps-install-done-press-enter = Listo. Enter para cerrar.
apps-install-press-enter = Enter para cerrar.

## Quitar paquetes en segundo plano

apps-remove-removing-title = Quitando { $name }…
apps-remove-removed-title = { $name } quitado
apps-remove-done = Se quitó del sistema.
apps-remove-failed-title = No se pudo quitar { $name }
