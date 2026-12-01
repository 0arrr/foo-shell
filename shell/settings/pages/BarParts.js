// Las piezas de cada módulo en la vista previa de la barra (copiado de `parts()` del artboard
// «Configuración»): cada una es un rótulo o un puntito con su tamaño, radio, fondo y color. Los datos son
// los de verdad (`d`): la hora, los workspaces, la música, la red, el volumen, el clima.
.pragma library

function P(c, o) {
    return Object.assign({ text: "", w: 0, h: 18, pad: 0, r: 9, bg: "transparent", fg: c.onSurface, nfg: c.onNotch,
        fs: 11, fw: 500 }, o);
}

// Los íconos del diseño en la vista previa son caracteres (no emoji).
const WEATHER = { clear: "☀", partly: "☁", cloudy: "☁", fog: "☁", drizzle: "☂", rain: "☂", snow: "❄", storm: "ϟ" };   // i18n: no (íconos)

function bars(percent) {
    const full = Math.round(Math.max(0, Math.min(100, percent)) / 100 * 3);
    return "▮".repeat(full) + "▯".repeat(3 - full);   // i18n: no (medidor)
}

// mod: el módulo; style: el diseño elegido; c, a: colores; d: datos; tr: Tr.t.
function parts(mod, style, c, a, d, tr) {
    const p = o => P(c, o);
    if (mod === "launcher") return [p({ w: 20, h: 20, r: 10, bg: a.pc, fg: a.opc, text: "▦", fs: 10 })];   // i18n: no (ícono)
    if (mod === "power") return [p({ w: 20, h: 20, r: 10, bg: c.ec, fg: c.oec, text: "⏻", fs: 10 })];      // i18n: no (ícono)
    if (mod === "layout") return [p({ w: 20, h: 20, r: 10, bg: a.sc, fg: a.osc, text: "⇄", fs: 10 })];      // i18n: no (ícono)
    if (mod === "workspaces") {
        const list = d.workspaces.length > 0 ? d.workspaces : [{ idx: 1, active: true, occupied: true }];
        return list.map(ws => {
            const act = ws.active, occ = ws.occupied;
            if (style === "numbers") return p({ text: String(ws.idx), w: act ? 22 : 16, h: 16, r: 8,
                bg: act ? a.p : "transparent", fg: act ? a.op : (occ ? c.onSurface : c.outline), nfg: act ? a.op : c.onNotch, fs: 10 });
            const w = style === "dots" ? 7 : (act ? 20 : 7);
            return p({ w: w, h: 7, r: 4, bg: act ? a.p : (occ ? c.variant : c.outlineVariant) });
        });
    }
    if (mod === "media") {
        if (!d.media) return style === "hidden" ? [] : [p({ w: 18, h: 18, r: 6, bg: c.tc, fg: c.otc, text: "♪", fs: 10 })];   // i18n: no (ícono)
        const out = [p({ w: 18, h: 18, r: 6, bg: c.tc, fg: c.otc, text: "♪", fs: 10 }), p({ text: d.media })];   // i18n: no (ícono)
        if (style === "classic") out.push(p({ text: "⏮ ⏯ ⏭", fg: c.variant }));   // i18n: no (íconos)
        return out;
    }
    if (mod === "clock") {
        if (style === "time") return [p({ text: d.time, fs: 13, fw: 700 })];
        if (style === "stacked") return [p({ text: d.time, fs: 13, fw: 700 }), p({ text: d.dayMonth, fg: c.variant, nfg: c.variant, fs: 10 })];
        return [p({ text: d.date, fg: c.variant, nfg: c.variant }), p({ text: d.time, fs: 13, fw: 700 })];
    }
    if (mod === "weather") {
        if (!d.weather) return [];
        return [p({ text: (WEATHER[d.weather.icon] || "☁") + " " + tr("settings-bar-weather-temp", { temp: Math.round(d.weather.temperature) }), fg: c.variant, nfg: c.variant })];
    }
    if (mod === "tray") return [p({ w: 14, h: 14, r: 7, bg: c.outline }), p({ w: 14, h: 14, r: 7, bg: c.outline })];
    if (mod === "sysmon") {
        const pct = v => tr("settings-unit-pct", { value: Math.round(v) });
        if (style === "minimal") return [p({ text: pct(d.cpu) }), p({ text: pct(d.ram) })].concat(d.temp !== null ? [p({ text: tr("settings-bar-temp", { temp: Math.round(d.temp) }) })] : []);
        if (style === "bars") return [[tr("topbar-cpu"), d.cpu], [tr("topbar-ram"), d.ram]].map((l, i) => p({ text: l[0] + " " + bars(l[1]), fg: i ? c.onSurface : a.p, fs: 10 }));
        return [p({ text: tr("topbar-cpu"), fg: c.variant, fs: 9, fw: 700 }), p({ text: pct(d.cpu) }), p({ text: tr("topbar-ram"), fg: c.variant, fs: 9, fw: 700 }), p({ text: pct(d.ram) })];
    }
    if (mod === "keyboard") return d.keyboard ? [p({ text: d.keyboard, fw: 700 })] : [];
    if (mod === "volume") {
        const out = [];
        if (style !== "text") out.push(p({ text: "◖)", fs: 11 }));   // i18n: no (ícono)
        if (style !== "icon") out.push(p({ text: tr("settings-unit-pct", { value: d.volume }) }));
        return out;
    }
    if (mod === "network") {
        const out = [];
        if (style !== "text") out.push(p({ text: "≋", fs: 13 }));   // i18n: no (ícono)
        if (style !== "icon" && d.network) out.push(p({ text: d.network }));
        return out;
    }
    if (mod === "bluetooth") return [p({ text: "ᛒ", fs: 12 })];   // i18n: no (ícono)
    if (mod === "battery") return d.battery !== null ? [p({ text: "▭ " + tr("settings-unit-pct", { value: d.battery }) })] : [];   // i18n: no (ícono)
    return [p({ text: mod })];
}
