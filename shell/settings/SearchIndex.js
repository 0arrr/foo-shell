// El índice de la búsqueda de ajustes: una entrada por ajuste, con la pestaña y los ids de la
// sección, del nombre (el mismo id que usa la fila en la pestaña) y de otras palabras que también lo
// encuentran (`settings-search-…`, marcadas `# @dynamic` en i18n/*/settings.ftl). Una prueba de Rust
// (foo-config) comprueba que todo ajuste con nombre de las pestañas esté acá.
.pragma library

var entries = [
    { tab: "bar", section: "settings-bar-section-shape", title: "settings-bar-style", words: "settings-search-bar-style" },
    { tab: "bar", section: "settings-bar-section-shape", title: "settings-bar-position", words: "settings-search-bar-position" },
    { tab: "bar", section: "settings-bar-section-shape", title: "settings-bar-height", words: "settings-search-bar-height" },
    { tab: "bar", section: "settings-bar-section-shape", title: "settings-bar-width", words: "settings-search-bar-width" },
    { tab: "bar", section: "settings-bar-section-modules", title: "settings-bar-layout", words: "settings-search-bar-layout" },
    { tab: "theme", section: "settings-theme-section-theme", title: "settings-theme-name", words: "settings-search-theme-name" },
    { tab: "theme", section: "settings-theme-section-wallpaper-colors", title: "settings-theme-auto", words: "settings-search-theme-auto" },
    { tab: "theme", section: "settings-theme-section-wallpaper-colors", title: "settings-theme-mode", words: "settings-search-theme-mode" },
    { tab: "theme", section: "settings-theme-section-wallpaper-colors", title: "settings-theme-scheme", words: "settings-search-theme-scheme" },
    { tab: "theme", section: "settings-theme-section-windows", title: "settings-theme-radius", words: "settings-search-theme-radius" },
    { tab: "theme", section: "settings-theme-section-typography", title: "settings-theme-font", words: "settings-search-theme-font" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-base", words: "settings-search-theme-color-base" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-surface", words: "settings-search-theme-color-surface" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-accent", words: "settings-search-theme-color-accent" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-text", words: "settings-search-theme-color-text" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-dim", words: "settings-search-theme-color-dim" },
    { tab: "theme", section: "settings-theme-section-colors", title: "settings-theme-color-danger", words: "settings-search-theme-color-danger" },
    { tab: "wallpaper", section: "settings-wallpaper-section-wallpaper", title: "settings-wallpaper-enabled", words: "settings-search-wallpaper-enabled" },
    { tab: "wallpaper", section: "settings-wallpaper-section-wallpaper", title: "settings-wallpaper-video-on-battery", words: "settings-search-wallpaper-video-on-battery" },
    { tab: "wallpaper", section: "settings-wallpaper-section-wallpaper", title: "settings-wallpaper-pick", words: "settings-search-wallpaper-pick" },
    { tab: "wallpaper", section: "settings-wallpaper-section-wallpaper", title: "settings-wallpaper-dir", words: "settings-search-wallpaper-dir" },
    { tab: "wallpaper", section: "settings-wallpaper-section-wallpaper", title: "settings-wallpaper-fit", words: "settings-search-wallpaper-fit" },
    { tab: "wallpaper", section: "settings-wallpaper-section-auto", title: "settings-wallpaper-interval", words: "settings-search-wallpaper-interval" },
    { tab: "wallpaper", section: "settings-wallpaper-section-auto", title: "settings-wallpaper-order", words: "settings-search-wallpaper-order" },
    { tab: "wallpaper", section: "settings-wallpaper-section-monitors", title: "settings-wallpaper-monitors", words: "settings-search-wallpaper-monitors" },
    { tab: "launcher", section: "settings-launcher-section-launcher", title: "settings-launcher-terminal", words: "settings-search-launcher-terminal" },
    { tab: "launcher", section: "settings-launcher-section-launcher", title: "settings-launcher-results", words: "settings-search-launcher-results" },
    { tab: "launcher", section: "settings-launcher-section-files", title: "settings-launcher-files", words: "settings-search-launcher-files" },
    { tab: "launcher", section: "settings-launcher-section-files", title: "settings-launcher-files-roots", words: "settings-search-launcher-files-roots" },
    { tab: "notifications", section: "settings-notifications-section-cards", title: "settings-notifications-position", words: "settings-search-notifications-position" },
    { tab: "notifications", section: "settings-notifications-section-cards", title: "settings-notifications-monitors", words: "settings-search-notifications-monitors" },
    { tab: "notifications", section: "settings-notifications-section-cards", title: "settings-notifications-group", words: "settings-search-notifications-group" },
    { tab: "notifications", section: "settings-notifications-section-cards", title: "settings-notifications-timeout", words: "settings-search-notifications-timeout" },
    { tab: "notifications", section: "settings-notifications-section-cards", title: "settings-notifications-max-visible", words: "settings-search-notifications-max-visible" },
    { tab: "notifications", section: "settings-notifications-section-history", title: "settings-notifications-history", words: "settings-search-notifications-history" },
    { tab: "notifications", section: "settings-notifications-section-history", title: "settings-notifications-sound", words: "settings-search-notifications-sound" },
    { tab: "notifications", section: "settings-notifications-section-history", title: "settings-notifications-sound-volume", words: "settings-search-notifications-sound-volume" },
    { tab: "notifications", section: "settings-notifications-section-history", title: "settings-notifications-default-sound", words: "settings-search-notifications-default-sound" },
    { tab: "foodies", section: "settings-foodies-section-foodies", title: "settings-foodies-enabled", words: "settings-search-foodies-enabled" },
    { tab: "foodies", section: "settings-foodies-section-foodies", title: "settings-foodies-connect-agents", words: "settings-search-foodies-connect-agents" },
    { tab: "foodies", section: "settings-foodies-section-dock", title: "settings-foodies-dock", words: "settings-search-foodies-dock" },
    { tab: "foodies", section: "settings-foodies-section-dock", title: "settings-foodies-corner", words: "settings-search-foodies-corner" },
    { tab: "foodies", section: "settings-foodies-section-dock", title: "settings-foodies-size", words: "settings-search-foodies-size" },
    { tab: "foodies", section: "settings-foodies-section-bar", title: "settings-foodies-bar", words: "settings-search-foodies-bar" },
    { tab: "animations", section: "settings-animations-section-general", title: "settings-animations-enabled", words: "settings-search-animations-enabled" },
    { tab: "animations", section: "settings-animations-section-general", title: "settings-animations-speed", words: "settings-search-animations-speed" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-menus", words: "settings-search-animations-menus" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-launcher", words: "settings-search-animations-launcher" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-wallpaper-picker", words: "settings-search-animations-wallpaper-picker" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-notifications", words: "settings-search-animations-notifications" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-welcome", words: "settings-search-animations-welcome" },
    { tab: "animations", section: "settings-animations-section-animated", title: "settings-animations-polkit", words: "settings-search-animations-polkit" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-tabs", words: "settings-search-animations-idea-tabs" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-rows", words: "settings-search-animations-idea-rows" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-workspace", words: "settings-search-animations-idea-workspace" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-notifications-exit", words: "settings-search-animations-idea-notifications-exit" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-bar-startup", words: "settings-search-animations-idea-bar-startup" },
    { tab: "animations", section: "settings-animations-section-ideas", title: "settings-animations-idea-theme-change", words: "settings-search-animations-idea-theme-change" },
    { tab: "system", section: "settings-system-section-language", title: "settings-system-language", words: "settings-search-system-language" },
    { tab: "system", section: "settings-system-section-osd", title: "settings-system-osd", words: "settings-search-system-osd" },
    { tab: "system", section: "settings-system-section-osd", title: "settings-system-osd-position", words: "settings-search-system-osd-position" },
    { tab: "system", section: "settings-system-section-osd", title: "settings-system-osd-timeout", words: "settings-search-system-osd-timeout" },
    { tab: "system", section: "settings-system-section-tray", title: "settings-system-tray", words: "settings-search-system-tray" },
    { tab: "system", section: "settings-system-section-calendar", title: "settings-system-week-start", words: "settings-search-system-week-start" },
    { tab: "system", section: "settings-system-section-calendar", title: "settings-system-week-numbers", words: "settings-search-system-week-numbers" },
    { tab: "system", section: "settings-system-section-calendar", title: "settings-system-remind", words: "settings-search-system-remind" },
    { tab: "system", section: "settings-system-section-calendar", title: "settings-system-ics", words: "settings-search-system-ics" },
    { tab: "system", section: "settings-system-section-stats", title: "settings-system-stats", words: "settings-search-system-stats" },
    { tab: "system", section: "settings-system-section-stats", title: "settings-system-stats-warn", words: "settings-search-system-stats-warn" }
];

// El id del nombre de una pestaña (`settings-tab-bar`...).
function tabTitle(tab) {
    return "settings-tab-" + tab;
}

// Minúsculas y sin tildes: «posicion» encuentra «Posición».
function normalize(text) {
    return String(text).toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "");
}

// Las entradas que coinciden con lo escrito: todas las palabras tienen que aparecer (en el nombre,
// la sección, la pestaña o las palabras clave). Las que coinciden en el nombre van primero.
//
// `tr(id)` da el texto en el idioma en uso; `others(id)`, opcional, los textos en los demás idiomas
// (así «wallpaper» encuentra el fondo aunque la interfaz esté en español, y al revés).
function search(query, tr, others) {
    const all = id => normalize(tr(id) + " " + (others ? others(id) : ""));
    const tokens = normalize(query).split(/\s+/).filter(k => k !== "");
    if (tokens.length === 0) return [];
    const found = [];
    for (const entry of entries) {
        const title = all(entry.title);
        const text = title + " " + all(entry.section) + " " + all(tabTitle(entry.tab)) + " " + all(entry.words);
        if (!tokens.every(k => text.indexOf(k) !== -1)) continue;
        const shownTitle = normalize(tr(entry.title));
        const inTitle = tokens.every(k => title.indexOf(k) !== -1);
        found.push({ entry: entry, rank: inTitle ? (shownTitle.indexOf(tokens[0]) === 0 ? 0 : 1) : 2 });
    }
    found.sort((a, b) => a.rank - b.rank);
    return found.map(f => f.entry);
}
