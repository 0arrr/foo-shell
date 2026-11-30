# Inicio de sesión (SDDM)

foo trae un tema para SDDM con la misma tarjeta, los mismos colores y el mismo Robotín que la [bienvenida](welcome.md): luces que flotan al fondo, el reloj arriba a la derecha, y en el centro Robotín (el foodie principal), el usuario, la contraseña y la sesión (niri, Hyprland...). Robotín **saluda** al llegar (`hello`, después queda en `idle`) y **reacciona**: piensa mientras se comprueba la contraseña (`thinking`), se asusta si falla (`error`; el borde se pone rojo) y festeja al entrar (`done`). Decisiones: [ADR 0051](adr/0051-tema-de-sddm.md).

## Instalar y activar

Con el paquete `foo-shell` (y `sddm` instalado):

```sh
foo-sddm enable      # instala el tema «foo», lo pone en SDDM y le copia tus colores (pide sudo)
foo-sddm status      # qué tema tiene SDDM
foo-sddm sync        # vuelve a copiar los colores si cambiaste el tema de foo
foo-sddm disable     # vuelve al tema que había antes
```

`fooos install` lo pregunta en el asistente («Pantalla de inicio de sesión (SDDM)», por defecto «No»; también `fooos install --sddm`). `fooos setup --sddm` hace las dos cosas: instala `sddm` y corre `foo-sddm enable`. También habilita `sddm.service` (con `-f`, así reemplaza a otro gestor de inicio de sesión que hubiera) para que arranque al reiniciar; con `--skip-units` no lo hace desde `fooos setup`, pero `fooos install` lo habilita igual dentro del sistema nuevo.

Desde el repositorio, sin el paquete, `sudo sh packaging/bin/foo-sddm enable` usa `sddm/foo/`. El cambio se ve en el próximo inicio de sesión (o al reiniciar `sddm`).

## Los colores

SDDM corre como otro usuario y no puede leer `~/.config/foo`. Por eso el tema trae los colores de foo en `theme.conf` y `foo-sddm sync` copia **tu** tema (`foo theme`, también el que sale del fondo de pantalla) a `theme.conf.user`, que SDDM lee encima. No se actualiza solo: después de `foo theme set …` o de cambiar el fondo, corré `foo-sddm sync`.

## Cómo cambia la configuración de SDDM

- Escribe `/etc/sddm.conf.d/10-foo.conf` con `Current=foo`.
- Si `/etc/sddm.conf` ya fija un `Current=` (el archivo principal gana sobre `conf.d`), lo cambia ahí y guarda el tema anterior en `/etc/sddm.conf.d/10-foo.previous` para `disable`.
- No toca nada más (compositor del greeter, sesión por defecto, usuarios).

## Probarlo sin reiniciar

```sh
sddm-greeter-qt6 --test-mode --theme sddm/foo
```

(en una sesión Wayland; con usuarios y sesiones de mentira). `foo-sddm` también se puede ensayar sin tocar el sistema con `FOO_SDDM_ROOT=/tmp/raiz`.

## Código

`sddm/foo/` (`Main.qml`, `theme.conf`, `metadata.desktop`, y `Foodie.qml` y `FoodieDraw.js`: una copia del motor de los foodies de `shell/foodies/`, porque SDDM carga la carpeta sola; una prueba de `foo-config` avisa si se desfasan) y `packaging/bin/foo-sddm`.
