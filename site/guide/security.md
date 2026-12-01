---
titulo: Seguridad y decisiones
nav: Seguridad
orden: 9
resumen: Las decisiones de seguridad de foo: qué hace el instalador para no costar datos, por qué instalar del AUR pide dos contraseñas, y qué nunca hace el programa.
---

# Seguridad y decisiones

foo toca cosas delicadas (instala paquetes, escribe discos, maneja contraseñas). Esta página junta **qué se decidió para que eso no cueste un susto**, y qué se descartó a propósito. Cada punto tiene su decisión completa (ADR) en el repositorio.

## Lo que foo nunca hace

- **No pisa la configuración de tu compositor sin copia.** En niri, `fooos setup` agrega los archivos de foo al final de tu `config.kdl` y comenta (no borra) los atajos tuyos que usan las mismas teclas, después de guardar el original en `config.kdl.foo-backup` ([ADR 0005](../../docs/adr/0005-niri-config-from-this-machine.md)). La de Hyprland no la toca: te da un fragmento para pegar.
- **No pone contraseñas en argumentos.** Una contraseña en la línea de comandos queda a la vista en la lista de procesos. `foo network wifi connect --password-stdin` y `fooos install --password-stdin` la leen de la entrada, y el instalador se la pasa a `chpasswd` por la entrada estándar (ni se muestra en pantalla ni en los mensajes de depuración).
- **No elige solo el disco que se borra.** Con `--yes` los comandos de `fooos` exigen `--device` o `--disk`.
- **No copia código con licencia incompatible.** foo es MIT. Se inspira en el diseño de otras shells (Serpantinum, Omarchy, Taurus), pero no copia código de las que tienen licencias que no lo permiten.
- **Los hooks de los agentes no frenan nada:** siempre terminan con código 0 (ver [la terminal y los agentes](cli-and-agents.md)).

## Instalar del AUR: dos contraseñas, no una

Instalar un paquete del AUR con un ayudante normal pide la contraseña unas cinco veces. foo la baja a **dos** con un ayudante privilegiado, y **solo si `foo` está en un lugar que únicamente root puede modificar** (`/usr/bin`, donde lo deja el paquete). Si `foo` estuviera en tu carpeta personal, cualquier programa tuyo podría reemplazarlo y el `pkexec` lo correría como root, así que foo desconfía y vuelve a pedir una contraseña por cada paso ([ADR 0015 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0015-ayudante-privilegiado-del-aur.md)).

**Una sola contraseña se descartó a propósito:** exigiría que el ayudante acepte el `pacman -U` sin preguntar, y eso dejaría que el código de una compilación del AUR instale archivos propios como root.

## El instalador `fooos`

| Qué | Cómo se protege |
|---|---|
| **Las ISO** | Suma SHA-256 **y firma PGP**, contra una huella fijada dentro del programa y la clave pública guardada en el repositorio: no se confía en lo que diga la red. Una ISO sin firma, con firma mala o de otra clave se rechaza ([ADR 0038 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0038-fuos-usb.md)). |
| **Qué disco se borra** | `fooos usb` solo acepta discos extraíbles o USB que no sean del sistema; `fooos install`, discos enteros **que no estén en uso**. Se muestra qué tiene cada uno y hay que **escribir su ruta** para confirmar. Se vuelve a mirar justo antes de escribir. |
| **Cuándo corre** | `fooos install` solo desde un live ISO, en UEFI y como root. En un sistema instalado se niega ([ADR 0039 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0039-fuos-install.md)). |
| **La cuenta de root** | Queda **bloqueada**: el usuario que creás usa `sudo`. |
| **Lo temporal** | Un `sudo` sin contraseña que se usa un rato durante la instalación se borra siempre, **también si algo falla**. |
| **La copia al pendrive** | Se comprueba con `cmp` contra la ISO: un pendrive defectuoso no pasa desapercibido. |
| **Ensayos** | `--dry-run` muestra todo sin cambiar nada. |

## La interfaz y el daemon

- La interfaz **solo dibuja**: nunca habla con un compositor ni hace cambios por su cuenta; le pide todo a `food`, que usa los mismos comandos que vos.
- Los valores inválidos de la configuración se rechazan **sin escribir nada**.
- El contrato JSON no se rompe sin una decisión escrita: lo que hoy usa un script mañana sigue funcionando.

## Cómo se decide

Cada decisión de arquitectura queda en un **ADR**: el contexto, qué se decidió, las consecuencias y **cómo se probó, incluido lo que no se probó**. Son [más de cuarenta](../../docs/adr/index.md) y se leen de corrido como la historia del proyecto.

> **Una honestidad necesaria:** el instalador se probó con las ISO oficiales en máquinas virtuales, no en hardware real. Hasta que alguien lo pruebe en una máquina de verdad, tratalo como software nuevo: usá siempre `--dry-run` primero y tené respaldo de lo que no querés perder.
