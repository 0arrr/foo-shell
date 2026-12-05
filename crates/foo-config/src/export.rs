//! Los colores de foo para otras aplicaciones: cada vez que cambian (el fondo de pantalla, el tema), se
//! escriben archivos que el compositor y el navegador leen. Decisiones: `docs/adr/0046-colores-para-otras-apps.md`.
//!
//! * **niri**: `~/.config/foo/export/niri.kdl` (el aspecto de las ventanas: separación y un borde de 1 px
//!   en la ventana activa con el color de acento). Es un archivo **nuestro**: el compositor lo incluye
//!   (`include`), foo no toca la configuración del compositor (ADR 0003).
//! * **Shells**: `prompt.bash`, `prompt.zsh`, `prompt.fish` y `starship.toml` en la misma carpeta: el prompt
//!   estilo «ys» (`# usuario at máquina in carpeta on git:rama x [hora] $`) con los colores de foo. Los `.bashrc`,
//!   `.zshrc` y `config.fish` los incluyen (`fooos install` los escribe en la casa nueva).
//! * **Zen Browser**: `chrome/foo.css` en cada perfil, que `chrome/userChrome.css` importa, y la
//!   preferencia que deja a Firefox leer `userChrome.css`. Solo si Zen tiene un perfil (si no está
//!   instalado, no se toca nada). Zen lee `userChrome.css` al arrancar: se ve al reiniciarlo.
//!
//! * **GTK, Qt, kitty y foot** (`theme.targets`, ADR 0010): un archivo de foo por app (`gtk-3.0/foo.css`,
//!   `gtk-4.0/foo.css`, `qt5ct/colors/foo.conf`, `qt6ct/colors/foo.conf`, `kitty/foo-theme.conf`,
//!   `foot/foo-theme.ini`) que la configuración de cada app incluye. El contenido sale de [`apps`].
//!
//! * **La tipografía monoespaciada** (`theme.mono_font`): va en el archivo de kitty (`font_family`) y en
//!   `~/.config/foo/export/nvim.lua`, que fija `guifont` para las interfaces gráficas de neovim (Neovide,
//!   nvim-qt...). Neovim dentro de una terminal usa la de la terminal. Vacía, no se escribe ninguna.
//!
//! Todo es idempotente: si el contenido no cambió, no se escribe. Un error en una app no impide las otras.

mod apps;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

pub use apps::{ansi, foot_ini, gtk_css, kitty_conf, kitty_pids, nvim_lua, qt_conf};

use crate::theme::Colors;

/// De dónde salen y adónde van los archivos (las pruebas lo apuntan a carpetas temporales).
#[derive(Debug, Clone)]
pub struct Env {
    pub home: PathBuf,
    /// `$XDG_CONFIG_HOME` (o `~/.config`).
    pub config_home: PathBuf,
}

impl Env {
    pub fn system() -> Env {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        Env { home, config_home }
    }

    /// La carpeta de lo que foo genera para otras apps.
    pub fn export_dir(&self) -> PathBuf {
        self.config_home.join("foo/export")
    }

    /// El archivo de niri (el que el compositor incluye).
    pub fn niri_file(&self) -> PathBuf {
        self.export_dir().join("niri.kdl")
    }

    /// Los colores de GTK 3 y de GTK 4 (libadwaita), que `gtk.css` importa.
    pub fn gtk_files(&self) -> [PathBuf; 2] {
        [self.config_home.join("gtk-3.0/foo.css"), self.config_home.join("gtk-4.0/foo.css")]
    }

    /// Los esquemas de colores de qt5ct y qt6ct.
    pub fn qt_files(&self) -> [PathBuf; 2] {
        [self.config_home.join("qt5ct/colors/foo.conf"), self.config_home.join("qt6ct/colors/foo.conf")]
    }

    /// Los colores de kitty, que `kitty.conf` incluye.
    pub fn kitty_file(&self) -> PathBuf {
        self.config_home.join("kitty/foo-theme.conf")
    }

    /// Los colores de foot, que `foot.ini` incluye.
    pub fn foot_file(&self) -> PathBuf {
        self.config_home.join("foot/foo-theme.ini")
    }

    /// La tipografía para neovim: un archivo de la carpeta de foo, que el `init.lua` carga.
    pub fn nvim_file(&self) -> PathBuf {
        self.export_dir().join("nvim.lua")
    }
}

/// A qué apps (además de los prompts y Zen) se les escriben los colores: `theme.targets`. Son los
/// interruptores de Ajustes › Temas › Otras apps. Con `theme.apps` en `false` no se escribe ninguno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Targets {
    /// GTK 3 y 4 (libadwaita): `~/.config/gtk-{3,4}.0/foo.css`.
    pub gtk: bool,
    /// Qt 5 y 6, con qt5ct/qt6ct: `~/.config/qt{5,6}ct/colors/foo.conf`.
    pub qt: bool,
    /// Kitty: `~/.config/kitty/foo-theme.conf` (y se recarga sola).
    pub kitty: bool,
    /// Foot: `~/.config/foot/foo-theme.ini`.
    pub foot: bool,
    /// Neovim: `~/.config/foo/export/nvim.lua`, con la tipografía monoespaciada (`theme.mono_font`) para
    /// sus interfaces gráficas. Es un archivo de la carpeta de foo, así que viene prendido: no ensucia nada.
    pub nvim: bool,
    /// El borde de la ventana activa en niri, con el color primario. Apagado, `niri.kdl` deja los
    /// bordes como los tenga la configuración de niri (la separación y las esquinas siguen).
    pub borders: bool,
}

impl Default for Targets {
    fn default() -> Self {
        Self { gtk: true, qt: true, kitty: true, foot: false, nvim: true, borders: true }
    }
}

/// Qué pasó.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Los archivos que cambiaron.
    pub written: Vec<String>,
    /// Lo que no se pudo hacer, con la causa.
    pub errors: Vec<String>,
    /// Las apps que se recargaron para que tomen los colores nuevos (hoy, solo `kitty`).
    pub reloaded: Vec<String>,
}

/// La separación entre ventanas en niri, en píxeles lógicos. Va acá y en
/// `compositors/niri/foo-layout.kdl` (una prueba exige que coincidan): este archivo se incluye después y
/// es el que manda.
pub const NIRI_GAPS: u32 = 8;

/// El aspecto de las ventanas en niri: separación de [`NIRI_GAPS`] px, las esquinas redondeadas `radius` px (el
/// contenido de la ventana se recorta a esa forma) y, con `ring`, sin borde fijo y un anillo de 1 px
/// solo en la ventana activa, del color de acento (el de la ventana inactiva es transparente). Sin
/// `ring` no se dice nada de bordes: quedan los de la configuración de niri.
pub fn niri_kdl(colors: &Colors, radius: u32, ring: bool) -> String {
    let borders = if ring {
        format!(
            "    border {{\n        off\n    }}\n    focus-ring {{\n        on\n        width 1\n        \
             active-color \"{accent}\"\n        inactive-color \"#00000000\"\n    }}\n",
            accent = colors.accent
        )
    } else {
        String::new()
    };
    format!(
        "// foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n\
         // Para usarlo, la configuración de niri tiene que incluirlo (ver compositors/README.md).\n\
         layout {{\n    gaps {NIRI_GAPS}\n{borders}}}\n\n\
         window-rule {{\n    geometry-corner-radius {radius}\n    clip-to-geometry true\n}}\n"
    )
}

