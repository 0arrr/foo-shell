//! Los colores de foo para GTK (y libadwaita), Qt (qt5ct y qt6ct), kitty y foot. Decisiones:
//! `docs/adr/0010-colors-for-gtk-qt-and-terminals.md`.
//!
//! Cada función devuelve el contenido de **un archivo de foo**: nunca se toca la configuración de la
//! persona (`gtk.css`, `qt5ct.conf`, `kitty.conf`, `foot.ini`); ella la incluye una vez y listo. Todo sale
//! de los roles de Material 3 ya resueltos; si el tema no trae alguno, se calcula ([`Colors::complete`]).

use std::fs;
use std::path::{Path, PathBuf};

use super::is_dark;
use crate::theme::{contrast, mix, Colors};

/// Los colores con todos los roles de M3 (un tema propio puede traer solo los seis).
fn full(colors: &Colors) -> Colors {
    let mut c = colors.clone();
    c.complete();
    c
}

/// `#rrggbb` como `(h, s, l)`: el tono en grados y lo demás de 0 a 1.
fn to_hsl(hex: &str) -> (f64, f64, f64) {
    let (r, g, b) = super::rgb(hex).unwrap_or((128, 128, 128));
    let (r, g, b) = (f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

fn from_hsl(h: f64, s: f64, l: f64) -> String {
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let channel = |t: f64| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    let h = h / 360.0;
    format!("#{:02x}{:02x}{:02x}", channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0))
}

/// `color` corrido hacia el blanco (fondo oscuro) o el negro (fondo claro) lo justo para que tenga
/// contraste `min` sobre `bg`.
fn readable(color: &str, bg: &str, min: f64) -> String {
    let toward = if is_dark(bg) { "#ffffff" } else { "#000000" };
    let mut out = color.to_string();
    for step in 1..=20 {
        if contrast(&out, bg).unwrap_or(f64::MAX) >= min {
            break;
        }
        out = mix(color, toward, f64::from(step) * 0.05);
    }
    out
}

/// El texto que mejor se lee sobre `color`: el fondo o el texto del tema.
fn on(c: &Colors, color: &str) -> String {
    let (a, b) = (contrast(&c.base, color).unwrap_or(0.0), contrast(&c.text, color).unwrap_or(0.0));
    if a >= b {
        c.base.clone()
    } else {
        c.text.clone()
    }
}

/// Los 16 colores ANSI de la terminal. Los grises salen de las superficies y el texto; el rojo es el
/// `danger` del tema; los demás tonos son los de siempre (verde, amarillo, azul, magenta, cian, para que
/// `ls` o `git` signifiquen lo mismo) con la saturación del acento y un poco de su color, y todos con
/// contraste 4.5 sobre el fondo. Los brillantes, un paso más hacia el texto.
pub fn ansi(colors: &Colors) -> [String; 16] {
    let c = full(colors);
    let r = &c.roles;
    let dark = is_dark(&c.base);
    let bg = &c.base;
    let (_, accent_s, _) = to_hsl(&c.accent);
    let s = accent_s.clamp(0.45, 0.8);
    let l = if dark { 0.7 } else { 0.4 };
    let hue = |h: f64| readable(&mix(&from_hsl(h, s, l), &c.accent, 0.12), bg, 4.5);
    let normal = [readable(&c.danger, bg, 4.5), hue(130.0), hue(45.0), hue(215.0), hue(295.0), hue(180.0)];
    let toward = if dark { "#ffffff" } else { "#000000" };
    let bright = |color: &str| readable(&mix(color, toward, 0.25), bg, 4.5);
    let (black, white, bright_black, bright_white) = if dark {
        (r.surface_container_highest.clone(), c.dim.clone(), r.outline.clone(), c.text.clone())
    } else {
        (
            c.text.clone(),
            r.surface_container_highest.clone(),
            r.outline.clone(),
            r.surface_container_lowest.clone(),
        )
    };
    let mut out: [String; 16] = Default::default();
    out[0] = black;
    out[7] = white;
    out[8] = bright_black;
    out[15] = bright_white;
    for (i, color) in normal.iter().enumerate() {
        out[i + 1] = color.clone();
        out[i + 9] = bright(color);
    }
    out
}

/// La sombra de libadwaita: más marcada en oscuro.
fn shade(dark: bool, strong: bool) -> &'static str {
    match (dark, strong) {
        (true, true) => "rgba(0, 0, 0, 0.36)",
        (true, false) => "rgba(0, 0, 0, 0.25)",
        (false, true) => "rgba(0, 0, 0, 0.07)",
        (false, false) => "rgba(0, 0, 0, 0.04)",
    }
}

