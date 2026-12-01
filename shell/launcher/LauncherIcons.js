// Los íconos de trazo del lanzador, copiados de los `<svg>` de los artboards «Launcher» y
// «LauncherInstall» (grilla de 24×24). Los círculos y rectángulos redondeados se pasan a trazados para
// dibujarlos con PathIcon. i18n: no (trazados, no textos).
.pragma library

function circle(cx, cy, r) {
    return "M" + (cx - r) + " " + cy + "a" + r + " " + r + " 0 1 0 " + (2 * r) + " 0a" + r + " " + r + " 0 1 0 " + (-2 * r) + " 0";
}

function rect(x, y, w, h, r) {
    return "M" + (x + r) + " " + y + "h" + (w - 2 * r) + "a" + r + " " + r + " 0 0 1 " + r + " " + r
        + "v" + (h - 2 * r) + "a" + r + " " + r + " 0 0 1 " + (-r) + " " + r
        + "h" + (-(w - 2 * r)) + "a" + r + " " + r + " 0 0 1 " + (-r) + " " + (-r)
        + "v" + (-(h - 2 * r)) + "a" + r + " " + r + " 0 0 1 " + r + " " + (-r) + "z";
}

// La lupa del campo de búsqueda.
var search = circle(11, 11, 7) + "M20 20l-3.5-3.5";

// Las pestañas. «Aplicaciones» tiene las esquinas redondeadas en «Launcher» y rectas en
// «LauncherInstall» (con cuatro pestañas).
var tabs = {
    apps: rect(4, 4, 6, 6, 1.5) + rect(14, 4, 6, 6, 1.5) + rect(4, 14, 6, 6, 1.5) + rect(14, 14, 6, 6, 1.5),
    appsDense: "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z",
    emoji: circle(12, 12, 9) + "M8 14s1.5 2 4 2 4-2 4-2M9 9h.01M15 9h.01",
    packages: "M21 8l-9-5-9 5 9 5 9-5zM3 8v8l9 5 9-5V8M12 13v8",
    clipboard: "M9 4h6v3H9zM7 5H5v16h14V5h-2M8 12h8M8 16h5",
    // Las de `launcher.extras` (no están en el diseño): las de la barra (IconPaths.js).
    windows: "M3 5h18v14H3zM3 9h18",
    files: "M3 6a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"
};

// Las entradas del portapapeles.
var clip = {
    text: "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
    code: "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
    image: "M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 6",
    color: "M12 3a9 9 0 1 0 0 18M12 3v18"
};

// La instalación: el paquete, «listo», el candado y la llave del campo de contraseña.
var pkg = "M21 8l-9-5-9 5 9 5 9-5zM3 8v8l9 5 9-5V8M12 13v8";
var check = "M5 12l5 5 9-9";
var lock = rect(5, 11, 14, 10, 2) + "M8 11V7a4 4 0 0 1 8 0v4";
var key = circle(8, 15, 4) + "M10.8 12.2L20 3M17 6l3 3M14 9l2 2";
