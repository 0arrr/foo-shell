// Los íconos de la ventana de ajustes, copiados tal cual del artboard «Configuración» (trazados SVG de
// 24×24 con trazo de 2 px). Los usa PathIcon.qml.
.pragma library

const GEAR = "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"
    + "M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z";

const ICON = {
    bar: "M3 5h18v4H3zM7 13h10M9 17h6",
    display: "M3 4h18v12H3zM8 20h8M12 16v4",
    theme: "M12 3a9 9 0 1 0 0 18c1 0 2-.8 2-2 0-.5-.2-1-.5-1.3-.3-.4-.5-.8-.5-1.3 0-1 .8-1.9 1.9-1.9H17a4 4 0 0 0 4-4c0-4-4-7.5-9-7.5zM7.5 11h.01M10 7.5h.01M15 7.5h.01",
    wallpaper: "M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 6M15.5 9h.01",
    network: "M2 8.8a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01",
    bluetooth: "M7 7l10 10-5 5V2l5 5L7 17",
    sound: "M11 5L6 9H2v6h4l5 4V5zM15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14",
    launcher: "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z",
    power: "M12 3v9M6.3 6.3a8 8 0 1 0 11.4 0",
    about: "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 16v-4M12 8h.01",
    dock: "M3 15h18v5H3zM7 17.5h.01M12 17.5h.01M17 17.5h.01M8 4h8v7H8z",
    notifications: "M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.7 21a2 2 0 0 1-3.4 0",
    lock: "M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4",
    keys: "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M7 14h10",
    // Las páginas que no están en el diseño (settings.extra_pages), en el mismo estilo.
    foodies: "M8 4h8a4 4 0 0 1 4 4v6a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4V8a4 4 0 0 1 4-4zM9 10h.01M15 10h.01M9 14h6M12 4V2",
    animations: "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z",
    system: "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
    // RGB: tres círculos que se cruzan, y los tipos de componente de la página RGB (`rgb-<kind>`).
    rgb: "M16.5 8a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0zM13 14a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0zM20 14a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0z",
    "rgb-keyboard": "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M7 14h10",
    "rgb-motherboard": "M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
    "rgb-cooler": "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 14a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM12 10c0-3 1-5 4-5M14 12c3 0 5 1 5 4M12 14c0 3-1 5-4 5M10 12c-3 0-5-1-5-4",
    "rgb-mouse": "M12 3a6 6 0 0 0-6 6v6a6 6 0 0 0 12 0V9a6 6 0 0 0-6-6zM12 7v4",
    "rgb-dram": "M3 8h18v8H3zM7 8v8M11 8v8M15 8v8M5 16v3M19 16v3",
    "rgb-gpu": "M2 7h20v10H2zM10 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM18 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM5 17v3",
    "rgb-led-strip": "M3 12h18M6 9v6M10 9v6M14 9v6M18 9v6"
};

function get(name) { return ICON[name] || ""; }