/// Los colores de foo para la interfaz de Zen (`userChrome`). Va en `:root` **y** en `.zen-browser-generic-background`:
/// Zen vuelve a definir sus colores en ese elemento (el que dibuja el fondo), y con `:root` solo el fondo
/// quedaba con los colores de Zen (lo mostró la prueba con Zen de verdad). Los nombres son los que Zen y Firefox
/// leen; los seis colores de foo se reparten por papel: `base` el fondo, `surface` lo que se despega,
/// `accent` lo importante, `text` y `dim` el texto.
pub fn zen_css(c: &Colors) -> String {
    let Colors { base, surface, accent, text, dim, .. } = c;
    // Zen saca el texto con `light-dark()`, que depende del esquema de la ventana: si queda en «claro» sobre
    // el fondo oscuro de foo, el texto sale negro. Por eso se fija acá también, además de en `user.js`.
    let scheme = if is_dark(base) { "dark" } else { "light" };
    format!(
        "/* foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe. */\n\
         :root,\n\
         .zen-browser-generic-background {{\n\
         \x20 color-scheme: {scheme} !important;\n\
         \x20 --toolbar-color-scheme: {scheme} !important;\n\
         \x20 --toolbar-text-color: {text} !important;\n\
         \x20 --zen-primary-color: {accent} !important;\n\
         \x20 --zen-colors-primary: {base} !important;\n\
         \x20 --zen-colors-secondary: {surface} !important;\n\
         \x20 --zen-colors-tertiary: {base} !important;\n\
         \x20 --zen-colors-border: {accent} !important;\n\
         \x20 --zen-colors-input-bg: {surface} !important;\n\
         \x20 --zen-main-browser-background: {base} !important;\n\
         \x20 --zen-themed-toolbar-bg: {base} !important;\n\
         \x20 --zen-themed-toolbar-bg-transparent: {base} !important;\n\
         \x20 --zen-urlbar-background: {surface} !important;\n\
         \x20 --zen-dialog-background: {base} !important;\n\
         \x20 --toolbar-bgcolor: {base} !important;\n\
         \x20 --toolbar-color: {text} !important;\n\
         \x20 --toolbar-field-color: {text} !important;\n\
         \x20 --toolbar-field-focus-color: {text} !important;\n\
         \x20 --toolbarbutton-icon-fill: {text} !important;\n\
         \x20 --toolbox-textcolor: {text} !important;\n\
         \x20 --toolbox-text-color: {text} !important;\n\
         \x20 --toolbox-text-color-current: {text} !important;\n\
         \x20 --toolbox-text-color-inactive: {dim} !important;\n\
         \x20 --tab-text-color: {text} !important;\n\
         \x20 --tab-text-color-hover: {text} !important;\n\
         \x20 --tab-text-color-selected: {text} !important;\n\
         \x20 --toolbox-textcolor-inactive: {dim} !important;\n\
         \x20 --tab-selected-textcolor: {text} !important;\n\
         \x20 --lwt-text-color: {text} !important;\n\
         \x20 --sidebar-text-color: {text} !important;\n\
         \x20 --lwt-sidebar-text-color: {text} !important;\n\
         \x20 --lwt-sidebar-background-color: {base} !important;\n\
         \x20 --panel-background: {surface} !important;\n\
         \x20 --panel-color: {text} !important;\n\
         \x20 --panel-border-color: {dim} !important;\n\
         \x20 --arrowpanel-background: {surface} !important;\n\
         \x20 --arrowpanel-color: {text} !important;\n\
         \x20 --arrowpanel-border-color: {dim} !important;\n\
         }}\n\n\
         /* Sin los botones de la ventana (cerrar, maximizar): se cierra con Mod+Q. */\n\
         .titlebar-buttonbox-container,\n\
         .titlebar-buttonbox {{\n\
         \x20 display: none !important;\n\
         }}\n"
    )
}