/// `~/.config/gtk-{3,4}.0/foo.css`: los colores con nombre de libadwaita (`@define-color`), que la
/// persona importa desde su `gtk.css` (`@import 'foo.css';`). GTK 3 suma los nombres viejos de
/// Adwaita (`theme_bg_color`...), que usan el tema `adw-gtk3` y muchas apps; GTK 4 suma los mismos
/// colores como variables de CSS (`--window-bg-color`), que es lo que lee libadwaita desde la 1.6.
pub fn gtk_css(colors: &Colors, gtk3: bool) -> String {
    let c = full(colors);
    let r = &c.roles;
    let dark = is_dark(&c.base);
    let palette = ansi(&c);
    let (green, yellow) = (&palette[2], &palette[3]);
    let view = &r.surface_container_lowest;
    let mut rows: Vec<(&str, String)> = vec![
        ("accent_color", c.accent.clone()),
        ("accent_bg_color", c.accent.clone()),
        ("accent_fg_color", r.on_primary.clone()),
        ("destructive_color", c.danger.clone()),
        ("destructive_bg_color", c.danger.clone()),
        ("destructive_fg_color", r.on_error.clone()),
        ("success_color", green.clone()),
        ("success_bg_color", green.clone()),
        ("success_fg_color", on(&c, green)),
        ("warning_color", yellow.clone()),
        ("warning_bg_color", yellow.clone()),
        ("warning_fg_color", on(&c, yellow)),
        ("error_color", c.danger.clone()),
        ("error_bg_color", c.danger.clone()),
        ("error_fg_color", r.on_error.clone()),
        ("window_bg_color", c.base.clone()),
        ("window_fg_color", c.text.clone()),
        ("view_bg_color", view.clone()),
        ("view_fg_color", c.text.clone()),
        ("headerbar_bg_color", r.surface_container.clone()),
        ("headerbar_fg_color", c.text.clone()),
        ("headerbar_border_color", c.text.clone()),
        ("headerbar_backdrop_color", c.base.clone()),
        ("headerbar_shade_color", shade(dark, true).into()),
        ("headerbar_darker_shade_color", shade(dark, true).into()),
        ("sidebar_bg_color", r.surface_container_low.clone()),
        ("sidebar_fg_color", c.text.clone()),
        ("sidebar_backdrop_color", c.base.clone()),
        ("sidebar_border_color", r.outline_variant.clone()),
        ("sidebar_shade_color", shade(dark, false).into()),
        ("secondary_sidebar_bg_color", c.base.clone()),
        ("secondary_sidebar_fg_color", c.text.clone()),
        ("secondary_sidebar_backdrop_color", c.base.clone()),
        ("secondary_sidebar_border_color", r.outline_variant.clone()),
        ("secondary_sidebar_shade_color", shade(dark, false).into()),
        ("card_bg_color", r.surface_container.clone()),
        ("card_fg_color", c.text.clone()),
        ("card_shade_color", shade(dark, false).into()),
        ("dialog_bg_color", c.surface.clone()),
        ("dialog_fg_color", c.text.clone()),
        ("popover_bg_color", c.surface.clone()),
        ("popover_fg_color", c.text.clone()),
        ("popover_shade_color", shade(dark, false).into()),
        ("thumbnail_bg_color", c.surface.clone()),
        ("thumbnail_fg_color", c.text.clone()),
        ("shade_color", shade(dark, true).into()),
        ("scrollbar_outline_color", if dark { "rgba(0, 0, 0, 0.5)" } else { "#ffffff" }.into()),
    ];
    if gtk3 {
        let insensitive = mix(&c.text, &c.base, 0.5);
        rows.extend([
            ("theme_bg_color", c.base.clone()),
            ("theme_fg_color", c.text.clone()),
            ("theme_base_color", view.clone()),
            ("theme_text_color", c.text.clone()),
            ("theme_selected_bg_color", c.accent.clone()),
            ("theme_selected_fg_color", r.on_primary.clone()),
            ("theme_unfocused_bg_color", c.base.clone()),
            ("theme_unfocused_fg_color", c.text.clone()),
            ("theme_unfocused_base_color", view.clone()),
            ("theme_unfocused_text_color", c.text.clone()),
            ("theme_unfocused_selected_bg_color", c.accent.clone()),
            ("theme_unfocused_selected_fg_color", r.on_primary.clone()),
            ("insensitive_bg_color", c.base.clone()),
            ("insensitive_fg_color", insensitive),
            ("insensitive_base_color", view.clone()),
            ("borders", r.outline_variant.clone()),
            ("unfocused_borders", r.outline_variant.clone()),
        ]);
    }
    let mut out = String::from(
        "/* foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n \
         * Para usarlo, tu gtk.css (en esta misma carpeta) tiene que importarlo: @import 'foo.css'; */\n",
    );
    for (name, value) in &rows {
        out.push_str(&format!("@define-color {name} {value};\n"));
    }
    // libadwaita 1.6 (GTK 4.16) pasó a variables de CSS (`--window-bg-color`): los `@define-color` de
    // arriba quedan para las versiones anteriores y estas mandan en las nuevas.
    if !gtk3 {
        out.push_str(":root {\n");
        for (name, value) in &rows {
            out.push_str(&format!("  --{}: {value};\n", name.replace('_', "-")));
        }
        out.push_str("}\n");
    }
    out
}

