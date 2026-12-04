# Luces RGB

Ajustes › RGB (con `settings.extra_pages`) y `foo rgb` muestran los componentes con luces de la máquina y les cambian el modo, el color y el brillo. Decisiones: [ADR 0040](adr/0040-rgb-lighting.md).

```sh
foo rgb                                   # lo detectado (--json para scripts)
foo rgb set 'openrgb:ASRock Polychrome USB' --mode Static --color FF0000 --brightness 60
foo rgb set kernel:rgb:kbd_backlight --color 00AAFF
foo rgb apply                             # vuelve a aplicar lo guardado
foo rgb forget                            # borra lo guardado (no se aplica más al arrancar)
```

## Qué se detecta y qué se controla

| Fuente | Qué es | ¿Se controla? |
|---|---|---|
| OpenRGB (`openrgb --list-detailed`, 1.0 o más nuevo) | Placas madre, RAM, placas de video, ventiladores y AIO, tiras, teclados, mouses… | Sí: modo, colores y brillo |
| Kernel (`/sys/class/leds`, multicolor) | El teclado de muchas notebooks | Sí: color y brillo, si hay permiso para escribir |
| USB (`/sys/bus/usb/devices`) | Fabricantes de RGB conocidos | No: se muestra con el motivo (`backend-missing`: falta OpenRGB; `not-listed`: OpenRGB no lo reconoce o no tiene permiso) |

## Para que ande

- **OpenRGB**: `foo package install openrgb` (o el botón «Instalar» de la página). Trae reglas de udev que le dan permiso al usuario: se aplican al reiniciar o al volver a enchufar.
- **RAM y placas de video**: van por I2C; OpenRGB necesita el módulo `i2c-dev` (`echo i2c-dev | sudo tee /etc/modules-load.d/i2c-dev.conf`). La página avisa si no hay `/dev/i2c-*`.
- **Rápido**: `food` deja corriendo el servidor de OpenRGB (`openrgb --server`), así cada llamada contesta enseguida (0,04 s). Sin él, cada llamada revisa todo el hardware (en la máquina de desarrollo, con la RAM por I2C, 25 s). Recién encendida la máquina, el servidor tarda unos 20 s en encontrar todo. Con `openrgb --server` corriendo (o la app abierta), el CLI le habla a él.
- `FOO_OPENRGB` cambia el programa (lo usan las pruebas).

## Lo guardado

Cada `foo rgb set` suma lo elegido a `~/.config/foo/rgb.json` (junto a `config.json`; con `FOO_CONFIG`, junto a ese archivo). `food` lo vuelve a aplicar al arrancar (esperando hasta 90 s a que OpenRGB los encuentre), solo a los componentes que siguen estando. Si falla, lo dice en su registro (`food: las luces RGB: …`).
