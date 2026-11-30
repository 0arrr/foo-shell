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
//! Todo es idempotente: si el contenido no cambió, no se escribe. Un error en una app no impide las otras.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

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
}

/// Qué pasó.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Report {
    /// Los archivos que cambiaron.
    pub written: Vec<String>,
    /// Lo que no se pudo hacer, con la causa.
    pub errors: Vec<String>,
}

/// El aspecto de las ventanas en niri: separación de 4 px, sin borde fijo, un anillo de 1 px solo en
/// la ventana activa, del color de acento (el de la ventana inactiva es transparente), y las esquinas
/// redondeadas `radius` px (el contenido de la ventana se recorta a esa forma).
pub fn niri_kdl(colors: &Colors, radius: u32) -> String {
    format!(
        "// foo: generado por `foo` cada vez que cambian los colores. No lo edites: se reescribe.\n\
         // Para usarlo, la configuración de niri tiene que incluirlo (ver compositors/README.md).\n\
         layout {{\n    gaps 4\n    border {{\n        off\n    }}\n    focus-ring {{\n        on\n        width 1\n        \
         active-color \"{accent}\"\n        inactive-color \"#00000000\"\n    }}\n}}\n\n\
         window-rule {{\n    geometry-corner-radius {radius}\n    clip-to-geometry true\n}}\n",
        accent = colors.accent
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
         __fu_accent={accent_b}\n__fu_user={accent}\n__fu_host={text}\n__fu_dir={text_b}\n__fu_muted={dim}\n\
         __fu_dirty={danger}\n__fu_sign={danger_b}\n__fu_reset=$'\\001\\e[0m\\002'\n\
         __fu_git() {{\n    local b\n    b=$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null) || return\n    \
         if [ -n \"$(git status --porcelain 2>/dev/null)\" ]; then\n        printf ' %son git:%s%s %sx' \"$__fu_muted\" \"$__fu_user\" \"$b\" \"$__fu_dirty\"\n    \
         else\n        printf ' %son git:%s%s %so' \"$__fu_muted\" \"$__fu_user\" \"$b\" \"$__fu_host\"\n    fi\n}}\n\
         PS1='${{__fu_accent}}#${{__fu_reset}} ${{__fu_user}}\\u ${{__fu_muted}}at ${{__fu_host}}\\h ${{__fu_muted}}in ${{__fu_dir}}\\w${{__fu_reset}}$(__fu_git) ${{__fu_muted}}[\\t]${{__fu_reset}} ${{__fu_sign}}\\$ ${{__fu_reset}}'\n"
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
         __fu_git() {{\n  local b\n  b=$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null) || return\n  \
         if [[ -n $(git status --porcelain 2>/dev/null) ]]; then\n    print -n \" %F{{{dim}}}on git:%F{{{accent}}}$b %F{{{danger}}}x\"\n  \
         else\n    print -n \" %F{{{dim}}}on git:%F{{{accent}}}$b %F{{{text}}}o\"\n  fi\n}}\n\
         PROMPT='%B%F{{{accent}}}#%b %F{{{accent}}}%n %F{{{dim}}}at %F{{{text}}}%m %F{{{dim}}}in %B%F{{{text}}}%~%b$(__fu_git) %F{{{dim}}}[%*]%f %B%F{{{danger}}}%#%b%f '\n"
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
/// (`theme.apps`). Es lo que se llama cada vez que los colores pueden haber cambiado.
pub fn apply(config: &crate::Config, resolved: &crate::theme::Resolved) -> Report {
    if !config.theme.apps {
        return Report::default();
    }
    sync(&Env::system(), &resolved.colors, config.theme.radius)
}

/// Escribe los archivos de cada app con los colores `colors`.
pub fn sync(env: &Env, colors: &Colors, radius: u32) -> Report {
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
    note(&niri, write_if_changed(&niri, &niri_kdl(colors, radius)));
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
        }
    }

    fn env(name: &str) -> Env {
        let root = std::env::temp_dir().join(format!("foo-export-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Env { home: root.clone(), config_home: root.join(".config") }
    }

    fn zen_profile(env: &Env) -> PathBuf {
        let dir = env.home.join(".zen/abcd.Default");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("prefs.js"), "// prefs\n").unwrap();
        dir
    }

    #[test]
    fn niri_gets_a_one_pixel_ring_only_on_the_active_window_in_the_accent_color() {
        let text = niri_kdl(&colors(), 12);
        assert!(text.contains("gaps 4") && text.contains("border {\n        off\n    }"), "{text}");
        assert!(text.contains("width 1") && text.contains("active-color \"#8ecdf6\""), "{text}");
        assert!(text.contains("inactive-color \"#00000000\""), "la inactiva es transparente: {text}");
        // Las esquinas: el redondeo pedido, con el contenido recortado a la forma.
        assert!(
            text.contains("geometry-corner-radius 12") && text.contains("clip-to-geometry true"),
            "{text}"
        );
        assert!(
            niri_kdl(&colors(), 0).contains("geometry-corner-radius 0"),
            "0 también se escribe: se pisa lo de antes"
        );
        assert!(niri_kdl(&colors(), 20).contains("geometry-corner-radius 20"));
    }

    #[test]
    fn without_zen_only_the_niri_file_is_written_and_a_second_run_changes_nothing() {
        let env = env("nozen");
        let first = sync(&env, &colors(), 12);
        assert!(first.written.contains(&env.niri_file().display().to_string()), "{first:?}");
        assert_eq!(first.written.len(), 5, "niri y los cuatro prompts: {first:?}");
        assert!(first.errors.is_empty());
        assert!(!env.home.join(".zen").exists(), "no se crea nada de Zen si no está");
        assert_eq!(sync(&env, &colors(), 12), Report::default(), "idempotente");
        // Con otros colores se reescribe.
        let mut other = colors();
        other.accent = "#ff0000".into();
        assert_eq!(sync(&env, &other, 12).written.len(), 5, "el acento está en todos");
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
        let report = sync(&env, &colors(), 12);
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
        assert_eq!(sync(&env, &colors(), 12), Report::default());
        assert_eq!(fs::read_to_string(profile.join("chrome/userChrome.css")).unwrap(), chrome);
    }

    #[test]
    fn the_prompts_carry_the_fu_colors_in_each_shell_and_step_aside_for_starship() {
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
        sync(&env, &colors(), 12);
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
        sync(&env, &colors(), 12);
        let js = fs::read_to_string(profile.join("user.js")).unwrap();
        assert!(
            js.contains("\"browser.theme.toolbar-theme\", 0);") && js.contains("user_pref(\"mío\", 5);"),
            "{js}"
        );
        let light = Colors { base: "#f5f5f5".into(), ..colors() };
        sync(&env, &light, 12);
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
}
