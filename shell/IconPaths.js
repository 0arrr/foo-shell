// Los íconos de la UI: trazados SVG en una grilla de 24×24, dibujados con trazo de 2 px, puntas y
// uniones redondeadas (como los del diseño, docs/adr/0007-material-3-base.md). Los que están en el
// canvas de diseño (Settings, Topbar, NotifyOSD, Main, Launcher, Greeter, DockShotLock) se copiaron
// tal cual; los demás siguen el mismo estilo. Se dibujan con Icon.qml.
//
// Un ícono nuevo: un nombre en inglés (kebab-case) y su trazado. Un punto es `h.01` (el trazo
// redondeado lo vuelve un punto). Para círculos y rectángulos redondeados están `circle` y `rect`.
.pragma library

function circle(cx, cy, r) {
    return "M" + (cx - r) + " " + cy + "a" + r + " " + r + " 0 1 0 " + 2 * r + " 0a" + r + " " + r
        + " 0 1 0 " + -2 * r + " 0";
}

function rect(x, y, w, h, r) {
    return "M" + (x + r) + " " + y + "h" + (w - 2 * r) + "a" + r + " " + r + " 0 0 1 " + r + " " + r
        + "v" + (h - 2 * r) + "a" + r + " " + r + " 0 0 1 " + -r + " " + r + "h" + -(w - 2 * r)
        + "a" + r + " " + r + " 0 0 1 " + -r + " " + -r + "v" + -(h - 2 * r) + "a" + r + " " + r
        + " 0 0 1 " + r + " " + -r + "z";
}

const WIFI = ["M2 8.8a15 15 0 0 1 20 0", "M5 12.5a10 10 0 0 1 14 0", "M8.5 16a5 5 0 0 1 7 0", "M12 19.5h.01"];
const SPEAKER = "M11 5L6 9H2v6h4l5 4V5z";
const BELL = "M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.7 21a2 2 0 0 1-3.4 0";
const BATTERY = rect(2, 7, 18, 10, 2) + "M22 11v2";
const BARS = ["M6 10v4", "M9.5 10v4", "M13 10v4", "M16.5 10v4"];
const REPEAT = "M17 2l4 4-4 4M3 11v-1a4 4 0 0 1 4-4h14M7 22l-4-4 4-4M21 13v1a4 4 0 0 1-4 4H3";
const SLASH = "M3 3l18 18";

// El clima (el diseño solo trae «parcialmente nublado» y «nube»; los demás, en el mismo estilo).
const CLOUD = "M17.5 19H9a4 4 0 1 1 .9-7.9A5 5 0 0 1 19 13a3 3 0 0 1-1.5 6z";
const CLOUD_HIGH = "M17.5 15H9a4 4 0 1 1 .9-7.9A5 5 0 0 1 19 9a3 3 0 0 1-1.5 6z";

