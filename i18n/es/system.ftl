# Textos de system (ver la tabla de la skill foo-i18n).

## Herramientas externas

system-tool-missing = falta { $tool } ({ $what })
system-tool-failed = { $tool } no pudo completar la operación
system-tool-timeout = { $program } no respondió a tiempo

## Bluetooth

system-bluetooth-no-adapter = no hay un adaptador Bluetooth (BlueZ) que responda
system-bluetooth-no-paired-device = no hay un dispositivo emparejado llamado { $name }
system-bluetooth-ambiguous-device = hay varios dispositivos llamados { $name }: usá la dirección

## Brillo

system-brightness-no-device = no hay una pantalla con brillo regulable (/sys/class/backlight está vacío)
system-brightness-write-failed = no pude cambiar el brillo: no se puede escribir en { $path } ({ $error })
system-brightness-both-failed = no pude cambiar el brillo: logind no pudo ({ $logind_error }); tampoco se puede escribir en { $path } ({ $error })

## Monitores externos (DDC/CI)

# Lo que hace falta para regular el brillo de los monitores externos (va entre paréntesis después de «falta ddcutil»).
system-ddc-requirement = brillo de monitores externos por DDC/CI: instalalo y cargá el módulo i2c-dev
system-ddc-no-brightness = el monitor { $id } no informó su brillo

## Eventos del calendario

system-events-create-dir-failed = no pude crear { $path }: { $error }
system-events-serialize-failed = no pude guardar los eventos: { $error }
system-events-write-failed = no pude escribir { $path }: { $error }
system-events-save-failed = no pude guardar { $path }: { $error }
system-events-place-too-long = el lugar tiene que tener hasta { $max } caracteres, sin símbolos de control
system-events-notes-too-long = las notas tienen que tener hasta { $max } caracteres, sin símbolos de control
system-events-invalid-end-time = la hora de fin es HH:MM (llegó { $value })
system-events-end-without-start = para poner una hora de fin hace falta la de inicio
system-events-end-before-start = el evento tiene que terminar después de empezar (el mismo día)
system-events-invalid-title = el título tiene que tener de 1 a { $max } caracteres
system-events-invalid-date = la fecha es AAAA-MM-DD (llegó { $value })
system-events-invalid-time = la hora es HH:MM (llegó { $value })
system-events-too-many = { $max ->
    [one] ya hay { $max } evento propio (el máximo)
   *[other] ya hay { $max } eventos propios (el máximo)
}
# El título de un evento de un .ics que no tiene.
system-events-untitled = (sin título)

## Reproductores (MPRIS)

system-media-empty-player-name = el nombre del reproductor está vacío
system-media-player-not-found = no hay un reproductor que se llame «{ $name }» (los que hay: { $players })
system-media-player-not-found-none = no hay un reproductor que se llame «{ $name }» (no hay ninguno abierto)
system-media-player-ambiguous = «{ $name }» es ambiguo: coincide con { $players }
system-media-no-session-bus = no hay bus de sesión de D-Bus: { $error }
system-media-connect-failed = no pude conectarme a { $address }: { $error }
system-media-players-not-responding = los reproductores no contestan
system-media-no-player = no hay ningún reproductor abierto
system-media-player-timeout = { $player } no contestó
system-media-cannot-play-pause = { $player } no puede reproducir ni pausar ahora
system-media-cannot-play = { $player } no puede reproducir ahora
system-media-cannot-pause = { $player } no puede pausar ahora
system-media-cannot-next = { $player } no puede pasar a la siguiente ahora
system-media-cannot-previous = { $player } no puede volver a la anterior ahora
system-media-cannot-seek = { $player } no puede saltar a otra parte ahora
system-media-cannot-shuffle = { $player } no puede cambiar el aleatorio (no lo admite)
system-media-cannot-loop = { $player } no puede cambiar la repetición (no la admite)
system-media-cannot-volume = { $player } no puede cambiar el volumen (no lo admite)
system-media-cannot-raise = { $player } no puede traer su ventana al frente ahora
system-media-talk-failed = no pude hablar con { $player }: { $error }
system-media-position-failed = no pude leer la posición de { $player }: { $error }
system-media-command-rejected = { $player } rechazó la orden: { $error }
system-media-property-rejected = { $player } rechazó el cambio de { $property }: { $error }