/// `#rrggbb` como lo escribe Qt (`#aarrggbb`, opaco).
fn argb(hex: &str) -> String {
    format!("#ff{}", hex.trim_start_matches('#'))
}

/// `~/.config/qt{5,6}ct/colors/foo.conf`: un esquema de colores de qt5ct o qt6ct (la paleta de Qt, un
/// color por rol de `QPalette` en su orden). Qt 6 suma el rol `Accent` (Qt 6.6). Se elige en qt5ct/qt6ct
/// (Paleta personalizada › foo).
pub fn qt_conf(colors: &Colors, qt6: bool) -> String {
    let c = full(colors);
    let r = &c.roles;
    let dark = is_dark(&c.base);
    let view = r.surface_container_lowest.clone();
    // WindowText, Button, Light, Midlight, Dark, Mid, Text, BrightText, ButtonText, Base, Window, Shadow,
    // Highlight, HighlightedText, Link, LinkVisited, AlternateBase, NoRole, ToolTipBase, ToolTipText,
    // PlaceholderText y, en Qt 6, Accent.
    let mut active = vec![
        c.text.clone(),
        c.surface.clone(),
        r.surface_container_highest.clone(),
        mix(&c.surface, &r.surface_container_highest, 0.5),
        r.surface_container_lowest.clone(),
        r.surface_container.clone(),
        c.text.clone(),
        if dark { "#ffffff" } else { "#000000" }.to_string(),
        c.text.clone(),
        view,
        c.base.clone(),
        "#000000".to_string(),
        c.accent.clone(),
        r.on_primary.clone(),
        c.accent.clone(),
        r.secondary.clone(),
        r.surface_container_low.clone(),
        c.base.clone(),
        r.inverse_surface.clone(),
        r.inverse_on_surface.clone(),
        c.dim.clone(),
    ];
    if qt6 {
        active.push(c.accent.clone());
    }
    // Deshabilitado: el texto a media opacidad (como M3) y la selección apagada.
    let faded = mix(&c.text, &c.base, 0.5);
    let mut disabled = active.clone();
    for i in [0, 6, 8, 13, 14] {
        disabled[i] = faded.clone();
    }
    disabled[12] = r.outline_variant.clone();
    disabled[20] = mix(&c.dim, &c.base, 0.5);
    let line = |list: &[String]| list.iter().map(|x| argb(x)).collect::<Vec<_>>().join(", ");
    format!(
        "; foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n\
         ; Para usarlo: qt{v}ct › Apariencia › Paleta personalizada › foo.\n\
         [ColorScheme]\n\
         active_colors={a}\n\
         disabled_colors={d}\n\
         inactive_colors={a}\n",
        v = if qt6 { 6 } else { 5 },
        a = line(&active),
        d = line(&disabled),
    )
}