const PATHS = {
    // Energía (Main.dc.html)
    "power": "M12 3v9M6.3 6.3a8 8 0 1 0 11.4 0",
    "lock": rect(5, 11, 14, 10, 2) + "M8 11V7a4 4 0 0 1 8 0v4",
    "suspend": "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
    "hibernate": rect(3, 5, 18, 14, 2) + "M3 13h18M7 16h.01",
    "logout": "M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4M15 16l4-4-4-4M19 12H9",
    "reboot": "M4 12a8 8 0 1 0 2.4-5.7M4 4v4h4",

    // Launcher
    "search": circle(11, 11, 7) + "M20 20l-3.5-3.5",
    "apps": rect(4, 4, 6, 6, 1.5) + rect(14, 4, 6, 6, 1.5) + rect(4, 14, 6, 6, 1.5) + rect(14, 14, 6, 6, 1.5),
    "emoji": circle(12, 12, 9) + "M8 14s1.5 2 4 2 4-2 4-2M9 9h.01M15 9h.01",
    "package": "M21 8l-9-5-9 5 9 5 9-5zM3 8v8l9 5 9-5V8M12 13v8",
    "clipboard": "M9 4h6v3H9zM7 5H5v16h14V5h-2M8 12h8M8 16h5",
    "window": "M3 5h18v14H3zM3 9h18",
    // La barra de capturas (DockShotLock): la región y el disparador.
    "screenshot-region": "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
    "camera": "M4 8h3l2-3h6l2 3h3v11H4z" + circle(12, 13, 3.5),
    "folder": "M3 6a1 1 0 0 1 1-1h5l2 2h9a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z",
    "terminal": rect(3, 4, 18, 16, 2) + "M7 9l3 3-3 3M12 15h5",

    // Configuración (Settings.dc.html)
    "bar": "M3 5h18v4H3zM7 13h10M9 17h6",
    // Cambiar entre la barra completa y el notch único (Topbar).
    "layout-toggle": rect(2, 4, 5, 4, 2) + rect(8.5, 4, 7, 6, 2.5) + rect(17, 4, 5, 4, 2) + "M12 14v6M9 17l3 3 3-3",
    // El clima (Topbar): sol con nube, y la nube sola.
    "weather-partly": "M12 3v1M5.6 5.6l.7.7M3 12h1M8 10a4 4 0 0 1 7.5-1.5M17.5 19H9a4 4 0 1 1 .9-7.9A5 5 0 0 1 19 13a3 3 0 0 1-1.5 6z",
    "cloud": "M17.5 19H9a4 4 0 1 1 .9-7.9A5 5 0 0 1 19 13a3 3 0 0 1-1.5 6z",
    "weather-clear": circle(12, 12, 4) + "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
    "weather-fog": CLOUD_HIGH + "M4 19h16M7 22h10",
    "weather-rain": CLOUD_HIGH + "M8 19l-1 2M12 19l-1 2M16 19l-1 2",
    "weather-snow": CLOUD_HIGH + "M8 20h.01M12 20h.01M16 20h.01M10 22h.01M14 22h.01",
    "weather-storm": CLOUD_HIGH + "M13 16l-2 3h3l-2 3",
    "display": "M3 4h18v12H3zM8 20h8M12 16v4",
    "palette": "M12 3a9 9 0 1 0 0 18c1 0 2-.8 2-2 0-.5-.2-1-.5-1.3-.3-.4-.5-.8-.5-1.3 0-1 .8-1.9 1.9-1.9H17a4 4 0 0 0 4-4c0-4-4-7.5-9-7.5zM7.5 11h.01M10 7.5h.01M15 7.5h.01",
    "image": "M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 6M15.5 9h.01",
    "dock": "M3 15h18v5H3zM7 17.5h.01M12 17.5h.01M17 17.5h.01M8 4h8v7H8z",
    "keyboard": "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M7 14h10",
    "info": circle(12, 12, 10) + "M12 16v-4M12 8h.01",
    "settings": circle(12, 12, 3) + circle(12, 12, 7.5)
        + "M12 4.5V2M12 19.5V22M4.5 12H2M19.5 12H22M6.7 6.7L4.9 4.9M17.3 17.3l1.8 1.8M6.7 17.3l-1.8 1.8M17.3 6.7l1.8-1.8",
    "sliders": "M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0" + circle(16, 6, 2) + circle(10, 12, 2) + circle(18, 18, 2),
    "bot": "M12 3v3" + rect(5, 7, 14, 11, 3) + "M9.5 12h.01M14.5 12h.01M9.5 15h5",
    "sparkles": "M12 3l1.8 4.7 4.7 1.8-4.7 1.8L12 16l-1.8-4.7-4.7-1.8 4.7-1.8zM19 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z",

    // Red, Bluetooth, sonido, brillo (Topbar, NotifyOSD)
    "wifi": WIFI.join(""),
    "wifi-3": WIFI.slice(1).join(""),
    "wifi-2": WIFI.slice(2).join(""),
    "wifi-1": "M10.2 17.6a2.6 2.6 0 0 1 3.6 0" + WIFI[3],
    "wifi-off": WIFI.join("") + SLASH,
    "ethernet": "M4 9h16v9H4zM8 18v-3M12 18v-3M16 18v-3M9 9V6h6v3",
    "bluetooth": "M7 7l10 10-5 5V2l5 5L7 17",
    "bluetooth-off": "M7 7l10 10-5 5V2l5 5L7 17" + SLASH,
    "volume-high": SPEAKER + "M15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14",
    "volume-medium": SPEAKER + "M15.5 8.5a5 5 0 0 1 0 7",
    "volume-low": SPEAKER,
    "volume-off": SPEAKER + "M16 9l6 6M22 9l-6 6",
    "brightness": "M12 3v2M12 19v2M5 12H3M21 12h-2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
    // El OSD: Bloq Mayús (NotifyOSD) y el micrófono (mismo estilo).
    "caps-lock": "M12 4l-7 8h4v6h6v-6h4z",
    "mic": rect(9, 2, 6, 12, 3) + "M5 10v1a7 7 0 0 0 14 0v-1M12 18v4M8 22h8",
    "mic-off": rect(9, 2, 6, 12, 3) + "M5 10v1a7 7 0 0 0 14 0v-1M12 18v4M8 22h8M3 3l18 18",

    // Notificaciones
    "bell": BELL,
    "bell-dot": BELL + circle(18.5, 4.5, 2.5),
    "bell-off": "M13.7 21a2 2 0 0 1-3.4 0M18.6 13A17.9 17.9 0 0 1 18 8M6.3 6.3A6 6 0 0 0 6 8c0 7-3 9-3 9h14M18 8a6 6 0 0 0-9.3-5M2 2l20 20",
    "close": "M6 6l12 12M18 6L6 18",
    "plus": "M12 5v14M5 12h14",
    "minus": "M5 12h14",
    "trash": "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
    "refresh": "M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5",

    // Dispositivos
    "headphones": "M4 15v-3a8 8 0 0 1 16 0v3M4 15h3v6H5a1 1 0 0 1-1-1zM20 15h-3v6h2a1 1 0 0 0 1-1z",
    "mouse": rect(6, 3, 12, 18, 6) + "M12 7v4",
    "gamepad": "M6 8h12a4 4 0 0 1 4 4v1a4 4 0 0 1-7 2.6H9A4 4 0 0 1 2 13v-1a4 4 0 0 1 4-4zM7 11v3M5.5 12.5h3M15 12h.01M18 13.5h.01",
    "phone": rect(7, 2, 10, 20, 2) + "M11 18h2",
    "speaker": rect(5, 2, 14, 20, 2) + circle(12, 14, 4) + "M12 6h.01",
    "cpu": rect(6, 6, 12, 12, 2) + rect(9.5, 9.5, 5, 5, 1) + "M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4",
    "memory": rect(3, 6, 18, 10, 2) + "M7 16v3M12 16v3M17 16v3M7 10v2M12 10v2M17 10v2",

    // Batería (cuerpo y rayitas de carga)
    "battery-empty": BATTERY,
    "battery-low": BATTERY + BARS[0],
    "battery-medium": BATTERY + BARS.slice(0, 2).join(""),
    "battery-high": BATTERY + BARS.slice(0, 3).join(""),
    "battery-full": BATTERY + BARS.join(""),
    "battery-charging": BATTERY + "M11.5 9l-2.5 3h3.5L10 15",

    // Música (Topbar)
    "music": "M9 18V5l12-2v13" + circle(6, 18, 3) + circle(18, 16, 3),
    "play": "M7 4l13 8-13 8V4z",
    "pause": "M7 4h3v16H7zM14 4h3v16h-3z",
    "skip-previous": "M19 20L9 12l10-8v16zM5 19V5",
    "skip-next": "M5 4l10 8-10 8V4zM19 5v14",
    "pause-fill": rect(6, 4, 4, 16, 1) + rect(14, 4, 4, 16, 1),
    "shuffle": "M3 7h3c4 0 6 10 10 10h5M18 14l3 3-3 3M3 17h3c1.5 0 2.7-1.4 3.7-3M13.3 10c1-1.6 2.2-3 3.7-3h4M18 4l3 3-3 3",
    "repeat": REPEAT,
    "repeat-once": REPEAT + "M11.5 10.5l1-.5v4",

    // Controles
    "check-box": rect(4, 4, 16, 16, 3) + "M8 12l3 3 5-6",
    "box": rect(4, 4, 16, 16, 3),
    "radio-on": circle(12, 12, 8) + circle(12, 12, 3.5),
    "radio-off": circle(12, 12, 8),
    "arrow-left": "M19 12H5M11 6l-6 6 6 6",
    "chevron-left": "M15 6l-6 6 6 6",
    "chevron-right": "M9 6l6 6-6 6",
    "chevron-down": "M6 9l6 6 6-6"
};

// El trazado de un ícono, o "" si no existe (Icon.qml no dibuja nada y avisa).
function get(name) {
    return PATHS[name] || "";
}

// Todos los nombres (para la hoja de pruebas y los tests).
function names() {
    return Object.keys(PATHS);
}
