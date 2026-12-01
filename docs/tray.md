# Bandeja del sistema

Los íconos de las aplicaciones que se quedan abiertas (Discord, Steam, un cliente de sincronización...) aparecen en la barra, entre los mini-foodies y las pastillas. Decisiones: [ADR 0022 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0022-bandeja-del-sistema.md).

- **Clic izquierdo:** la acción principal de la aplicación (abrir su ventana, por ejemplo).
- **Clic derecho:** su menú. Un clic en una entrada la ejecuta y cierra el menú; `Esc` o un clic afuera lo cierran. Los submenús se abren con un clic y se vuelve con «Atrás».
- **Clic del medio:** la acción secundaria. **Rueda:** se la pasa a la aplicación (por ejemplo, cambiar el volumen).
- **Pasar el mouse:** un cartelito con el nombre de la aplicación.
- Un punto de color en el ícono quiere decir que la aplicación **pide atención**. Los íconos que la aplicación marca como pasivos no se muestran.

Algunas aplicaciones (las hechas con `libayatana-appindicator`) no responden al clic izquierdo: usá el derecho.

## Apagarla

```sh
foo config set tray.enabled false   # no muestra ningún ícono; las aplicaciones siguen igual
```

## Lo que no hace

- **No se maneja desde la terminal**: no hay `foo tray`. Es una excepción a «todo pasa por `foo`», explicada en el ADR 0022.
- No colapsa los íconos si hay muchos.
- No soporta las bandejas viejas de X11 (XEmbed); para esas hace falta `xembedsniproxy`.