/// `~/.config/kitty/foo-theme.conf`: los colores de kitty y, si `mono_font` no está vacía, su tipografía
/// (`font_family`; el tamaño `font_size` y los pesos quedan como los tenga tu `kitty.conf`). También deja
/// aire alrededor del texto, más alto de línea y la estela del cursor (smear); todo se puede pisar en
/// `kitty.conf` después del `include`. El archivo lo incluye `kitty.conf` (`include foo-theme.conf`).
pub fn kitty_conf(colors: &Colors, mono_font: &str) -> String {
    let c = full(colors);
    let r = &c.roles;
    let mut out = String::from(
        "# foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n\
         # Para usarlo, tu kitty.conf tiene que incluirlo: include foo-theme.conf\n",
    );
    if !mono_font.is_empty() {
        out.push_str(&format!("font_family {mono_font}\n"));
    }
    // Aire y estela del cursor (smear, como smear-cursor.nvim). Van antes de los colores y se pueden
    // pisar en kitty.conf.
    out.push_str(
        "window_padding_width 8\nadjust_line_height 110%\n\
         cursor_trail 5\ncursor_trail_decay 0.1 0.4\ncursor_trail_start_threshold 2\n",
    );
    let rows = [
        ("foreground", &c.text),
        ("background", &c.base),
        ("selection_foreground", &r.on_primary_container),
        ("selection_background", &r.primary_container),
        ("cursor", &c.accent),
        ("cursor_text_color", &r.on_primary),
        ("url_color", &c.accent),
        ("active_border_color", &c.accent),
        ("inactive_border_color", &r.outline_variant),
        ("bell_border_color", &c.danger),
        ("tab_bar_background", &r.surface_container_lowest),
        ("active_tab_foreground", &r.on_secondary_container),
        ("active_tab_background", &r.secondary_container),
        ("inactive_tab_foreground", &c.dim),
        ("inactive_tab_background", &r.surface_container),
        ("mark1_foreground", &r.on_primary),
        ("mark1_background", &c.accent),
    ];
    for (name, value) in rows {
        out.push_str(&format!("{name} {value}\n"));
    }
    for (i, color) in ansi(&c).iter().enumerate() {
        out.push_str(&format!("color{i} {color}\n"));
    }
    out
}