/// `#rrggbb` como `(r, g, b)`; `None` si no lo es.
fn rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some(((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

/// El prompt de bash, estilo «ys»: `# usuario at máquina in carpeta on git:rama x [hora] $`, con los colores
/// de foo (el acento para el usuario y la rama, `text` para la máquina y la carpeta, `dim` para lo suave y
/// `danger` para el cambio sin guardar y el signo). Se hace a un lado si Starship u oh-my-posh ya mandan.
pub fn prompt_bash(c: &Colors) -> String {
    let esc = |hex: &str, bold: bool| {
        let (r, g, b) = rgb(hex).unwrap_or((255, 255, 255));
        format!("$'\\001\\e[{}38;2;{r};{g};{b}m\\002'", if bold { "1;" } else { "" })
    };
    let (accent, accent_b, text, text_b) =
        (esc(&c.accent, false), esc(&c.accent, true), esc(&c.text, false), esc(&c.text, true));
    let (dim, danger, danger_b) = (esc(&c.dim, false), esc(&c.danger, false), esc(&c.danger, true));
    format!(
        "# foo: prompt de bash con los colores de foo. Lo genera `foo` cada vez que cambian los colores.\n\
         case $- in *i*) ;; *) return ;; esac\n\
         # Si Starship u oh-my-posh ya manejan el prompt, no se toca.\n\
         [ -n \"${{STARSHIP_SHELL:-}}\" ] || [ -n \"${{POSH_THEME:-}}\" ] && return\n\
         __foo_accent={accent_b}\n__foo_user={accent}\n__foo_host={text}\n__foo_dir={text_b}\n__foo_muted={dim}\n\
         __foo_dirty={danger}\n__foo_sign={danger_b}\n__foo_reset=$'\\001\\e[0m\\002'\n\
         __foo_git() {{\n    local b\n    b=$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null) || return\n    \
         if [ -n \"$(git status --porcelain 2>/dev/null)\" ]; then\n        printf ' %son git:%s%s %sx' \"$__foo_muted\" \"$__foo_user\" \"$b\" \"$__foo_dirty\"\n    \
         else\n        printf ' %son git:%s%s %so' \"$__foo_muted\" \"$__foo_user\" \"$b\" \"$__foo_host\"\n    fi\n}}\n\
         PS1='${{__foo_accent}}#${{__foo_reset}} ${{__foo_user}}\\u ${{__foo_muted}}at ${{__foo_host}}\\h ${{__foo_muted}}in ${{__foo_dir}}\\w${{__foo_reset}}$(__foo_git) ${{__foo_muted}}[\\t]${{__foo_reset}} ${{__foo_sign}}\\$ ${{__foo_reset}}'\n"
    )
}

/// El mismo prompt para zsh (`%F{{#rrggbb}}`: zsh 5.7 o más).
pub fn prompt_zsh(c: &Colors) -> String {
    let Colors { accent, text, dim, danger, .. } = c;
    format!(
        "# foo: prompt de zsh con los colores de foo. Lo genera `foo` cada vez que cambian los colores.\n\
         [[ -o interactive ]] || return\n\
         # Si Starship u oh-my-posh ya manejan el prompt, no se toca.\n\
         [[ -n ${{STARSHIP_SHELL:-}} || -n ${{POSH_THEME:-}} ]] && return\n\
         setopt prompt_subst\n\
         __foo_git() {{\n  local b\n  b=$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null) || return\n  \
         if [[ -n $(git status --porcelain 2>/dev/null) ]]; then\n    print -n \" %F{{{dim}}}on git:%F{{{accent}}}$b %F{{{danger}}}x\"\n  \
         else\n    print -n \" %F{{{dim}}}on git:%F{{{accent}}}$b %F{{{text}}}o\"\n  fi\n}}\n\
         PROMPT='%B%F{{{accent}}}#%b %F{{{accent}}}%n %F{{{dim}}}at %F{{{text}}}%m %F{{{dim}}}in %B%F{{{text}}}%~%b$(__foo_git) %F{{{dim}}}[%*]%f %B%F{{{danger}}}%#%b%f '\n"
    )
}

/// El mismo prompt para fish (`set_color rrggbb`).
pub fn prompt_fish(c: &Colors) -> String {
    let hex = |h: &str| h.trim_start_matches('#').to_string();
    let (accent, text, dim, danger) = (hex(&c.accent), hex(&c.text), hex(&c.dim), hex(&c.danger));
    format!(
        "# foo: prompt de fish con los colores de foo. Lo genera `foo` cada vez que cambian los colores.\n\
         # Si Starship ya maneja el prompt, no se toca.\n\
         if not set -q STARSHIP_SHELL\nfunction fish_prompt\n    \
         set_color --bold {accent}; echo -n '# '; set_color normal\n    \
         set_color {accent}; echo -n (whoami); set_color {dim}; echo -n ' at '\n    \
         set_color {text}; echo -n (prompt_hostname); set_color {dim}; echo -n ' in '\n    \
         set_color --bold {text}; echo -n (prompt_pwd); set_color normal\n    \
         set -l branch (git symbolic-ref --short HEAD 2>/dev/null; or git rev-parse --short HEAD 2>/dev/null)\n    \
         if test -n \"$branch\"\n        set_color {dim}; echo -n ' on git:'; set_color {accent}; echo -n $branch\n        \
         if test -n \"(git status --porcelain 2>/dev/null)\"\n            set_color {danger}; echo -n ' x'\n        else\n            set_color {text}; echo -n ' o'\n        end\n    end\n    \
         set_color {dim}; echo -n ' ['(date +%T)']'; set_color normal\n    \
         set_color --bold {danger}; echo -n ' $ '; set_color normal\nend\nend\n"
    )
}

/// La primera línea de `starship.toml`: un comentario del archivo generado, no un texto de la interfaz.
const STARSHIP_HEADER: &str =
    "# foo: configuración de Starship con los colores de foo. La genera `foo` cada vez que cambian los colores.\n"; // i18n: no

/// La configuración de Starship con el mismo aspecto y los colores de foo.
pub fn starship_toml(c: &Colors) -> String {
    let Colors { accent, text, dim, danger, .. } = c;
    format!(
        "{STARSHIP_HEADER}add_newline = false\n\
         format = \"[#](bold fg:{accent}) $username$hostname$directory$git_branch$git_status$time$character\"\n\n\
         [username]\nshow_always = true\nformat = \"[$user](fg:{accent}) \"\n\n\
         [hostname]\nssh_only = false\nformat = \"[at](fg:{dim}) [$hostname](fg:{text}) \"\n\n\
         [directory]\ntruncation_length = 3\nformat = \"[in](fg:{dim}) [$path](bold fg:{text}) \"\n\n\
         [git_branch]\nformat = \"[on git:](fg:{dim})[$branch](fg:{accent}) \"\n\n\
         [git_status]\nformat = \"[$all_status$ahead_behind](fg:{danger}) \"\n\n\
         [time]\ndisabled = false\nformat = \"[\\\\[$time\\\\]](fg:{dim}) \"\ntime_format = \"%T\"\n\n\
         [character]\nsuccess_symbol = \"[\\\\$](bold fg:{danger})\"\nerror_symbol = \"[\\\\$](bold fg:{danger})\"\n"
    )
}

/// Los perfiles de Zen que hay (la carpeta que tiene `prefs.js`): el instalado, el de `~/.config/zen`
/// y el de Flatpak.
pub fn zen_profiles(env: &Env) -> Vec<PathBuf> {
    let roots = [
        env.home.join(".zen"),
        env.config_home.join("zen"),
        env.home.join(".var/app/app.zen_browser.zen/.zen"),
    ];
    let mut found = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            if dir.join("prefs.js").is_file() {
                found.push(dir);
            }
        }
    }
    found.sort();
    found
}

/// Escribe `content` solo si es distinto de lo que hay. `true` si cambió.
fn write_if_changed(path: &Path, content: &str) -> io::Result<bool> {
    if fs::read_to_string(path).is_ok_and(|current| current == content) {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // Se escribe en un archivo aparte y se renombra: quien lo lee (niri) nunca ve uno a medias.
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(true)
}

/// La importación que `userChrome.css` necesita para leer `foo.css`.
const IMPORT: &str = "@import url(\"foo.css\");";
const PREF_NAME: &str = "toolkit.legacyUserProfileCustomizations.stylesheets";

/// Deja `userChrome.css` importando `foo.css` (al principio, que es donde `@import` vale) sin tocar lo
/// que ya tenía. `true` si cambió.
fn ensure_import(user_chrome: &Path) -> io::Result<bool> {
    let current = fs::read_to_string(user_chrome).unwrap_or_default();
    if current.lines().any(|l| l.trim() == IMPORT) {
        return Ok(false);
    }
    write_if_changed(user_chrome, &format!("{IMPORT}\n{current}"))
}

/// Las preferencias de Zen que foo fija: la que activa `userChrome.css` y el esquema (claro u oscuro) de la
/// interfaz y de las páginas. Sin esto, con el sistema en «claro» Zen pone el texto negro sobre el fondo
/// oscuro de foo. `dark` sale de los colores del tema (el color base es oscuro).
fn zen_prefs(dark: bool) -> [(&'static str, String); 4] {
    let scheme = if dark { "0" } else { "1" };
    [
        (PREF_NAME, "true".to_string()),
        ("browser.theme.toolbar-theme", scheme.to_string()),
        ("browser.theme.content-theme", scheme.to_string()),
        ("layout.css.prefers-color-scheme.content-override", scheme.to_string()),
    ]
}

/// ¿El color base es oscuro? (luminancia relativa aproximada menor a la mitad).
fn is_dark(base: &str) -> bool {
    let (r, g, b) = rgb(base).unwrap_or((0, 0, 0));
    0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b) < 128.0
}

/// Deja `user.js` con las preferencias de `zen_prefs`: las agrega, o corrige la línea si decía otra
/// cosa. Lo demás del archivo no se toca. `true` si cambió.
fn ensure_prefs(user_js: &Path, dark: bool) -> io::Result<bool> {
    let current = fs::read_to_string(user_js).unwrap_or_default();
    let mut lines: Vec<String> = current.lines().map(String::from).collect();
    let mut changed = false;
    for (name, value) in zen_prefs(dark) {
        let wanted = format!("user_pref(\"{name}\", {value});");
        let mut found = false;
        for line in lines.iter_mut() {
            if line.contains(&format!("\"{name}\"")) && !line.trim_start().starts_with("//") {
                found = true;
                if line.trim() != wanted {
                    *line = wanted.clone();
                    changed = true;
                }
            }
        }
        if !found {
            lines.push(wanted);
            changed = true;
        }
    }
    if !changed {
        return Ok(false);
    }
    write_if_changed(user_js, &(lines.join("\n") + "\n"))
}

/// Escribe los archivos de las apps con los colores ya resueltos, si la configuración lo permite
/// (`theme.apps`), y recarga kitty si su archivo cambió. Es lo que se llama cada vez que los colores
/// pueden haber cambiado.
pub fn apply(config: &crate::Config, resolved: &crate::theme::Resolved) -> Report {
    if !config.theme.apps {
        return Report::default();
    }
    export_now(&config.theme, &resolved.colors)
}

/// Escribe **en la casa de verdad** (`Env::system`) los archivos de las apps que `theme.targets` deja,
/// y recarga las kitty que leen el archivo nuevo. `foo theme export` lo usa aunque `theme.apps` esté
/// apagado (se pidió a mano). Las pruebas usan [`sync`], que no recarga nada.
pub fn export_now(theme: &crate::ThemeSettings, colors: &Colors) -> Report {
    let env = Env::system();
    let mut report = sync(&env, colors, theme);
    if report.written.contains(&env.kitty_file().display().to_string()) {
        let pids = kitty_pids(Path::new("/proc"), &env.config_home.join("kitty"));
        match reload_kitty(&pids) {
            Ok(true) => report.reloaded.push("kitty".into()),
            Ok(false) => {}
            Err(e) => report.errors.push(format!("kitty: {e}")),
        }
    }
    report
}

/// Le pide a esas kitty que relean su configuración (`SIGUSR1`). `true` si había alguna.
fn reload_kitty(pids: &[u32]) -> io::Result<bool> {
    if pids.is_empty() {
        return Ok(false);
    }
    let status = Command::new("kill").args(["-s", "USR1"]).args(pids.iter().map(u32::to_string)).status()?;
    if status.success() {
        Ok(true)
    } else {
        Err(io::Error::other(format!("kill: {status}")))
    }
}

/// El esquema de colores de GNOME (`org.gnome.desktop.interface color-scheme`) que va con estos
/// colores: con él, libadwaita y los portales eligen su variante oscura o clara.
pub fn color_scheme(colors: &Colors) -> &'static str {
    if is_dark(&colors.base) {
        "prefer-dark"
    } else {
        "prefer-light"
    }
}

/// Pone ese esquema con `gsettings`. Cambia una preferencia del escritorio, así que solo lo hace un
/// comando que la persona corre (`foo theme color-scheme`), nunca un cambio de colores ni una prueba.
pub fn set_color_scheme(colors: &Colors) -> io::Result<&'static str> {
    let scheme = color_scheme(colors);
    let status = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "color-scheme", scheme])
        .status()?;
    if status.success() {
        Ok(scheme)
    } else {
        Err(io::Error::other(format!("gsettings: {status}")))
    }
}