## Red

system-network-missing-ssid = falta el nombre de la red
system-network-no-active-wifi = no hay una conexión Wi-Fi activa
system-network-saved-not-found = no hay una red guardada llamada { $name }
system-network-saved-ambiguous = hay varias redes guardadas llamadas { $name }: usá el UUID

## Mezclador de audio

system-audio-device-not-found = no hay una salida ni una entrada de audio { $device }

## Emparejamiento Bluetooth

system-pairing-authentication-failed = falló la autenticación (¿PIN incorrecto?)
system-pairing-rejected = el dispositivo rechazó el emparejamiento
system-pairing-device-timeout = se agotó el tiempo esperando al dispositivo
system-pairing-already-paired = el dispositivo ya está emparejado
system-pairing-in-progress = ya hay un emparejamiento en curso
system-pairing-connection-failed = no se pudo conectar con el dispositivo (¿está en modo de emparejamiento y cerca?)
system-pairing-adapter-not-ready = el adaptador Bluetooth no está listo
system-pairing-dbus-unavailable = no pude conectar con D-Bus
system-pairing-bluetooth-off = el Bluetooth está apagado: encendelo primero
system-pairing-target-already-paired = { $name } ya está emparejado
system-pairing-target-not-seen = no vi ningún dispositivo llamado { $name }: poné el dispositivo en modo de emparejamiento y buscá de nuevo
system-pairing-pin-required = el dispositivo pide un PIN
system-pairing-timeout = se agotó el tiempo esperando el emparejamiento

## Clima (Open-Meteo)

# El estado del clima según el código WMO que manda Open-Meteo (va en la tarjeta del clima).
system-weather-clear = Despejado
system-weather-mainly-clear = Mayormente despejado
system-weather-partly-cloudy = Parcialmente nublado
system-weather-overcast = Nublado
system-weather-fog = Niebla
system-weather-drizzle = Llovizna
system-weather-freezing-drizzle = Llovizna helada
system-weather-rain-light = Lluvia débil
system-weather-rain = Lluvia
system-weather-rain-heavy = Lluvia fuerte
system-weather-freezing-rain = Lluvia helada
system-weather-snow = Nieve
system-weather-showers = Chaparrones
system-weather-snow-showers = Nevadas
system-weather-storm = Tormenta
system-weather-storm-hail = Tormenta con granizo
system-weather-unknown = Sin datos
system-weather-bad-reply = Open-Meteo dio una respuesta que no entiendo: { $reason }
system-weather-no-city = no hay ciudad para el clima: elegila con foo weather set-city <ciudad>
system-weather-city-not-found = Open-Meteo no encontró ningún lugar llamado «{ $text }»
system-weather-search-invalid = escribí el nombre de una ciudad (hasta { $max } caracteres, en una línea)

## Perfil de energía

system-power-profile-invalid = el perfil es { $valid } (llegó «{ $value }»)
system-power-profile-unsupported = este equipo no ofrece el perfil { $value }

## Luces RGB

system-rgb-requirement = las luces RGB: instalá el paquete openrgb
system-rgb-invalid-color = el color va en hexadecimal, RRGGBB (llegó «{ $value }»)
system-rgb-invalid-brightness = el brillo es un número de 0 a 100 (llegó «{ $value }»)
system-rgb-not-found = no hay ningún componente con luces «{ $device }» (mirá `foo rgb`)
system-rgb-not-controllable = «{ $device }» se detectó, pero no se puede controlar: OpenRGB no lo reconoce
system-rgb-unknown-mode = «{ $device }» no tiene el modo «{ $mode }»; tiene: { $modes }
system-rgb-no-permission = no hay permiso para escribir { $path }