/// `~/.config/foo/export/nvim.lua`: la tipografía monoespaciada para las interfaces gráficas de neovim
/// (Neovide, nvim-qt...), que leen `guifont`. Neovim dentro de una terminal no la usa: se ve con la de la
/// terminal (`kitty_conf`). El tamaño que ya tenga `guifont` (`:h14`) se conserva; si no hay, 12. Con
/// `mono_font` vacía el archivo no hace nada, así que el `dofile` del `init.lua` puede quedar siempre.
/// El nombre ya viene validado (`theme::valid_mono_font`): sin comillas, barras ni saltos de línea.
pub fn nvim_lua(mono_font: &str) -> String {
    let mut out = String::from(
        "-- foo: generado por `foo` cada vez que cambia la fuente. No lo edites: se reescribe.\n\
         -- Para usarlo, tu init.lua tiene que cargarlo:\n\
         --   pcall(dofile, vim.fn.expand(\"~/.config/foo/export/nvim.lua\"))\n\
         -- Solo cambia la letra de las interfaces gráficas (Neovide, nvim-qt...); en una terminal manda la de la terminal.\n",
    );
    if !mono_font.is_empty() {
        out.push_str(&format!(
            "local size = (vim.o.guifont or \"\"):match(\":h([%d%.]+)\") or \"12\"\n\
             vim.o.guifont = \"{mono_font}:h\" .. size\n"
        ));
    }
    out
}

/// `~/.config/foot/foo-theme.ini`: la sección `[colors]` de foot, que `foot.ini` incluye
/// (`include=~/.config/foot/foo-theme.ini` en `[main]`). Foot quiere los colores sin `#`.
pub fn foot_ini(colors: &Colors) -> String {
    let c = full(colors);
    let r = &c.roles;
    let bare = |hex: &str| hex.trim_start_matches('#').to_string();
    let mut out = String::from(
        "# foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n\
         # Para usarlo, tu foot.ini tiene que incluirlo en [main]: include=~/.config/foot/foo-theme.ini\n\
         [colors]\n",
    );
    for (name, value) in [
        ("foreground", &c.text),
        ("background", &c.base),
        ("selection-foreground", &r.on_primary_container),
        ("selection-background", &r.primary_container),
        ("urls", &c.accent),
    ] {
        out.push_str(&format!("{name}={}\n", bare(value)));
    }
    let palette = ansi(&c);
    for (i, color) in palette.iter().enumerate() {
        let (kind, n) = if i < 8 { ("regular", i) } else { ("bright", i - 8) };
        out.push_str(&format!("{kind}{n}={}\n", bare(color)));
    }
    out
}

/// De dónde lee kitty su configuración, según su entorno (`KITTY_CONFIG_DIRECTORY`, si no
/// `$XDG_CONFIG_HOME/kitty`, si no `~/.config/kitty`).
fn kitty_config_dir(environ: &[u8]) -> Option<PathBuf> {
    let mut vars = std::collections::HashMap::new();
    for entry in environ.split(|b| *b == 0) {
        let entry = String::from_utf8_lossy(entry);
        if let Some((key, value)) = entry.split_once('=') {
            vars.insert(key.to_string(), value.to_string());
        }
    }
    let absolute = |key: &str| vars.get(key).map(PathBuf::from).filter(|p| p.is_absolute());
    absolute("KITTY_CONFIG_DIRECTORY")
        .or_else(|| absolute("XDG_CONFIG_HOME").map(|p| p.join("kitty")))
        .or_else(|| absolute("HOME").map(|p| p.join(".config/kitty")))
}

/// Los procesos de kitty (en `proc`, que es `/proc`) que leen su configuración de `config_dir`: los
/// que incluyen el archivo que foo acaba de escribir. Los de otra persona no se pueden leer y quedan
/// afuera; los de una casa de prueba no coinciden con la real, y al revés.
pub fn kitty_pids(proc: &Path, config_dir: &Path) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(proc) else { return Vec::new() };
    let mut pids: Vec<u32> = entries
        .flatten()
        .filter_map(|entry| {
            let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
            let comm = fs::read_to_string(entry.path().join("comm")).ok()?;
            if comm.trim() != "kitty" {
                return None;
            }
            let environ = fs::read(entry.path().join("environ")).ok()?;
            (kitty_config_dir(&environ)? == config_dir).then_some(pid)
        })
        .collect();
    pids.sort_unstable();
    pids
}
