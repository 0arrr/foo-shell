# 0021 — Los pesos de Roboto Flex van por nombre de estilo

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

Todas las comparaciones con los artboards tenían la misma diferencia: la letra, porque Roboto Flex no estaba instalada. La persona dejó bajarla. Con ella, la UI de foo se veía distinta del diseño en los pesos: Roboto Flex es una letra **variable** (un solo archivo con el eje `wght`), y Qt 6.12, con `font.weight`, dibuja la instancia Regular y, de 600 para arriba, la engrosa a la fuerza. Un 500 (Medium) salía como 400 y un 700 (Bold) mucho más grueso que en el navegador. Pedido por nombre de estilo (`font.styleName: "Bold"`), Qt sí usa la instancia que corresponde; con `font.variableAxes` también, pero si además hay `font.weight` lo engrosa de nuevo.

## Decisión

- `shell/Fonts.qml` suma `Fonts.weight(w)` y `Fonts.style(w)`: con Roboto Flex el número queda en Normal y el peso va por el nombre del estilo (Thin … Black); con otra letra (Roboto, la del sistema), al revés.
- Todo texto de la shell que pide un peso usa las dos: `font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)`. Los `Label` propios (barra, Ajustes) lo hacen adentro, así que sus usos no cambian.
- El tema de SDDM (`sddm/foo/Main.qml`) hace lo mismo con funciones propias (no ve el módulo de la shell).
- `tools/with-fonts.sh <carpeta> <comando>` corre las hojas y el render de los artboards con una carpeta de letras extra, sin instalarlas en el sistema.

## Consecuencias

- Con Roboto Flex instalada, la UI pesa lo mismo que el diseño; sin ella, nada cambia.
- Un texto nuevo con `font.weight` suelto se verá mal con Roboto Flex: hay que usar las funciones de `Fonts`.
- El reloj del greeter que se dibuja en un Canvas (`ctx.font`) no puede pedir un estilo: con Roboto Flex el Light sale Regular.
- Roboto Flex se instala del AUR, como decidió la persona: el paquete `ttf-roboto-flex` (la letra de Google, versión 3.200) va en `optdepends` del paquete de foo y entre las tipografías del asistente de `fooos install` (`aur:ttf-roboto-flex`). Con `fooos setup` en un sistema que ya existe hay que instalarlo a mano. No se depende de él con `depends`, porque `makepkg -s` y `pacman` no resuelven paquetes del AUR.

## Cómo se probó

- Una hoja chica con Bold, Medium y Regular por número, por nombre de estilo y por eje: solo el nombre de estilo (o el eje sin `weight`) coincide con el navegador.
- Todas las hojas (`topbar`, `settings`, `power`, `launcher`, `notify`, `dock-lock`, `greeter` y los foodies) con Roboto Flex vía `tools/with-fonts.sh`, sin errores, y comparadas con los artboards renderizados con la misma letra: ahora coinciden los pesos y los anchos de los textos; queda 1 px de diferencia en el alto de algunos renglones. Las comparaciones están en `docs/media/roboto-flex/`.
- Quickshell real en el niri anidado y aislado con Roboto Flex (vía `tools/with-fonts.sh`): la barra y las 14 páginas de Ajustes, sin errores en el log (`docs/media/roboto-flex/real-*.png`).
- **No se probó:** Roboto Flex instalada en el sistema de verdad, ni el greeter en SDDM con ella.