/// Escribe los archivos de cada app con los colores `colors`, según `theme` (el redondeo y
/// `theme.targets`). No mira `theme.apps` ni recarga nada: eso es de [`apply`] y [`export_now`].
pub fn sync(env: &Env, colors: &Colors, theme: &crate::ThemeSettings) -> Report {
    let targets = theme.targets;
    let mut report = Report::default();
    let mut note = |what: &Path, result: io::Result<bool>| match result {
        Ok(true) => report.written.push(what.display().to_string()),
        Ok(false) => {}
        Err(e) => report.errors.push(format!("{}: {e}", what.display())),
    };
    // Los prompts de las shells: archivos de foo (nada del usuario); los rc de cada shell los incluyen.
    for (name, content) in [
        ("prompt.bash", prompt_bash(colors)),
        ("prompt.zsh", prompt_zsh(colors)),
        ("prompt.fish", prompt_fish(colors)),
        ("starship.toml", starship_toml(colors)),
    ] {
        let path = env.export_dir().join(name);
        note(&path, write_if_changed(&path, &content));
    }
    let niri = env.niri_file();
    note(&niri, write_if_changed(&niri, &niri_kdl(colors, theme.radius, targets.borders)));
    // GTK, Qt, kitty y foot: un archivo de foo por app, que la configuración de la app incluye.
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    if targets.gtk {
        let [gtk3, gtk4] = env.gtk_files();
        files.push((gtk3, gtk_css(colors, true)));
        files.push((gtk4, gtk_css(colors, false)));
    }
    if targets.qt {
        let [qt5, qt6] = env.qt_files();
        files.push((qt5, qt_conf(colors, false)));
        files.push((qt6, qt_conf(colors, true)));
    }
    if targets.kitty {
        files.push((env.kitty_file(), kitty_conf(colors, &theme.mono_font)));
    }
    if targets.foot {
        files.push((env.foot_file(), foot_ini(colors)));
    }
    if targets.nvim {
        files.push((env.nvim_file(), nvim_lua(&theme.mono_font)));
    }
    for (path, content) in files {
        note(&path, write_if_changed(&path, &content));
    }
    for profile in zen_profiles(env) {
        let chrome = profile.join("chrome");
        let css = chrome.join("foo.css");
        note(&css, write_if_changed(&css, &zen_css(colors)));
        let user_chrome = chrome.join("userChrome.css");
        note(&user_chrome, ensure_import(&user_chrome));
        let user_js = profile.join("user.js");
        note(&user_js, ensure_prefs(&user_js, is_dark(&colors.base)));
    }
    report
}

/// La primera línea de la `~/.config/niri/config.kdl` que crea `food` ([`ensure_niri_config`]).
/// `fooos setup` la reconoce y rehace el archivo desde la config de niri por defecto
/// (`install/fooos/src/niri.rs` repite este texto; una prueba lo compara).
pub const NIRI_CONFIG_MARK: &str = "// foo: created by food";

/// Los archivos de niri de foo, en el orden en que se incluyen (los mismos que `fooos`).
const NIRI_FILES: [&str; 3] = ["foo-layout.kdl", "foo-rules.kdl", "foo-binds.kdl"];

/// La config de niri que crea `food` cuando la persona no tiene una: la de sistema de foo
/// (`/etc/niri/config.kdl`, ADR 0022) más los colores del tema, que la de sistema no puede incluir
/// porque niri no expande `~`. `niri_dir` es `<share>/compositors/niri`. Va en inglés como todo lo
/// que se escribe en los archivos de la persona.
pub fn niri_config(niri_dir: &Path, export_file: &Path) -> String {
    let mut text = format!(
        "{NIRI_CONFIG_MARK} because there was no niri config (ADR 0026).\n\
         // It is foo's system config plus the theme colors, so the focus ring follows the wallpaper.\n\
         // food never touches it again. To keep niri's own defaults too, run `fooos setup`: it rebuilds\n\
         // this file from niri's default config (with a copy in config.kdl.foo-backup).\n\n"
    );
    for file in NIRI_FILES {
        text.push_str(&format!("include \"{}\"\n", niri_dir.join(file).display()));
    }
    text.push_str(&format!("include \"{}\"\n", export_file.display()));
    text
}

/// Crea `~/.config/niri/config.kdl` con [`niri_config`] **solo si no existe** y si ya están los
/// archivos que incluye (los de foo en `niri_dir` y los colores del tema): niri no carga una config
/// con un `include` que falta. Nunca cambia una config que ya está. Devuelve si la creó.
///
/// niri usa `/etc/niri/config.kdl` mientras no hay config propia y pasa a la nueva en cuanto aparece,
/// sin reiniciar (probado con niri 26.04).
pub fn ensure_niri_config(env: &Env, niri_dir: &Path) -> io::Result<bool> {
    // Con `NIRI_CONFIG` niri lee otro archivo: el de `~/.config/niri` no lo usaría.
    if std::env::var_os("NIRI_CONFIG").is_some_and(|v| !v.is_empty()) {
        return Ok(false);
    }
    let config = env.config_home.join("niri/config.kdl");
    // `symlink_metadata` y no `exists`: un enlace roto (dotfiles con stow o chezmoi) también es de la
    // persona y no se reemplaza.
    if fs::symlink_metadata(&config).is_ok() {
        return Ok(false);
    }
    let export = env.niri_file();
    if !export.exists() || !NIRI_FILES.iter().all(|f| niri_dir.join(f).exists()) {
        return Ok(false);
    }
    let dir = env.config_home.join("niri");
    fs::create_dir_all(&dir)?;
    // Se escribe aparte y se enlaza con `hard_link`, que falla si `config.kdl` apareció en el medio
    // (otro programa, `fooos setup`): niri nunca ve un archivo a medias y nada se pisa.
    let tmp = dir.join(format!(".config.kdl.food-{}", std::process::id()));
    fs::write(&tmp, niri_config(niri_dir, &export))?;
    let linked = fs::hard_link(&tmp, &config);
    let _ = fs::remove_file(&tmp);
    match linked {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors() -> Colors {
        Colors {
            base: "#101418".into(),
            surface: "#1c2024".into(),
            accent: "#8ecdf6".into(),
            text: "#e0e2e8".into(),
            dim: "#c0c7cd".into(),
            danger: "#ffb4ab".into(),
            roles: Default::default(),
        }
    }

    fn env(name: &str) -> Env {
        let root = std::env::temp_dir().join(format!("foo-export-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Env { home: root.clone(), config_home: root.join(".config") }
    }

    /// La configuración de antes de `theme.targets`: solo niri (con el anillo), los prompts y Zen.
    fn plain(radius: u32) -> crate::ThemeSettings {
        let targets =
            Targets { gtk: false, qt: false, kitty: false, foot: false, nvim: false, borders: true };
        crate::ThemeSettings { radius, targets, ..Default::default() }
    }

    fn zen_profile(env: &Env) -> PathBuf {
        let dir = env.home.join(".zen/abcd.Default");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("prefs.js"), "// prefs\n").unwrap();
        dir
    }

    #[test]
    fn niri_gets_a_one_pixel_ring_only_on_the_active_window_in_the_accent_color() {
        let text = niri_kdl(&colors(), 12, true);
        assert!(text.contains("gaps 8") && text.contains("border {\n        off\n    }"), "{text}");
        assert!(text.contains("width 1") && text.contains("active-color \"#8ecdf6\""), "{text}");
        assert!(text.contains("inactive-color \"#00000000\""), "la inactiva es transparente: {text}");
        // Las esquinas: el redondeo pedido, con el contenido recortado a la forma.
        assert!(
            text.contains("geometry-corner-radius 12") && text.contains("clip-to-geometry true"),
            "{text}"
        );
        assert!(
            niri_kdl(&colors(), 0, true).contains("geometry-corner-radius 0"),
            "0 también se escribe: se pisa lo de antes"
        );
        assert!(niri_kdl(&colors(), 20, true).contains("geometry-corner-radius 20"));
    }

    #[test]
    fn food_creates_the_niri_config_only_when_there_is_none() {
        let env = env("niriconfig");
        let share = env.home.join("share/compositors/niri");
        let config = env.config_home.join("niri/config.kdl");
        // Sin los colores del tema todavía no: niri no carga un `include` que falta.
        fs::create_dir_all(&share).unwrap();
        for file in NIRI_FILES {
            fs::write(share.join(file), "// foo\n").unwrap();
        }
        assert!(!ensure_niri_config(&env, &share).unwrap());
        assert!(!config.exists());
        // Con los colores, se crea con los tres archivos de foo y los colores al final.
        sync(&env, &colors(), &plain(12));
        assert!(ensure_niri_config(&env, &share).unwrap());
        let text = fs::read_to_string(&config).unwrap();
        assert!(text.starts_with(NIRI_CONFIG_MARK), "{text}");
        let includes: Vec<&str> = text.lines().filter(|l| l.starts_with("include")).collect();
        assert_eq!(includes.len(), 4, "{text}");
        assert!(includes[0].ends_with("compositors/niri/foo-layout.kdl\""), "{text}");
        assert!(includes[3].ends_with("foo/export/niri.kdl\""), "los colores van al final: {text}");
        // Una config que ya está no se toca nunca, aunque sea la que creó food.
        fs::write(&config, "// mía\n").unwrap();
        assert!(!ensure_niri_config(&env, &share).unwrap());
        assert_eq!(fs::read_to_string(&config).unwrap(), "// mía\n");
        // Un enlace roto (dotfiles que todavía no se aplicaron) también es de la persona.
        fs::remove_file(&config).unwrap();
        std::os::unix::fs::symlink(env.home.join("dotfiles/niri.kdl"), &config).unwrap();
        assert!(!ensure_niri_config(&env, &share).unwrap());
        assert!(fs::symlink_metadata(&config).unwrap().file_type().is_symlink(), "el enlace sigue");
        // Sin los archivos de foo (una compilación sin instalar), tampoco.
        let env = env_without_config(&env);
        assert!(!ensure_niri_config(&env, &env.home.join("nothing")).unwrap());
        // No quedan temporales.
        let left: Vec<_> = fs::read_dir(env.config_home.join("niri")).unwrap().flatten().collect();
        assert!(left.is_empty(), "{left:?}");
    }

    fn env_without_config(env: &Env) -> Env {
        let _ = fs::remove_file(env.config_home.join("niri/config.kdl"));
        env.clone()
    }

    #[test]
    fn fooos_knows_the_mark_of_the_config_food_creates() {
        let fooos =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../install/fooos/src/niri.rs"))
                .unwrap();
        assert!(
            fooos.contains(&format!("\"{NIRI_CONFIG_MARK}\"")),
            "fooos tiene que reconocer {NIRI_CONFIG_MARK:?}"
        );
    }

    #[test]
    fn without_zen_only_the_niri_file_is_written_and_a_second_run_changes_nothing() {
        let env = env("nozen");
        let first = sync(&env, &colors(), &plain(12));
        assert!(first.written.contains(&env.niri_file().display().to_string()), "{first:?}");
        assert_eq!(first.written.len(), 5, "niri y los cuatro prompts: {first:?}");
        assert!(first.errors.is_empty());
        assert!(!env.home.join(".zen").exists(), "no se crea nada de Zen si no está");
        assert_eq!(sync(&env, &colors(), &plain(12)), Report::default(), "idempotente");
        // Con otros colores se reescribe.
        let mut other = colors();
        other.accent = "#ff0000".into();
        assert_eq!(sync(&env, &other, &plain(12)).written.len(), 5, "el acento está en todos");
        assert!(fs::read_to_string(env.niri_file()).unwrap().contains("#ff0000"));
    }

    #[test]
    fn zen_css_sets_the_color_scheme_of_the_theme() {
        let css = zen_css(&colors());
        assert!(
            css.contains("--tab-text-color: #e0e2e8 !important")
                && css.contains("color-scheme: dark !important")
                && css.contains("--toolbar-color-scheme: dark"),
            "{css}"
        );
        let light = Colors { base: "#f5f5f5".into(), ..colors() };
        assert!(zen_css(&light).contains("color-scheme: light !important"));
    }

    #[test]
    fn zen_css_hides_the_window_buttons() {
        let css = zen_css(&colors());
        assert!(
            css.contains(".titlebar-buttonbox-container") && css.contains("display: none !important"),
            "{css}"
        );
    }

    #[test]
    fn zen_gets_its_stylesheet_the_import_and_the_preference_keeping_what_was_there() {
        let env = env("zen");
        let profile = zen_profile(&env);
        fs::create_dir_all(profile.join("chrome")).unwrap();
        fs::write(profile.join("chrome/userChrome.css"), "/* mío */\n#nav-bar { color: red; }\n").unwrap();
        fs::write(profile.join("user.js"), "user_pref(\"a.b\", 1);\nuser_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", false);\n").unwrap();
        let report = sync(&env, &colors(), &plain(12));
        assert!(report.errors.is_empty(), "{report:?}");
        let css = fs::read_to_string(profile.join("chrome/foo.css")).unwrap();
        assert!(
            css.contains("--zen-primary-color: #8ecdf6") && css.contains("--toolbar-bgcolor: #101418"),
            "{css}"
        );
        let chrome = fs::read_to_string(profile.join("chrome/userChrome.css")).unwrap();
        assert!(chrome.starts_with("@import url(\"foo.css\");\n/* mío */"), "{chrome}");
        assert!(chrome.contains("#nav-bar { color: red; }"));
        let js = fs::read_to_string(profile.join("user.js")).unwrap();
        assert!(js.contains("user_pref(\"a.b\", 1);"), "{js}");
        assert!(js.contains("stylesheets\", true);") && !js.contains("false"), "{js}");
        // Una segunda vez no cambia nada (ni agrega la importación otra vez).
        assert_eq!(sync(&env, &colors(), &plain(12)), Report::default());
        assert_eq!(fs::read_to_string(profile.join("chrome/userChrome.css")).unwrap(), chrome);
    }

    #[test]
    fn the_prompts_carry_the_foo_colors_in_each_shell_and_step_aside_for_starship() {
        let c = colors();
        let bash = prompt_bash(&c);
        // #8ecdf6 = 142;205;246, el acento del usuario; el signo es el color de peligro (#ffb4ab = 255;180;171).
        assert!(bash.contains("38;2;142;205;246m") && bash.contains("1;38;2;255;180;171m"), "{bash}");
        assert!(
            bash.contains("PS1=") && bash.contains("STARSHIP_SHELL") && bash.contains("on git:"),
            "{bash}"
        );
        let zsh = prompt_zsh(&c);
        assert!(
            zsh.contains("%F{#8ecdf6}") && zsh.contains("PROMPT=") && zsh.contains("%F{#ffb4ab}"),
            "{zsh}"
        );
        let fish = prompt_fish(&c);
        assert!(fish.contains("set_color --bold 8ecdf6") && fish.contains("function fish_prompt"), "{fish}");
        let starship = starship_toml(&c);
        assert!(
            starship.contains("fg:#8ecdf6")
                && starship.contains("[username]")
                && starship.contains("fg:#ffb4ab"),
            "{starship}"
        );
        // Con otro acento, cambian los cuatro.
        let mut other = c.clone();
        other.accent = "#ff0000".into();
        assert!(prompt_bash(&other).contains("38;2;255;0;0m") && prompt_zsh(&other).contains("%F{#ff0000}"));
        assert!(
            prompt_fish(&other).contains("--bold ff0000") && starship_toml(&other).contains("fg:#ff0000")
        );
    }

    #[test]
    fn a_new_profile_without_files_gets_them_created() {
        let env = env("zen-new");
        let profile = zen_profile(&env);
        sync(&env, &colors(), &plain(12));
        assert_eq!(
            fs::read_to_string(profile.join("chrome/userChrome.css")).unwrap(),
            "@import url(\"foo.css\");\n"
        );
        assert_eq!(
            fs::read_to_string(profile.join("user.js")).unwrap(),
            "user_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", true);\n\
             user_pref(\"browser.theme.toolbar-theme\", 0);\n\
             user_pref(\"browser.theme.content-theme\", 0);\n\
             user_pref(\"layout.css.prefers-color-scheme.content-override\", 0);\n"
        );
    }

    #[test]
    fn zen_gets_the_color_scheme_of_the_theme_and_a_wrong_line_is_fixed() {
        assert!(is_dark("#090f10") && !is_dark("#f5f5f5"));
        let env = env("zen-scheme");
        let profile = zen_profile(&env);
        fs::write(
            profile.join("user.js"),
            "user_pref(\"browser.theme.toolbar-theme\", 1);\nuser_pref(\"mío\", 5);\n",
        )
        .unwrap();
        sync(&env, &colors(), &plain(12));
        let js = fs::read_to_string(profile.join("user.js")).unwrap();
        assert!(
            js.contains("\"browser.theme.toolbar-theme\", 0);") && js.contains("user_pref(\"mío\", 5);"),
            "{js}"
        );
        let light = Colors { base: "#f5f5f5".into(), ..colors() };
        sync(&env, &light, &plain(12));
        let js = fs::read_to_string(profile.join("user.js")).unwrap();
        assert!(js.contains("\"browser.theme.content-theme\", 1);"), "{js}");
    }

    #[test]
    fn profiles_are_found_in_the_three_places_and_only_if_they_have_prefs() {
        let env = env("places");
        for dir in [".zen/a", ".config/zen/b", ".var/app/app.zen_browser.zen/.zen/c"] {
            let p = env.home.join(dir);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("prefs.js"), "").unwrap();
        }
        fs::create_dir_all(env.home.join(".zen/sin-prefs")).unwrap();
        assert_eq!(zen_profiles(&env).len(), 3);
    }

    // --- theme.targets: GTK, Qt, kitty, foot y el borde de niri (ADR 0012) ---

    /// La configuración por defecto, con foot prendido: todas las apps.
    fn every_target() -> crate::ThemeSettings {
        let mut theme = crate::ThemeSettings::default();
        theme.targets.foot = true;
        theme
    }

    fn foo_dark() -> Colors {
        crate::theme::load_in(Path::new("/nonexistent"), "foo").unwrap().colors
    }

    fn written(report: &Report, path: &Path) -> bool {
        report.written.contains(&path.display().to_string())
    }

    #[test]
    fn targets_default_to_everything_but_foot_and_are_config_keys() {
        let targets = crate::Config::default().theme.targets;
        assert_eq!(
            targets,
            Targets { gtk: true, qt: true, kitty: true, foot: false, nvim: true, borders: true }
        );
        let dir = env("config-keys");
        let file = dir.home.join("config.json");
        let config = crate::set_in(&file, "theme.targets.foot", "true").unwrap();
        assert!(config.theme.targets.foot && config.theme.targets.gtk, "el resto queda como estaba");
        assert_eq!(config.get("theme.targets.foot"), Some(serde_json::json!(true)));
        let config = crate::set_in(&file, "theme.targets.borders", "false").unwrap();
        assert!(!config.theme.targets.borders && config.theme.targets.foot);
        assert!(crate::set_in(&file, "theme.targets.nope", "true").is_err());
        assert!(crate::set_in(&file, "theme.targets.gtk", "tal vez").is_err());
        // Un archivo viejo, sin `targets`, toma los de por defecto; uno a medias completa el resto.
        fs::write(&file, r#"{"theme": {"apps": true}}"#).unwrap();
        assert_eq!(crate::load_from(&file).unwrap().theme.targets, Targets::default());
        fs::write(&file, r#"{"theme": {"targets": {"qt": false}}}"#).unwrap();
        let targets = crate::load_from(&file).unwrap().theme.targets;
        assert!(!targets.qt && targets.gtk && targets.kitty && !targets.foot && targets.borders);
    }

    #[test]
    fn apps_off_writes_nothing_and_touches_nothing() {
        let mut config = crate::Config::default();
        config.theme.apps = false;
        let resolved = crate::theme::Resolved {
            name: "foo".into(),
            style: "material".into(),
            source: "theme".into(),
            image: None,
            colors: foo_dark(),
            overridden: Vec::new(),
            error: None,
        };
        // Con `theme.apps` apagado ni siquiera se mira la casa: devuelve sin hacer nada.
        assert_eq!(apply(&config, &resolved), Report::default());
    }

    #[test]
    fn every_target_writes_its_own_file_and_a_second_run_changes_nothing() {
        let env = env("targets");
        let first = sync(&env, &foo_dark(), &every_target());
        assert!(first.errors.is_empty(), "{first:?}");
        let [gtk3, gtk4] = env.gtk_files();
        let [qt5, qt6] = env.qt_files();
        for file in [
            &gtk3,
            &gtk4,
            &qt5,
            &qt6,
            &env.kitty_file(),
            &env.foot_file(),
            &env.nvim_file(),
            &env.niri_file(),
        ] {
            assert!(written(&first, file), "{} en {first:?}", file.display());
        }
        assert_eq!(first.written.len(), 12, "niri, los 4 prompts y las 7 de las apps: {first:?}");
        assert!(first.reloaded.is_empty(), "sync nunca recarga nada");
        // Solo archivos de foo: ninguno de la configuración de la persona.
        for theirs in
            ["gtk-3.0/gtk.css", "gtk-4.0/gtk.css", "kitty/kitty.conf", "foot/foot.ini", "qt5ct/qt5ct.conf"]
        {
            assert!(!env.config_home.join(theirs).exists(), "{theirs}");
        }
        assert_eq!(sync(&env, &foo_dark(), &every_target()), Report::default(), "idempotente");
        // Con otro acento se reescriben todos menos `nvim.lua`, que no lleva colores.
        let other = Colors { accent: "#ff8800".into(), ..foo_dark() };
        let again = sync(&env, &other, &every_target());
        assert_eq!(again.written.len(), 11, "{again:?}");
        assert!(!written(&again, &env.nvim_file()));
        assert!(fs::read_to_string(env.kitty_file()).unwrap().contains("#ff8800"));
    }

    #[test]
    fn the_monospace_font_goes_to_kitty_and_neovim_and_only_when_it_is_set() {
        let env = env("mono-font");
        // Sin tipografía elegida foo no opina: ni `font_family` en kitty ni `guifont` en neovim.
        sync(&env, &foo_dark(), &every_target());
        let kitty = fs::read_to_string(env.kitty_file()).unwrap();
        let nvim = fs::read_to_string(env.nvim_file()).unwrap();
        assert!(!kitty.contains("font_family") && !nvim.contains("guifont ="), "{kitty}{nvim}");
        // Elegida: kitty la recibe como `font_family` (sin tocar `font_size`) y neovim como `guifont`.
        let mut theme = every_target();
        theme.mono_font = "JetBrains Mono".into();
        let report = sync(&env, &foo_dark(), &theme);
        assert!(written(&report, &env.kitty_file()) && written(&report, &env.nvim_file()), "{report:?}");
        let kitty = fs::read_to_string(env.kitty_file()).unwrap();
        assert!(kitty.contains("\nfont_family JetBrains Mono\n") && !kitty.contains("font_size"), "{kitty}");
        let nvim = fs::read_to_string(env.nvim_file()).unwrap();
        assert!(nvim.contains("vim.o.guifont = \"JetBrains Mono:h\" .. size"), "{nvim}");
        // Idempotente, y volver a vaciarla saca la tipografía de los dos archivos.
        assert_eq!(sync(&env, &foo_dark(), &theme), Report::default());
        theme.mono_font.clear();
        let report = sync(&env, &foo_dark(), &theme);
        assert!(written(&report, &env.kitty_file()) && written(&report, &env.nvim_file()), "{report:?}");
        assert!(!fs::read_to_string(env.kitty_file()).unwrap().contains("font_family"));
        assert!(!fs::read_to_string(env.nvim_file()).unwrap().contains("guifont ="));
    }

    #[test]
    fn the_neovim_file_keeps_the_size_and_says_how_to_load_it() {
        let lua = nvim_lua("Hack Nerd Font");
        assert!(lua.contains("pcall(dofile, vim.fn.expand(\"~/.config/foo/export/nvim.lua\"))"), "{lua}");
        // El tamaño que ya tenga `guifont` se conserva; sin tamaño, 12.
        assert!(lua.contains("match(\":h([%d%.]+)\") or \"12\""), "{lua}");
        assert!(lua.contains("vim.o.guifont = \"Hack Nerd Font:h\" .. size"), "{lua}");
        // Sin tipografía solo quedan los comentarios: cargarlo no hace nada.
        assert!(nvim_lua("").lines().all(|l| l.starts_with("--")), "{}", nvim_lua(""));
    }

    #[test]
    fn each_app_gets_the_font_only_if_its_own_target_is_on() {
        let mut theme = every_target();
        theme.mono_font = "Hack".into();
        // Kitty apagado: la tipografía no llega a kitty, pero neovim la sigue recibiendo.
        theme.targets.kitty = false;
        let no_kitty = env("mono-font-no-kitty");
        sync(&no_kitty, &foo_dark(), &theme);
        assert!(!no_kitty.kitty_file().exists());
        assert!(fs::read_to_string(no_kitty.nvim_file()).unwrap().contains("\"Hack:h\""));
        // Neovim apagado: no se crea su archivo.
        theme.targets.kitty = true;
        theme.targets.nvim = false;
        let no_nvim = env("mono-font-no-nvim");
        sync(&no_nvim, &foo_dark(), &theme);
        assert!(!no_nvim.nvim_file().exists());
        assert!(fs::read_to_string(no_nvim.kitty_file()).unwrap().contains("font_family Hack\n"));
    }

    #[test]
    fn the_users_own_files_are_never_touched() {
        let env = env("theirs");
        let mine = [
            ("gtk-3.0/gtk.css", "@import 'foo.css';\nwindow { color: red; }\n"),
            ("gtk-4.0/gtk.css", "/* mío */\n"),
            ("kitty/kitty.conf", "font_size 12\ninclude foo-theme.conf\n"),
            ("foot/foot.ini", "[main]\ninclude=~/.config/foot/foo-theme.ini\n"),
            ("qt6ct/qt6ct.conf", "[Appearance]\ncustom_palette=true\n"),
        ];
        for (path, text) in mine {
            let path = env.config_home.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        sync(&env, &foo_dark(), &every_target());
        for (path, text) in mine {
            assert_eq!(fs::read_to_string(env.config_home.join(path)).unwrap(), text, "{path}");
        }
    }

    #[test]
    fn a_target_turned_off_is_not_written() {
        let some = env("targets-off");
        let report = sync(&some, &foo_dark(), &crate::ThemeSettings::default());
        assert!(!some.foot_file().exists(), "foot viene apagado: {report:?}");
        assert!(some.kitty_file().exists() && some.gtk_files()[1].exists() && some.qt_files()[0].exists());
        let targets =
            Targets { gtk: false, qt: false, kitty: false, foot: false, nvim: false, borders: true };
        let theme = crate::ThemeSettings { targets, ..Default::default() };
        let none = env("targets-none");
        let report = sync(&none, &foo_dark(), &theme);
        assert_eq!(report.written.len(), 5, "niri y los prompts: {report:?}");
        for dir in ["gtk-3.0", "gtk-4.0", "qt5ct", "qt6ct", "kitty", "foot"] {
            assert!(!none.config_home.join(dir).exists(), "{dir}");
        }
    }

    #[test]
    fn the_layout_file_has_the_same_gaps_as_the_export() {
        let layout = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compositors/niri/foo-layout.kdl"),
        )
        .unwrap();
        let gaps: Vec<&str> = layout.lines().map(str::trim).filter(|l| l.starts_with("gaps ")).collect();
        assert_eq!(gaps, [format!("gaps {NIRI_GAPS}")], "foo-layout.kdl y NIRI_GAPS no coinciden");
    }

    #[test]
    fn borders_off_keeps_the_gaps_and_corners_but_not_the_ring() {
        let text = niri_kdl(&colors(), 12, false);
        assert!(text.contains("gaps 8") && text.contains("geometry-corner-radius 12"), "{text}");
        assert!(
            !text.contains("focus-ring") && !text.contains("border") && !text.contains("#8ecdf6"),
            "{text}"
        );
        assert!(text.contains("layout {\n    gaps 8\n}\n"), "{text}");
        // Apagarlo reescribe niri.kdl sin el anillo.
        let env = env("borders");
        sync(&env, &colors(), &plain(12));
        let mut theme = plain(12);
        theme.targets.borders = false;
        assert!(written(&sync(&env, &colors(), &theme), &env.niri_file()));
        assert!(!fs::read_to_string(env.niri_file()).unwrap().contains("focus-ring"));
    }

    #[test]
    fn gtk_gets_the_libadwaita_names_and_gtk3_also_the_old_ones() {
        let c = foo_dark();
        let gtk4 = gtk_css(&c, false);
        for line in [
            "@define-color window_bg_color #141218;",
            "@define-color window_fg_color #e6e0e9;",
            "@define-color view_bg_color #0f0d13;",
            "@define-color headerbar_bg_color #211f26;",
            "@define-color card_bg_color #211f26;",
            "@define-color popover_bg_color #2b2930;",
            "@define-color dialog_bg_color #2b2930;",
            "@define-color accent_bg_color #d0bcff;",
            "@define-color accent_color #d0bcff;",
            "@define-color accent_fg_color #381e72;",
            "@define-color destructive_bg_color #f2b8b5;",
            "@define-color destructive_fg_color #601410;",
            "@define-color sidebar_bg_color #1d1b20;",
        ] {
            assert!(gtk4.contains(line), "{line}\n{gtk4}");
        }
        assert!(gtk4.contains("@import 'foo.css';"), "dice cómo se incluye");
        assert!(!gtk4.contains("theme_bg_color"), "los nombres viejos son solo de GTK 3");
        // libadwaita 1.6 en adelante lee variables de CSS: van también, con los mismos colores.
        for var in
            ["  --window-bg-color: #141218;", "  --accent-bg-color: #d0bcff;", "  --view-bg-color: #0f0d13;"]
        {
            assert!(gtk4.contains(var), "{var}\n{gtk4}");
        }
        assert!(gtk4.contains(":root {\n") && gtk4.ends_with("}\n"));
        let gtk3 = gtk_css(&c, true);
        assert!(gtk3.contains("@define-color theme_bg_color #141218;") && gtk3.contains("window_bg_color"));
        assert!(!gtk3.contains(":root"), "GTK 3 no tiene variables de CSS");
        // Cada línea es un `@define-color` con un color o un rgba.
        for line in gtk3.lines().filter(|l| !l.starts_with("/*") && !l.starts_with(" *")) {
            assert!(line.starts_with("@define-color ") && line.ends_with(';'), "{line}");
        }
        // El tema claro deja el fondo claro y el texto oscuro.
        let light = crate::theme::load_in(Path::new("/nonexistent"), "foo-light").unwrap().colors;
        let css = gtk_css(&light, false);
        assert!(css.contains("window_bg_color #fef7ff;") && css.contains("view_bg_color #ffffff;"), "{css}");
    }

    #[test]
    fn qt_gets_one_color_per_palette_role() {
        let c = foo_dark();
        for (qt6, count) in [(false, 21), (true, 22)] {
            let conf = qt_conf(&c, qt6);
            assert!(conf.contains("[ColorScheme]\n"), "{conf}");
            for key in ["active_colors=", "disabled_colors=", "inactive_colors="] {
                let line = conf.lines().find(|l| l.starts_with(key)).unwrap();
                let list: Vec<&str> = line[key.len()..].split(", ").collect();
                assert_eq!(list.len(), count, "{key} qt6={qt6}");
                assert!(list.iter().all(|x| x.len() == 9 && x.starts_with("#ff")), "{line}");
            }
            let active = conf.lines().find(|l| l.starts_with("active_colors=")).unwrap();
            // WindowText es el texto, Window el fondo y Highlight el acento.
            let list: Vec<&str> = active["active_colors=".len()..].split(", ").collect();
            assert_eq!((list[0], list[10], list[12]), ("#ffe6e0e9", "#ff141218", "#ffd0bcff"));
        }
    }

    #[test]
    fn kitty_and_foot_get_the_terminal_colors() {
        let c = foo_dark();
        let kitty = kitty_conf(&c, "");
        for line in
            ["foreground #e6e0e9\n", "background #141218\n", "cursor #d0bcff\n", "url_color #d0bcff\n"]
        {
            assert!(kitty.contains(line), "{line}{kitty}");
        }
        assert!(kitty.contains("selection_background #4f378b\n") && kitty.contains("active_tab_background"));
        let palette = ansi(&c);
        for (i, color) in palette.iter().enumerate() {
            assert!(kitty.contains(&format!("\ncolor{i} {color}\n")), "color{i}");
        }
        assert!(kitty.contains("include foo-theme.conf"), "dice cómo se incluye");
        assert!(
            kitty.contains("window_padding_width 8\n")
                && kitty.contains("adjust_line_height 110%\n")
                && kitty.contains("cursor_trail 5\n")
                && kitty.contains("cursor_trail_decay 0.1 0.4\n")
                && kitty.contains("cursor_trail_start_threshold 2\n"),
            "aire, alto de línea y estela del cursor: {kitty}"
        );
        let foot = foot_ini(&c);
        assert!(foot.contains("[colors]\nforeground=e6e0e9\nbackground=141218\n"), "{foot}");
        assert!(foot.contains("regular0=") && foot.contains("bright7=") && foot.contains("urls=d0bcff"));
        let values = foot.lines().filter(|l| !l.starts_with('#') && l.contains('='));
        for line in values {
            let value = line.split_once('=').unwrap().1;
            assert!(value.len() == 6 && !value.contains('#'), "foot quiere rrggbb: {line}");
        }
    }

    #[test]
    fn the_ansi_colors_read_well_on_every_builtin_theme() {
        for info in crate::theme::list_in(Path::new("/nonexistent")) {
            let mut c = info.colors.clone();
            c.complete();
            let palette = ansi(&c);
            assert!(
                palette.iter().all(|x| crate::theme::parse_color(x).is_some()),
                "{}: {palette:?}",
                info.name
            );
            for i in (1..7).chain(9..15) {
                let ratio = crate::theme::contrast(&palette[i], &c.base).unwrap();
                assert!(ratio >= 4.5, "{} color{i} {} sobre {}: {ratio:.2}", info.name, palette[i], c.base);
            }
            assert_eq!(
                palette[15],
                if is_dark(&c.base) { c.text.clone() } else { c.roles.surface_container_lowest.clone() }
            );
        }
        // El rojo es el `danger` del tema cuando ya se lee bien.
        assert_eq!(ansi(&foo_dark())[1], "#f2b8b5");
    }

    #[test]
    fn only_the_kitty_instances_that_read_this_config_are_reloaded() {
        let env = env("proc");
        let proc = env.home.join("proc");
        let fake = |pid: &str, comm: &str, environ: &str| {
            let dir = proc.join(pid);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("comm"), format!("{comm}\n")).unwrap();
            fs::write(dir.join("environ"), environ.replace(';', "\0")).unwrap();
        };
        let home = env.home.display().to_string();
        fake("10", "kitty", &format!("HOME={home};PATH=/usr/bin;"));
        fake("11", "kitty", &format!("HOME={home};XDG_CONFIG_HOME={home}/.config;"));
        fake("12", "kitty", "HOME=/home/otra;");
        fake("13", "bash", &format!("HOME={home};"));
        fake("14", "kitty", &format!("HOME={home};KITTY_CONFIG_DIRECTORY=/etc/kitty;"));
        fake("self", "kitty", &format!("HOME={home};"));
        fs::create_dir_all(proc.join("15")).unwrap(); // sin comm (un proceso que ya terminó)
        assert_eq!(kitty_pids(&proc, &env.config_home.join("kitty")), vec![10, 11]);
        assert_eq!(kitty_pids(&proc, Path::new("/etc/kitty")), vec![14]);
        assert!(kitty_pids(&env.home.join("no-hay"), Path::new("/x")).is_empty());
    }

    #[test]
    fn the_gnome_color_scheme_follows_the_base_color() {
        assert_eq!(color_scheme(&foo_dark()), "prefer-dark");
        let light = crate::theme::load_in(Path::new("/nonexistent"), "foo-light").unwrap().colors;
        assert_eq!(color_scheme(&light), "prefer-light");
    }
}
