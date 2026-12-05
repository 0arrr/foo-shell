//! El asistente de `fooos install`: una pantalla de texto (TUI) donde se elige el idioma, el teclado, el
//! escritorio, la terminal, las apps, el usuario (con o sin `sudo`), las contraseñas y el disco. El idioma
//! va primero por `docs/adr/0002-i18n.md`; el asistente no tiene un ADR propio en este repositorio.
//!
//! **Solo es una cara**: no instala ni escribe nada. Al terminar entrega las respuestas (`Answers`), que
//! completan `install::Options` y entran por el mismo camino de siempre (`collect` valida todo, `plan`,
//! la ruta del disco escrita a mano y recién después `execute`). Por eso las pruebas del instalador y
//! `--yes` siguen valiendo. El estado y las teclas no dependen de la terminal (se prueban); lo único que
//! toca la terminal es [`run`].
//!
//! **El idioma** es la primera pregunta. El asistente tiene su propio traductor (`loc`): al moverse por la
//! lista de idiomas todo se vuelve a dibujar en el que está marcado, sin tocar el idioma global del
//! programa (lo fija quien lo corre, con [`Outcome::Language`] y al terminar).

use std::io::{self, Stdout};
use std::path::PathBuf;

use foo_i18n::Localizer;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{Frame, Terminal};

use crate::device::Target;
use crate::install::{
    normalize_locale, valid_hostname, valid_keymap, valid_password, valid_timezone, valid_username, Options,
    Secret, TERMINALS,
};
use crate::setup::Compositor;

/// Una opción de una lista.
#[derive(Debug, Clone)]
pub struct Choice {
    /// Lo que se guarda: un valor (`niri`) o paquetes separados por comas (`ffmpeg,qt6-multimedia-ffmpeg`).
    pub value: String,
    pub label: String,
    pub note: String,
}

fn choice(value: &str, label: &str, note: &str) -> Choice {
    Choice { value: value.into(), label: label.into(), note: note.into() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Id {
    Language,
    Keymap,
    KeymapOther,
    Compositor,
    Terminal,
    Shell,
    Prompt,
    /// Un grupo del catálogo de programas (`catalog::groups()[n]`).
    Catalog(usize),
    Files,
    Extras,
    Sddm,
    AgentsTerminal,
    AgentsDesktop,
    User,
    Sudo,
    Password,
    PasswordAgain,
    RootPassword,
    RootPasswordAgain,
    Hostname,
    Timezone,
    Locale,
    Disk,
    Summary,
}

#[derive(Debug, Clone)]
enum Kind {
    /// Una sola opción.
    Single { items: Vec<Choice>, cursor: usize },
    /// Varias (con la barra espaciadora).
    Multi { items: Vec<Choice>, cursor: usize, checked: Vec<bool> },
    /// Una lista larga donde se escribe para filtrar (zonas horarias, idiomas); `cursor` es un lugar de la lista ya filtrada.
    Pick { items: Vec<Choice>, filter: String, cursor: usize },
    /// Un texto; `secret` lo muestra como asteriscos.
    Text { value: String, secret: bool },
    /// El resumen antes de seguir.
    Summary,
}

#[derive(Debug, Clone)]
struct Screen {
    id: Id,
    /// El título y la ayuda, ya traducidos (se rehacen al cambiar de idioma).
    title: String,
    help: String,
    kind: Kind,
}

/// Lo que el asistente le pide a quien lo corre después de una tecla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Se eligió el idioma (`es`, `en`…): lo que sigue del programa va en ese.
    Language(String),
    /// Cargar este teclado en la consola ya (para escribir bien las contraseñas que siguen).
    LoadKeymap(String),
    Done,
    Cancel,
}

/// Lo que se eligió.
#[derive(Debug, Clone)]
pub struct Answers {
    /// El idioma de foo (y del resto del instalador): `es`, `en`…
    pub language: String,
    pub keymap: String,
    pub compositor: Compositor,
    pub terminal: String,
    pub shell: String,
    pub prompt: String,
    /// Los agentes de IA elegidos (ids de `shells::AGENTS`), de terminal y de escritorio.
    pub agents: Vec<String>,
    pub apps: Vec<String>,
    /// Instalar SDDM con el tema de foo.
    pub sddm: bool,
    pub user: String,
    pub sudo: bool,
    pub password: Secret,
    pub root_password: Secret,
    pub hostname: String,
    pub timezone: String,
    pub locale: String,
    pub disk: String,
}

impl Answers {
    /// Completa las opciones del instalador. Las contraseñas no van acá: ver [`Answers::stdin_text`].
    pub fn apply(&self, o: &mut Options) {
        o.language = Some(self.language.clone());
        o.keymap = Some(self.keymap.clone());
        o.compositor = self.compositor;
        o.terminal = Some(self.terminal.clone());
        o.shell = Some(self.shell.clone());
        o.prompt = Some(self.prompt.clone());
        // Se suman a los que vengan de la línea de comandos (`--agents`).
        for agent in &self.agents {
            if !o.agents.contains(agent) {
                o.agents.push(agent.clone());
            }
        }
        // Se eligió una por una: ya no hace falta la lista de recomendados completa.
        o.minimal = true;
        o.apps = self.apps.clone();
        o.sddm = self.sddm;
        o.user = Some(self.user.clone());
        o.no_sudo = !self.sudo;
        o.hostname = Some(self.hostname.clone());
        o.timezone = Some(self.timezone.clone());
        o.locale = Some(self.locale.clone());
        o.disk = Some(self.disk.clone());
        o.password_stdin = true;
    }

    /// Las contraseñas como las lee `--password-stdin` (la del usuario y, sin sudo, la de root).
    pub fn stdin_text(&self) -> String {
        let mut text = format!("{}\n", self.password.expose());
        if !self.sudo {
            text.push_str(&format!("{}\n", self.root_password.expose()));
        }
        text
    }
}

/// Con qué empieza cada campo (lo que se pasó por la línea de comandos).
#[derive(Debug, Clone, Default)]
pub struct Prefill {
    pub user: Option<String>,
    pub hostname: Option<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub keymap: Option<String>,
    pub terminal: Option<String>,
    pub compositor: Option<Compositor>,
    pub no_sudo: bool,
    pub sddm: bool,
    pub shell: Option<String>,
    pub prompt: Option<String>,
    pub disk: Option<String>,
    /// El idioma con el que arranca (`--lang`); sin esto, el del programa (que sigue al sistema).
    pub language: Option<String>,
    /// El hardware detectado (`catalog::detect()`): qué opciones `auto:` del catálogo vienen marcadas.
    pub hardware: Vec<String>,
}

pub struct Wizard {
    screens: Vec<Screen>,
    current: usize,
    zoneinfo: PathBuf,
    disks: Vec<Target>,
    /// El mensaje de error de la pantalla (vacío si no hay).
    message: String,
    /// El traductor del asistente: el idioma marcado en la primera pantalla.
    loc: Localizer,
    /// Lo necesario para rehacer las pantallas en otro idioma.
    prefill: Prefill,
    zones: Vec<String>,
    locales: Vec<String>,
}

/// Los teclados de la lista, sin contar «otro».
const KEYMAPS: [&str; 9] = ["us", "la-latin1", "es", "br-abnt2", "pt-latin9", "de", "fr", "it", "uk"];

fn keymaps(loc: &Localizer) -> Vec<Choice> {
    let label = |code: &str| match code {
        "us" => t!("installer-keymap-us" in loc),
        "la-latin1" => t!("installer-keymap-la-latin1" in loc),
        "es" => t!("installer-keymap-es" in loc),
        "br-abnt2" => t!("installer-keymap-br-abnt2" in loc),
        "pt-latin9" => t!("installer-keymap-pt-latin9" in loc),
        "de" => t!("installer-keymap-de" in loc),
        "fr" => t!("installer-keymap-fr" in loc),
        "it" => t!("installer-keymap-it" in loc),
        "uk" => t!("installer-keymap-uk" in loc),
        other => other.to_string(),
    };
    KEYMAPS
        .iter()
        .map(|code| choice(code, &label(code), ""))
        .chain([choice(
            "otro",
            &t!("installer-keymap-other" in loc),
            &t!("installer-keymap-other-note" in loc),
        )])
        .collect()
}

/// Editores de terminal (los gestores de archivos están en el catálogo, `catalog/apps.conf`).
fn files_and_editors(loc: &Localizer) -> Vec<Choice> {
    let terminal_editor = t!("installer-editor-terminal-note" in loc);
    vec![
        choice("neovim", "Neovim", &terminal_editor),
        choice("helix", "Helix", &terminal_editor),
        choice("micro", "micro", &t!("installer-editor-micro-note" in loc)),
        choice("vim", "Vim", &terminal_editor),
    ]
}

/// Lo que foo aprovecha (con los paquetes que ya recomendaba `fooos setup`) y algo más. Va todo marcado menos
/// lo que cuesta: `(opción, marcada)`.
fn extras(loc: &Localizer) -> Vec<(Choice, bool)> {
    let service = t!("installer-extra-service-note" in loc);
    vec![
        (
            choice(
                "pipewire-audio,pipewire-pulse,pipewire-alsa,rtkit,wireplumber",
                &t!("installer-extra-sound" in loc),
                &t!("installer-extra-sound-note" in loc),
            ),
            true,
        ),
        (choice("bluez", "Bluetooth", &service), true),
        (
            choice(
                "wl-clipboard,wtype,cliphist",
                &t!("installer-extra-clipboard" in loc),
                &t!("installer-extra-clipboard-note" in loc),
            ),
            true,
        ),
        (choice("tmux", "tmux", &t!("installer-extra-tmux-note" in loc)), true),
        (
            choice(
                "noto-fonts-emoji,ttf-roboto,aur:ttf-roboto-flex",
                &t!("installer-extra-fonts" in loc),
                &t!("installer-extra-fonts-note" in loc),
            ),
            true,
        ),
        (
            choice(
                "matugen",
                &t!("installer-extra-wallpaper-colors" in loc),
                &t!("installer-extra-wallpaper-colors-note" in loc),
            ),
            true,
        ),
        (choice("ffmpeg,qt6-multimedia-ffmpeg", &t!("installer-extra-video-wallpapers" in loc), ""), true),
        (choice("libnotify", &t!("installer-extra-test-notifications" in loc), "notify-send"), true),
        (choice("cups", &t!("installer-extra-printers" in loc), &service), false),
        (choice("bluez-utils", &t!("installer-extra-bluetooth-tools" in loc), "bluetoothctl"), false),
    ]
}

/// Los idiomas de foo con su nombre en su propio idioma. El pseudo-idioma de prueba (`en-XA`) solo aparece
/// con `FOO_DEBUG_I18N=1`.
fn languages() -> Vec<Choice> {
    let debug = std::env::var("FOO_DEBUG_I18N").is_ok_and(|v| v == "1");
    foo_i18n::languages()
        .into_iter()
        .filter(|l| debug || l.code != foo_i18n::PSEUDO)
        .map(|l| choice(&l.code, &l.name, ""))
        .collect()
}

/// La lista de agentes de IA de un tipo (terminal o escritorio), todos sin marcar salvo los ya pedidos.
fn agents_kind(kind: crate::shells::Kind, wanted: &[String], loc: &Localizer) -> Kind {
    let items: Vec<Choice> = crate::shells::AGENTS
        .iter()
        .filter(|a| a.kind == kind)
        .map(|a| choice(a.id, a.label, &a.note(loc)))
        .collect();
    let checked = items.iter().map(|c| wanted.contains(&c.value)).collect();
    Kind::Multi { items, cursor: 0, checked }
}

fn multi(items: Vec<Choice>) -> Kind {
    let checked = vec![false; items.len()];
    Kind::Multi { items, cursor: 0, checked }
}

/// Los lugares de `items` que coinciden con lo escrito (sin distinguir mayúsculas; los espacios valen como `_`).
fn matching(items: &[Choice], filter: &str) -> Vec<usize> {
    let wanted = filter.trim().to_lowercase().replace(' ', "_");
    items
        .iter()
        .enumerate()
        .filter(|(_, c)| c.value.to_lowercase().contains(&wanted) || c.label.to_lowercase().contains(&wanted))
        .map(|(i, _)| i)
        .collect()
}

/// Una lista filtrable que empieza parada en `wanted` (si está; si no, se agrega arriba).
fn pick_list(mut items: Vec<Choice>, wanted: &str) -> Kind {
    let cursor = match items.iter().position(|c| c.value == wanted) {
        Some(i) => i,
        None => {
            items.insert(0, choice(wanted, wanted, ""));
            0
        }
    };
    Kind::Pick { items, filter: String::new(), cursor }
}

/// Las zonas horarias que hay en `zoneinfo` (`Región/Ciudad`), con `UTC` primero.
pub fn timezones(zoneinfo: &std::path::Path) -> Vec<String> {
    fn walk(base: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else if let Ok(rel) = path.strip_prefix(base) {
                out.push(rel.to_string_lossy().into_owned());
            }
        }
    }
    let mut out = Vec::new();
    for region in [
        "Africa",
        "America",
        "Antarctica",
        "Arctic",
        "Asia",
        "Atlantic",
        "Australia",
        "Europe",
        "Indian",
        "Pacific",
    ] {
        walk(zoneinfo, &zoneinfo.join(region), &mut out);
    }
    out.retain(|z| valid_timezone(z, zoneinfo));
    out.sort();
    out.dedup();
    out.insert(0, "UTC".to_string());
    out
}

/// Los idiomas UTF-8 que acepta el sistema (`/usr/share/i18n/SUPPORTED`); si no se puede leer, los más comunes.
pub fn locales(supported: &std::path::Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_to_string(supported)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            match (words.next(), words.next()) {
                (Some(name), Some("UTF-8")) if name.ends_with(".UTF-8") && !name.contains('@') => {
                    Some(name.to_string())
                }
                _ => None,
            }
        })
        .collect();
    if out.is_empty() {
        out = [
            "en_US", "en_GB", "es_AR", "es_ES", "es_MX", "pt_BR", "pt_PT", "fr_FR", "de_DE", "it_IT",
            "ru_RU", "ja_JP",
        ]
        .iter()
        .map(|l| format!("{l}.UTF-8"))
        .collect();
    }
    out.sort();
    out.dedup();
    out
}

fn text(value: &str, secret: bool) -> Kind {
    Kind::Text { value: value.into(), secret }
}

fn screen(id: Id, title: String, help: String, kind: Kind) -> Screen {
    Screen { id, title, help, kind }
}

/// Todas las pantallas, con los textos en el idioma de `loc` y los valores iniciales de `prefill`.
fn screens(
    prefill: &Prefill,
    loc: &Localizer,
    zones: &[String],
    locales: &[String],
    disks: &[Target],
) -> Vec<Screen> {
    let pick = |list: &[Choice], wanted: Option<&str>| {
        wanted.and_then(|w| list.iter().position(|c| c.value == w)).unwrap_or(0)
    };
    let mut language_items = languages();
    let language_cursor = match language_items.iter().position(|c| c.value == loc.locale()) {
        Some(i) => i,
        None => {
            // Un idioma pedido con --lang que no está en la lista (el pseudo-idioma): se agrega al final.
            let name = loc.format("language-name", &[]);
            language_items.push(choice(loc.locale(), &name, ""));
            language_items.len() - 1
        }
    };
    let keymaps = keymaps(loc);
    let compositors = vec![
        choice("niri", "niri", &t!("installer-compositor-niri-note" in loc)),
        choice("hyprland", "Hyprland", &t!("installer-compositor-hyprland-note" in loc)),
        choice("none", &t!("installer-compositor-none" in loc), &t!("installer-compositor-none-note" in loc)),
    ];
    let terminals: Vec<Choice> = TERMINALS.iter().map(|(p, _)| choice(p, p, "")).collect();
    let sudo = vec![
        choice("si", &t!("installer-sudo-yes" in loc), &t!("installer-sudo-yes-note" in loc)),
        choice("no", &t!("common-no" in loc), &t!("installer-sudo-no-note" in loc)),
    ];
    let compositor_cursor = pick(&compositors, prefill.compositor.map(compositor_name));
    let sudo_cursor = usize::from(prefill.no_sudo);
    let sddm_items = vec![
        choice("no", &t!("common-no" in loc), &t!("installer-sddm-no-note" in loc)),
        choice("si", &t!("installer-sddm-yes" in loc), &t!("installer-sddm-yes-note" in loc)),
    ];
    let sddm_cursor = usize::from(prefill.sddm);
    let disk_items: Vec<Choice> =
        disks.iter().map(|t| choice(&t.path, &t.describe_in(loc), &t.describe_contents_in(loc))).collect();
    let disk_cursor = pick(&disk_items, prefill.disk.as_deref());
    let (keymap_cursor, keymap_other) = match prefill.keymap.as_deref() {
        Some(k) => match keymaps.iter().position(|c| c.value == k) {
            Some(i) => (i, String::new()),
            None => (keymaps.len() - 1, k.to_string()),
        },
        None => (0, String::new()),
    };
    let shells_list = vec![
        choice("bash", "bash", &t!("installer-shell-note" in loc, framework = "oh-my-bash")),
        choice("zsh", "zsh", &t!("installer-shell-note" in loc, framework = "oh-my-zsh")),
        choice("fish", "fish", &t!("installer-shell-note" in loc, framework = "oh-my-fish")),
    ];
    let shell_cursor = pick(&shells_list, prefill.shell.as_deref());
    let prompts = vec![
        choice("foo", &t!("installer-prompt-foo" in loc), &t!("installer-prompt-foo-note" in loc)),
        choice("starship", "Starship", &t!("installer-prompt-starship-note" in loc)),
    ];
    let prompt_cursor = pick(&prompts, prefill.prompt.as_deref());
    let prefill_agents: Vec<String> = Vec::new();
    let extras = extras(loc);
    // Los grupos del catálogo que no tengan su propia pantalla (los agentes y el helper del AUR no se
    // muestran: los agentes tienen la suya y el AUR se construye con `makepkg`, sin helper).
    let catalog_screens: Vec<Screen> = crate::catalog::groups()
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            matches!(
                g.key.as_str(),
                "browsers"
                    | "filemanagers"
                    | "media"
                    | "office"
                    | "drivers_gpu"
                    | "drivers_cpu"
                    | "drivers_firmware"
            )
        })
        .map(|(i, g)| {
            // Los ids de i18n son en minúsculas con guiones: `drivers_gpu` → `drivers-gpu`.
            let slug = g.key.replace('_', "-");
            let (title_key, help_key) = if g.key == "browsers" {
                ("installer-wizard-browsers-title".to_string(), "installer-wizard-browsers-help".to_string())
            } else {
                (format!("installer-catalog-{slug}-title"), format!("installer-catalog-{slug}-help"))
            };
            let title = if loc.has(&title_key) { loc.format(&title_key, &[]) } else { g.title.clone() };
            let help = if loc.has(&help_key) {
                loc.format(&help_key, &[])
            } else if !g.help.is_empty() {
                g.help.clone()
            } else {
                t!("installer-wizard-help-multi" in loc)
            };
            let items = g
                .entries
                .iter()
                .map(|e| {
                    // La nota del catálogo si está traducida; si no, la que ya tenía el asistente.
                    let own = format!("installer-catalog-{}-note", e.key);
                    let legacy = match g.key.as_str() {
                        "browsers" => format!("installer-browser-{}-note", e.key),
                        "filemanagers" => format!("installer-files-{}-note", e.key),
                        _ => String::new(),
                    };
                    let note = if loc.has(&own) {
                        loc.format(&own, &[])
                    } else if !legacy.is_empty() && loc.has(&legacy) {
                        loc.format(&legacy, &[])
                    } else {
                        String::new()
                    };
                    choice(&e.packages.join(","), &e.label, &note)
                })
                .collect();
            let checked =
                g.entries.iter().map(|e| crate::catalog::is_checked(e, &prefill.hardware)).collect();
            screen(Id::Catalog(i), title, help, Kind::Multi { items, checked, cursor: 0 })
        })
        .collect();
    let single_help = t!("installer-wizard-help-single" in loc);
    let mut screens = vec![
        screen(
            Id::Language,
            t!("installer-wizard-language-title" in loc),
            t!("installer-wizard-language-help" in loc),
            Kind::Single { items: language_items, cursor: language_cursor },
        ),
        screen(
            Id::Keymap,
            t!("installer-wizard-keymap-title" in loc),
            t!("installer-wizard-keymap-help" in loc),
            Kind::Single { items: keymaps, cursor: keymap_cursor },
        ),
        screen(
            Id::KeymapOther,
            t!("installer-wizard-keymap-other-title" in loc),
            t!("installer-wizard-keymap-other-help" in loc),
            text(&keymap_other, false),
        ),
        screen(
            Id::Compositor,
            t!("installer-wizard-compositor-title" in loc),
            single_help.clone(),
            Kind::Single { items: compositors, cursor: compositor_cursor },
        ),
        screen(
            Id::Terminal,
            t!("installer-wizard-terminal-title" in loc),
            single_help.clone(),
            Kind::Single { cursor: pick(&terminals, prefill.terminal.as_deref()), items: terminals },
        ),
        screen(
            Id::Shell,
            t!("installer-wizard-shell-title" in loc),
            t!("installer-wizard-shell-help" in loc),
            Kind::Single { items: shells_list, cursor: shell_cursor },
        ),
        screen(
            Id::Prompt,
            t!("installer-wizard-prompt-title" in loc),
            single_help.clone(),
            Kind::Single { items: prompts, cursor: prompt_cursor },
        ),
        screen(
            Id::Files,
            t!("installer-wizard-files-title" in loc),
            t!("installer-wizard-help-multi" in loc),
            multi(files_and_editors(loc)),
        ),
        screen(
            Id::Extras,
            t!("installer-wizard-extras-title" in loc),
            t!("installer-wizard-extras-help" in loc),
            Kind::Multi {
                checked: extras.iter().map(|(_, on)| *on).collect(),
                items: extras.into_iter().map(|(c, _)| c).collect(),
                cursor: 0,
            },
        ),
        screen(
            Id::Sddm,
            t!("installer-wizard-sddm-title" in loc),
            t!("installer-wizard-sddm-help" in loc),
            Kind::Single { items: sddm_items, cursor: sddm_cursor },
        ),
        screen(
            Id::AgentsTerminal,
            t!("installer-wizard-agents-terminal-title" in loc),
            t!("installer-wizard-agents-terminal-help" in loc),
            agents_kind(crate::shells::Kind::Terminal, &prefill_agents, loc),
        ),
        screen(
            Id::AgentsDesktop,
            t!("installer-wizard-agents-desktop-title" in loc),
            t!("installer-wizard-agents-desktop-help" in loc),
            agents_kind(crate::shells::Kind::Desktop, &prefill_agents, loc),
        ),
        screen(
            Id::User,
            t!("installer-wizard-user-title" in loc),
            t!("installer-wizard-user-help" in loc),
            text(prefill.user.as_deref().unwrap_or(""), false),
        ),
        screen(
            Id::Sudo,
            t!("installer-wizard-sudo-title" in loc),
            single_help.clone(),
            Kind::Single { items: sudo, cursor: sudo_cursor },
        ),
        screen(
            Id::Password,
            t!("installer-wizard-password-title" in loc),
            t!("installer-wizard-password-help" in loc),
            text("", true),
        ),
        screen(
            Id::PasswordAgain,
            t!("installer-wizard-password-again-title" in loc),
            t!("installer-wizard-help-text" in loc),
            text("", true),
        ),
        screen(
            Id::RootPassword,
            t!("installer-wizard-root-password-title" in loc),
            t!("installer-wizard-root-password-help" in loc),
            text("", true),
        ),
        screen(
            Id::RootPasswordAgain,
            t!("installer-wizard-root-password-again-title" in loc),
            t!("installer-wizard-help-text" in loc),
            text("", true),
        ),
        screen(
            Id::Hostname,
            t!("installer-wizard-hostname-title" in loc),
            t!("installer-wizard-help-text" in loc),
            text(prefill.hostname.as_deref().unwrap_or("foo"), false),
        ),
        screen(
            Id::Timezone,
            t!("installer-wizard-timezone-title" in loc),
            t!("installer-wizard-timezone-help" in loc),
            pick_list(
                zones.iter().map(|z| choice(z, z, "")).collect(),
                prefill.timezone.as_deref().unwrap_or("UTC"),
            ),
        ),
        screen(
            Id::Locale,
            t!("installer-wizard-locale-title" in loc),
            t!("installer-wizard-locale-help" in loc),
            pick_list(
                locales.iter().map(|l| choice(l, l, "")).collect(),
                prefill.locale.as_deref().and_then(normalize_locale).as_deref().unwrap_or("en_US.UTF-8"),
            ),
        ),
        screen(
            Id::Disk,
            t!("installer-wizard-disk-title" in loc),
            t!("installer-wizard-disk-help" in loc),
            Kind::Single { items: disk_items, cursor: disk_cursor },
        ),
        screen(
            Id::Summary,
            t!("installer-wizard-summary-title" in loc),
            t!("installer-wizard-summary-help" in loc),
            Kind::Summary,
        ),
    ];
    // El catálogo va antes de los editores.
    let at = screens.iter().position(|s| s.id == Id::Files).unwrap_or(screens.len());
    screens.splice(at..at, catalog_screens);
    screens
}

impl Wizard {
    /// `disks`: los discos que se pueden borrar (ya filtrados por `install_targets`).
    pub fn new(
        prefill: &Prefill,
        zoneinfo: PathBuf,
        supported_locales: &std::path::Path,
        disks: Vec<Target>,
    ) -> Wizard {
        let language = match &prefill.language {
            Some(code) => code.clone(),
            None => foo_i18n::current().locale().to_string(),
        };
        let loc = Localizer::new(&language);
        let zones = timezones(&zoneinfo);
        let locales = locales(supported_locales);
        let screens = screens(prefill, &loc, &zones, &locales, &disks);
        Wizard {
            screens,
            current: 0,
            zoneinfo,
            disks,
            message: String::new(),
            loc,
            prefill: prefill.clone(),
            zones,
            locales,
        }
    }

    /// Pasa todo al idioma `code`: los títulos, las ayudas y las opciones de las listas. Lo elegido y lo
    /// escrito no se toca.
    fn relocalize(&mut self, code: &str) {
        self.loc = Localizer::new(code);
        let fresh = screens(&self.prefill, &self.loc, &self.zones, &self.locales, &self.disks);
        for (old, new) in self.screens.iter_mut().zip(fresh) {
            old.title = new.title;
            old.help = new.help;
            match (&mut old.kind, new.kind) {
                (Kind::Single { items, .. }, Kind::Single { items: fresh, .. })
                | (Kind::Multi { items, .. }, Kind::Multi { items: fresh, .. }) => *items = fresh,
                _ => {}
            }
        }
    }

    fn index(&self, id: Id) -> usize {
        self.screens.iter().position(|s| s.id == id).unwrap_or(0)
    }

    fn single(&self, id: Id) -> &str {
        match &self.screens[self.index(id)].kind {
            Kind::Single { items, cursor } => items.get(*cursor).map(|c| c.value.as_str()).unwrap_or(""),
            Kind::Pick { items, filter, cursor } => {
                matching(items, filter).get(*cursor).map(|i| items[*i].value.as_str()).unwrap_or("")
            }
            _ => "",
        }
    }

    fn text_of(&self, id: Id) -> &str {
        match &self.screens[self.index(id)].kind {
            Kind::Text { value, .. } => value,
            _ => "",
        }
    }

    fn picked(&self, id: Id) -> Vec<String> {
        match &self.screens[self.index(id)].kind {
            Kind::Multi { items, checked, .. } => items
                .iter()
                .zip(checked)
                .filter(|(_, on)| **on)
                .flat_map(|(c, _)| c.value.split(',').map(String::from).collect::<Vec<_>>())
                .collect(),
            _ => Vec::new(),
        }
    }

    fn sudo(&self) -> bool {
        self.single(Id::Sudo) != "no"
    }

    fn keymap(&self) -> String {
        match self.single(Id::Keymap) {
            "otro" => self.text_of(Id::KeymapOther).trim().to_string(),
            k => k.to_string(),
        }
    }

    fn visible(&self, id: Id) -> bool {
        match id {
            Id::KeymapOther => self.single(Id::Keymap) == "otro",
            Id::RootPassword | Id::RootPasswordAgain => !self.sudo(),
            _ => true,
        }
    }

    fn step(&mut self, forward: bool) {
        let mut i = self.current;
        loop {
            i = if forward { i + 1 } else { i.wrapping_sub(1) };
            if i >= self.screens.len() {
                return;
            }
            if self.visible(self.screens[i].id) {
                self.current = i;
                return;
            }
        }
    }

    /// Qué está en pantalla (para las pruebas).
    #[cfg(test)]
    pub fn current_title(&self) -> &str {
        &self.screens[self.current].title
    }

    #[cfg(test)]
    pub fn on_summary(&self) -> bool {
        self.screens[self.current].id == Id::Summary
    }

    /// Las respuestas, si ya se llegó al resumen.
    pub fn answers(&self) -> Answers {
        Answers {
            language: self.loc.locale().to_string(),
            keymap: self.keymap(),
            compositor: Compositor::parse(self.single(Id::Compositor)).unwrap_or(Compositor::Niri),
            terminal: self.single(Id::Terminal).to_string(),
            shell: self.single(Id::Shell).to_string(),
            prompt: self.single(Id::Prompt).to_string(),
            agents: {
                let mut all = Vec::new();
                for id in [Id::AgentsTerminal, Id::AgentsDesktop] {
                    all.extend(self.picked(id));
                }
                all
            },
            apps: {
                let mut all = Vec::new();
                let mut ids = vec![Id::Files, Id::Extras];
                ids.extend((0..crate::catalog::groups().len()).map(Id::Catalog));
                for id in ids {
                    if !self.screens.iter().any(|s| s.id == id) {
                        continue;
                    }
                    for p in self.picked(id) {
                        if !all.contains(&p) {
                            all.push(p);
                        }
                    }
                }
                all
            },
            sddm: self.single(Id::Sddm) == "si",
            user: self.text_of(Id::User).trim().to_string(),
            sudo: self.sudo(),
            password: Secret::from(self.text_of(Id::Password)),
            root_password: Secret::from(self.text_of(Id::RootPassword)),
            hostname: self.text_of(Id::Hostname).trim().to_string(),
            timezone: self.single(Id::Timezone).to_string(),
            locale: self.single(Id::Locale).to_string(),
            disk: self.single(Id::Disk).to_string(),
        }
    }

    /// Valida lo escrito en la pantalla actual; `Err` es el mensaje para mostrar.
    fn check(&self) -> Result<(), String> {
        let loc = &self.loc;
        let screen = &self.screens[self.current];
        let value = match &screen.kind {
            Kind::Text { value, .. } => value.trim(),
            _ => "",
        };
        match screen.id {
            Id::KeymapOther if !valid_keymap(value) => Err(t!("installer-wizard-invalid-keymap" in loc)),
            Id::User if !valid_username(value) => Err(t!("installer-wizard-invalid-user" in loc)),
            Id::Password | Id::RootPassword if !valid_password(value) => {
                Err(t!("installer-password-invalid" in loc))
            }
            Id::Hostname if !valid_hostname(value) => Err(t!("installer-wizard-invalid-hostname" in loc)),
            Id::Timezone | Id::Locale if self.single(screen.id).is_empty() => {
                Err(t!("installer-wizard-no-match" in loc))
            }
            Id::Timezone if !valid_timezone(self.single(Id::Timezone), &self.zoneinfo) => {
                Err(t!("installer-wizard-no-timezone" in loc))
            }
            Id::Disk if self.disks.is_empty() => Err(t!("installer-wizard-no-disk" in loc)),
            _ => Ok(()),
        }
    }

    /// Una tecla.
    pub fn key(&mut self, key: KeyEvent) -> Outcome {
        if key.kind == KeyEventKind::Release {
            return Outcome::Continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Outcome::Cancel;
        }
        self.message.clear();
        let id = self.screens[self.current].id;
        // Esc vuelve; en la primera pantalla sale.
        if key.code == KeyCode::Esc {
            if let Kind::Pick { filter, cursor, .. } = &mut self.screens[self.current].kind {
                if !filter.is_empty() {
                    filter.clear();
                    *cursor = 0;
                    return Outcome::Continue;
                }
            }
            if self.current == 0 {
                return Outcome::Cancel;
            }
            self.step(false);
            return Outcome::Continue;
        }
        match &mut self.screens[self.current].kind {
            Kind::Single { items, cursor } => match key.code {
                KeyCode::Up | KeyCode::Char('k') => *cursor = cursor.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => {
                    if *cursor + 1 < items.len() {
                        *cursor += 1;
                    }
                }
                KeyCode::Enter => return self.confirm(id),
                _ => {}
            },
            Kind::Multi { items, cursor, checked } => match key.code {
                KeyCode::Up | KeyCode::Char('k') => *cursor = cursor.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => {
                    if *cursor + 1 < items.len() {
                        *cursor += 1;
                    }
                }
                KeyCode::Char(' ') => checked[*cursor] = !checked[*cursor],
                KeyCode::Enter => return self.confirm(id),
                _ => {}
            },
            Kind::Pick { items, filter, cursor } => match key.code {
                KeyCode::Up => *cursor = cursor.saturating_sub(1),
                KeyCode::Down => *cursor = (*cursor + 1).min(matching(items, filter).len().saturating_sub(1)),
                KeyCode::PageUp => *cursor = cursor.saturating_sub(10),
                KeyCode::PageDown => {
                    *cursor = (*cursor + 10).min(matching(items, filter).len().saturating_sub(1))
                }
                KeyCode::Home => *cursor = 0,
                KeyCode::End => *cursor = matching(items, filter).len().saturating_sub(1),
                KeyCode::Char(c) => {
                    filter.push(c);
                    *cursor = 0;
                }
                KeyCode::Backspace => {
                    filter.pop();
                    *cursor = 0;
                }
                KeyCode::Enter => return self.confirm(id),
                _ => {}
            },
            Kind::Text { value, .. } => match key.code {
                KeyCode::Char(c) => value.push(c),
                KeyCode::Backspace => {
                    value.pop();
                }
                KeyCode::Enter => return self.confirm(id),
                _ => {}
            },
            Kind::Summary => {
                if key.code == KeyCode::Enter {
                    return Outcome::Done;
                }
            }
        }
        // En la lista de idiomas, todo pasa al idioma marcado apenas se mueve el cursor: así se encuentra
        // el propio aunque no se lea el de ahora.
        if id == Id::Language {
            let code = self.single(Id::Language).to_string();
            if code != self.loc.locale() {
                self.relocalize(&code);
            }
        }
        Outcome::Continue
    }

    /// Enter: validar y pasar a la pantalla siguiente.
    fn confirm(&mut self, id: Id) -> Outcome {
        if let Err(e) = self.check() {
            self.message = e;
            return Outcome::Continue;
        }
        match id {
            Id::Language => {
                let code = self.single(Id::Language).to_string();
                if code != self.loc.locale() {
                    self.relocalize(&code);
                }
                self.step(true);
                return Outcome::Language(code);
            }
            // La repetición de una contraseña tiene que coincidir con la primera.
            Id::PasswordAgain | Id::RootPasswordAgain => {
                let first = if id == Id::PasswordAgain { Id::Password } else { Id::RootPassword };
                if self.text_of(first) != self.text_of(id) {
                    self.message = t!("installer-wizard-password-mismatch" in self.loc);
                    for who in [first, id] {
                        let i = self.index(who);
                        self.screens[i].kind = text("", true);
                    }
                    self.current = self.index(first);
                    return Outcome::Continue;
                }
            }
            _ => {}
        }
        let keymap = (id == Id::Keymap || id == Id::KeymapOther) && self.visible_after_keymap(id);
        self.step(true);
        if keymap {
            return Outcome::LoadKeymap(self.keymap());
        }
        Outcome::Continue
    }

    /// El teclado se carga al salir de la lista, o de «otro» si se eligió.
    fn visible_after_keymap(&self, id: Id) -> bool {
        id == Id::KeymapOther || self.single(Id::Keymap) != "otro"
    }

    // ---- dibujo ----

    pub fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        let screen = &self.screens[self.current];
        let visible: Vec<&Screen> = self.screens.iter().filter(|s| self.visible(s.id)).collect();
        let n = visible.iter().position(|s| s.id == screen.id).map(|i| i + 1).unwrap_or(1);
        let outer = Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " {} ",
                t!("installer-wizard-frame-title" in self.loc, current = n, total = visible.len())
            ))
            .border_style(Style::default().fg(Color::Cyan));
        let inner = outer.inner(area);
        frame.render_widget(outer, area);
        let rows = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(3),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .split(inner);
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                screen.title.as_str(),
                Style::default().add_modifier(Modifier::BOLD),
            ))),
            rows[0],
        );
        self.draw_body(frame, screen, rows[1]);
        if !self.message.is_empty() {
            frame.render_widget(
                Paragraph::new(self.message.as_str())
                    .style(Style::default().fg(Color::Red))
                    .wrap(Wrap { trim: true }),
                rows[2],
            );
        }
        frame.render_widget(
            Paragraph::new(screen.help.as_str())
                .style(Style::default().fg(Color::DarkGray))
                .wrap(Wrap { trim: true }),
            rows[3],
        );
    }

    fn draw_body(&self, frame: &mut Frame, screen: &Screen, area: Rect) {
        let loc = &self.loc;
        match &screen.kind {
            Kind::Single { items, cursor } => {
                let list: Vec<ListItem> = items
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let mark = if i == *cursor { "(*)" } else { "( )" };
                        row(format!("{mark} {}", c.label), &c.note)
                    })
                    .collect();
                if list.is_empty() {
                    frame.render_widget(Paragraph::new(t!("installer-wizard-no-options" in loc)), area);
                } else {
                    let mut state = ListState::default().with_selected(Some(*cursor));
                    frame.render_stateful_widget(highlighted(list), area, &mut state);
                }
            }
            Kind::Multi { items, cursor, checked } => {
                let list: Vec<ListItem> = items
                    .iter()
                    .zip(checked)
                    .map(|(c, on)| row(format!("[{}] {}", if *on { "x" } else { " " }, c.label), &c.note))
                    .collect();
                let mut state = ListState::default().with_selected(Some(*cursor));
                frame.render_stateful_widget(highlighted(list), area, &mut state);
            }
            Kind::Pick { items, filter, cursor } => {
                let found = matching(items, filter);
                let rows = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(area);
                frame.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::raw(t!("installer-wizard-search" in loc, filter = filter.as_str())),
                        Span::styled(
                            format!("   {}", {
                                let (position, total) = (found.len().min(*cursor + 1), found.len());
                                t!("installer-wizard-search-count" in loc, position = position, total = total)
                            }),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ])),
                    rows[0],
                );
                if found.is_empty() {
                    frame.render_widget(Paragraph::new(t!("installer-wizard-no-results" in loc)), rows[1]);
                } else {
                    let list: Vec<ListItem> =
                        found.iter().map(|i| row(items[*i].label.clone(), &items[*i].note)).collect();
                    let mut state = ListState::default().with_selected(Some(*cursor));
                    frame.render_stateful_widget(highlighted(list), rows[1], &mut state);
                }
            }
            Kind::Text { value, secret } => {
                let shown = if *secret { "*".repeat(value.chars().count()) } else { value.clone() };
                frame.render_widget(
                    Paragraph::new(Line::from(vec![Span::raw("> "), Span::raw(shown), Span::raw("_")])),
                    area,
                );
            }
            Kind::Summary => {
                frame.render_widget(
                    Paragraph::new(self.summary().join("\n")).wrap(Wrap { trim: false }),
                    area,
                );
            }
        }
    }

    /// Las líneas del resumen.
    fn summary(&self) -> Vec<String> {
        let loc = &self.loc;
        let a = self.answers();
        let (hostname, locale, keymap, timezone) = (&a.hostname, &a.locale, &a.keymap, &a.timezone);
        let machine = t!("installer-summary-machine" in loc,
            hostname = hostname, locale = locale, keymap = keymap, timezone = timezone);
        let (compositor, terminal, shell, prompt) =
            (compositor_name(a.compositor), &a.terminal, &a.shell, &a.prompt);
        let desktop = t!("installer-summary-desktop" in loc,
            compositor = compositor, terminal = terminal, shell = shell, prompt = prompt);
        let agents = if a.agents.is_empty() {
            t!("installer-summary-agents-none" in loc)
        } else {
            let mut list = a.agents.join(" ");
            if !crate::shells::engram_slugs(&a.agents).is_empty() {
                list.push_str(" (+ Engram)");
            }
            t!("installer-summary-agents" in loc, agents = list)
        };
        vec![
            t!("installer-summary-disk" in loc, disk = a.disk.as_str()),
            if a.sudo {
                t!("installer-summary-user-sudo" in loc, user = a.user.as_str())
            } else {
                t!("installer-summary-user-no-sudo" in loc, user = a.user.as_str())
            },
            t!("installer-summary-language" in loc, language = loc.format("language-name", &[])),
            machine,
            desktop,
            agents,
            if a.apps.is_empty() {
                t!("installer-summary-apps-none" in loc)
            } else {
                t!("installer-summary-apps" in loc, apps = a.apps.join(" "))
            },
            if a.sddm {
                t!("installer-summary-login-sddm" in loc)
            } else {
                t!("installer-summary-login-default" in loc)
            },
            String::new(),
            t!("installer-summary-nothing-changed" in loc),
        ]
    }
}

fn compositor_name(c: Compositor) -> &'static str {
    match c {
        Compositor::Niri => "niri",
        Compositor::Hyprland => "hyprland",
        Compositor::None => "none",
    }
}

fn row(label: String, note: &str) -> ListItem<'static> {
    let mut spans = vec![Span::raw(label)];
    if !note.is_empty() {
        spans.push(Span::styled(format!("  {note}"), Style::default().fg(Color::DarkGray)));
    }
    ListItem::new(Line::from(spans))
}

fn highlighted(items: Vec<ListItem<'static>>) -> List<'static> {
    List::new(items).highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan))
}

// ---- la terminal ----

/// ¿Se puede dibujar? Hace falta una terminal de verdad en la entrada y en la salida, y que no sea `dumb`.
pub fn available() -> bool {
    use std::io::IsTerminal;
    io::stdin().is_terminal()
        && io::stdout().is_terminal()
        && std::env::var("TERM").map(|t| !t.is_empty() && t != "dumb").unwrap_or(false)
}

struct Restore;

impl Drop for Restore {
    /// Pase lo que pase (también un pánico), la terminal vuelve a como estaba.
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

/// Corre el asistente. `load_keymap` se llama apenas se elige el teclado. `Ok(None)`: se canceló.
pub fn run(mut wizard: Wizard, mut load_keymap: impl FnMut(&str)) -> io::Result<Option<Answers>> {
    enable_raw_mode()?;
    let _restore = Restore;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal: Terminal<CrosstermBackend<Stdout>> =
        Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        terminal.draw(|f| wizard.draw(f))?;
        if let Event::Key(key) = event::read()? {
            match wizard.key(key) {
                Outcome::Continue => {}
                // Desde acá, todo el programa habla en el idioma elegido.
                Outcome::Language(code) => {
                    foo_i18n::set_language(&code);
                }
                Outcome::LoadKeymap(k) => load_keymap(&k),
                Outcome::Cancel => return Ok(None),
                Outcome::Done => return Ok(Some(wizard.answers())),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    fn disk(path: &str) -> Target {
        Target {
            path: path.into(),
            size: 40 << 30,
            model: "Disco".into(),
            transport: "virtio".into(),
            removable: false,
            contents: vec!["ntfs «Windows»".into()],
        }
    }

    fn wizard() -> Wizard {
        // Las pruebas miran los textos en español (global: acá solo se fija `es`); el asistente, además,
        // arranca en español con su propio traductor.
        foo_i18n::set_language("es");
        let zone = std::env::temp_dir().join(format!("fooos-wizard-zoneinfo-{}", std::process::id()));
        std::fs::create_dir_all(zone.join("America/Argentina")).unwrap();
        std::fs::write(zone.join("UTC"), "x").unwrap();
        std::fs::write(zone.join("America/Argentina/Buenos_Aires"), "x").unwrap();
        Wizard::new(
            &Prefill { language: Some("es".into()), ..Prefill::default() },
            zone,
            std::path::Path::new("/no/existe"),
            vec![disk("/dev/vda"), disk("/dev/vdb")],
        )
    }

    /// Un texto del catálogo en inglés (sin tocar el idioma global).
    fn en(id: &str) -> String {
        foo_i18n::Localizer::new("en").format(id, &[])
    }

    /// Marca `code` en la lista de idiomas (con las flechas, como una persona).
    fn mark_language(w: &mut Wizard, code: &str) {
        for _ in 0..5 {
            press(w, KeyCode::Up);
        }
        for _ in 0..5 {
            if w.single(Id::Language) == code {
                return;
            }
            press(w, KeyCode::Down);
        }
        assert_eq!(w.single(Id::Language), code);
    }

    fn press(w: &mut Wizard, code: KeyCode) -> Outcome {
        w.key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn type_text(w: &mut Wizard, text: &str) {
        for c in text.chars() {
            press(w, KeyCode::Char(c));
        }
    }

    /// Recorre todo con las respuestas de siempre hasta el resumen.
    fn fill(w: &mut Wizard, sudo: bool) {
        assert_eq!(press(w, KeyCode::Enter), Outcome::Language("es".into())); // el idioma, como viene
        assert_eq!(press(w, KeyCode::Down), Outcome::Continue); // la-latin1
        assert_eq!(press(w, KeyCode::Enter), Outcome::LoadKeymap("la-latin1".into()));
        press(w, KeyCode::Enter); // niri
        press(w, KeyCode::Down); // kitty
        press(w, KeyCode::Enter);
        press(w, KeyCode::Down); // zsh
        press(w, KeyCode::Enter);
        press(w, KeyCode::Down); // starship
        press(w, KeyCode::Enter);
        press(w, KeyCode::Down); // firefox (el primero, Zen, viene marcado)
        press(w, KeyCode::Char(' '));
        press(w, KeyCode::Enter);
        for _ in 0..6 {
            press(w, KeyCode::Enter); // gestores de archivos, multimedia, oficina y los tres de drivers, como vienen
        }
        press(w, KeyCode::Char(' ')); // neovim (el primero de los editores)
        press(w, KeyCode::Enter);
        press(w, KeyCode::Enter); // extras como vienen
        press(w, KeyCode::Down); // SDDM: sí
        press(w, KeyCode::Enter);
        press(w, KeyCode::Char(' ')); // claude-code
        press(w, KeyCode::Down);
        press(w, KeyCode::Char(' ')); // codex
        press(w, KeyCode::Enter);
        press(w, KeyCode::Char(' ')); // claude-desktop
        press(w, KeyCode::Enter);
        type_text(w, "ana");
        press(w, KeyCode::Enter);
        if !sudo {
            press(w, KeyCode::Down);
        }
        press(w, KeyCode::Enter);
        type_text(w, "clave-1");
        press(w, KeyCode::Enter);
        type_text(w, "clave-1");
        press(w, KeyCode::Enter);
        if !sudo {
            type_text(w, "root-1");
            press(w, KeyCode::Enter);
            type_text(w, "root-1");
            press(w, KeyCode::Enter);
        }
        for _ in 0..3 {
            press(w, KeyCode::Enter); // máquina, zona, idioma con lo que traen
        }
        press(w, KeyCode::Down); // /dev/vdb
        press(w, KeyCode::Enter);
    }

    #[test]
    fn the_whole_flow_gives_the_answers_and_the_options() {
        let mut w = wizard();
        fill(&mut w, true);
        assert!(w.on_summary(), "{}", w.current_title());
        assert_eq!(press(&mut w, KeyCode::Enter), Outcome::Done);
        let a = w.answers();
        assert_eq!(a.language, "es");
        assert_eq!((a.keymap.as_str(), a.terminal.as_str(), a.user.as_str()), ("la-latin1", "kitty", "ana"));
        assert_eq!(a.disk, "/dev/vdb");
        assert!(a.sudo && a.compositor == Compositor::Niri);
        // La shell, el prompt y los agentes (de terminal y de escritorio), en el orden de las pantallas.
        assert_eq!((a.shell.as_str(), a.prompt.as_str()), ("zsh", "starship"));
        assert_eq!(a.agents, ["claude-code", "codex", "claude-desktop"]);
        assert!(a.apps.contains(&"firefox".to_string()) && a.apps.contains(&"neovim".to_string()));
        // Los extras que vienen marcados se separan en paquetes sueltos, sin repetir; los demás no.
        assert!(
            a.apps.contains(&"wl-clipboard".to_string())
                && a.apps.contains(&"qt6-multimedia-ffmpeg".to_string())
        );
        assert!(!a.apps.contains(&"cups".to_string()));
        assert!(a.sddm);
        assert_eq!(a.stdin_text(), "clave-1\n");
        let mut o = crate::install::Options {
            flavor: None,
            disk: None,
            hostname: None,
            user: None,
            password_stdin: false,
            no_sudo: false,
            shell: None,
            prompt: None,
            agents: vec![],
            terminal: None,
            minimal: false,
            apps: vec![],
            sddm: false,
            timezone: None,
            locale: None,
            keymap: None,
            compositor: Compositor::Niri,
            kernel_params: String::new(),
            source: None,
            dry_run: false,
            yes: false,
            no_live_check: false,
            language: None,
        };
        a.apply(&mut o);
        assert_eq!(o.language.as_deref(), Some("es"), "el idioma elegido llega al sistema nuevo");
        assert!(
            o.password_stdin && o.minimal && !o.no_sudo && !o.yes,
            "sin --yes: se pide escribir la ruta del disco"
        );
        assert_eq!(o.disk.as_deref(), Some("/dev/vdb"));
        assert_eq!((o.shell.as_deref(), o.prompt.as_deref()), (Some("zsh"), Some("starship")));
        assert_eq!(o.agents, ["claude-code", "codex", "claude-desktop"]);
        assert!(o.sddm);
    }

    #[test]
    fn without_sudo_root_gets_its_own_password_screens() {
        let mut w = wizard();
        fill(&mut w, false);
        assert!(w.on_summary());
        let a = w.answers();
        assert!(!a.sudo);
        assert_eq!(a.stdin_text(), "clave-1\nroot-1\n", "usuario y después root, como --password-stdin");
        // Con sudo esas pantallas no existen.
        let mut w = wizard();
        fill(&mut w, true);
        assert_eq!(w.answers().stdin_text(), "clave-1\n");
    }

    #[test]
    fn what_is_typed_is_validated_before_moving_on() {
        let mut w = wizard();
        // Todas las pantallas de opciones con lo que traen, hasta el usuario.
        for _ in 0..40 {
            if w.current_title() == "Usuario" {
                break;
            }
            press(&mut w, KeyCode::Enter);
        }
        assert_eq!(w.current_title(), "Usuario");
        type_text(&mut w, "root");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Usuario", "root no es un usuario válido");
        assert!(!w.message.is_empty());
        for _ in 0..4 {
            press(&mut w, KeyCode::Backspace);
        }
        type_text(&mut w, "Mayusculas");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Usuario");
    }

    #[test]
    fn a_password_that_does_not_match_starts_over_and_nothing_is_left_behind() {
        let mut w = wizard();
        fill_until(&mut w, "Contraseña del usuario");
        type_text(&mut w, "uno");
        press(&mut w, KeyCode::Enter);
        type_text(&mut w, "dos");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Contraseña del usuario");
        assert!(w.message.contains("no coinciden"));
        assert_eq!(w.text_of(Id::Password), "", "no queda nada escrito");
    }

    fn fill_until(w: &mut Wizard, title: &str) {
        let mut guard = 0;
        while w.current_title() != title && guard < 50 {
            match w.current_title() {
                "Usuario" => type_text(w, "ana"),
                "Contraseña del usuario" | "Repetí la contraseña del usuario" => type_text(w, "clave-1"),
                _ => {}
            }
            press(w, KeyCode::Enter);
            guard += 1;
        }
        assert_eq!(w.current_title(), title);
    }

    #[test]
    fn escape_goes_back_and_leaves_from_the_first_screen_and_ctrl_c_cancels() {
        let mut w = wizard();
        press(&mut w, KeyCode::Enter);
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Escritorio (compositor)");
        press(&mut w, KeyCode::Esc);
        assert_eq!(w.current_title(), "Teclado");
        press(&mut w, KeyCode::Esc);
        assert_eq!(w.current_title(), "Idioma");
        assert_eq!(press(&mut w, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(w.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)), Outcome::Cancel);
    }

    #[test]
    fn another_keymap_is_typed_checked_and_loaded_once() {
        let mut w = wizard();
        press(&mut w, KeyCode::Enter); // el idioma
        for _ in 0..KEYMAPS.len() {
            press(&mut w, KeyCode::Down);
        }
        assert_eq!(press(&mut w, KeyCode::Enter), Outcome::Continue, "«otro» todavía no carga nada");
        assert_eq!(w.current_title(), "Teclado: otro");
        type_text(&mut w, "no valido!");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Teclado: otro");
        for _ in 0..10 {
            press(&mut w, KeyCode::Backspace);
        }
        type_text(&mut w, "dvorak");
        assert_eq!(press(&mut w, KeyCode::Enter), Outcome::LoadKeymap("dvorak".into()));
    }

    #[test]
    fn without_disks_it_does_not_let_you_continue() {
        foo_i18n::set_language("es");
        let zone = std::env::temp_dir();
        let mut w = Wizard::new(&Prefill::default(), zone, std::path::Path::new("/no/existe"), vec![]);
        w.current = w.index(Id::Disk);
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Disco donde instalar (se borra TODO lo que tenga)");
        assert!(w.message.contains("ningún disco"));
    }

    #[test]
    fn the_screen_draws_title_options_and_never_the_password() {
        let mut w = wizard();
        let render = |w: &Wizard| {
            let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
            term.draw(|f| w.draw(f)).unwrap();
            term.backend().to_string()
        };
        let first = render(&w);
        assert!(
            first.contains("paso 1 de")
                && first.contains("Idioma")
                && first.contains("Español")
                && first.contains("English"),
            "{first}"
        );
        press(&mut w, KeyCode::Enter);
        let second = render(&w);
        assert!(
            second.contains("paso 2 de")
                && second.contains("Teclado")
                && second.contains("Español latinoamericano"),
            "{second}"
        );
        fill_until(&mut w, "Contraseña del usuario");
        type_text(&mut w, "secreto-123");
        let shown = render(&w);
        assert!(!shown.contains("secreto") && shown.contains("***********"), "{shown}");
        // Con una terminal chica, dibuja igual sin fallar.
        let mut tiny = Terminal::new(TestBackend::new(20, 6)).unwrap();
        tiny.draw(|f| w.draw(f)).unwrap();
    }

    #[test]
    fn the_timezone_is_picked_from_a_list_that_filters_as_you_type() {
        let mut w = wizard();
        fill_until(&mut w, "Zona horaria");
        // Empieza parada en UTC; escribir filtra y Enter elige lo que quedó arriba.
        assert_eq!(w.single(Id::Timezone), "UTC");
        type_text(&mut w, "BUENOS");
        assert_eq!(w.single(Id::Timezone), "America/Argentina/Buenos_Aires", "sin distinguir mayúsculas");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Idioma del sistema");
        assert_eq!(w.answers().timezone, "America/Argentina/Buenos_Aires");
    }

    #[test]
    fn a_search_with_no_matches_does_not_continue_and_escape_clears_it_before_going_back() {
        let mut w = wizard();
        fill_until(&mut w, "Zona horaria");
        type_text(&mut w, "zzzz");
        assert_eq!(w.single(Id::Timezone), "");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.current_title(), "Zona horaria");
        assert!(w.message.contains("nada que coincida"), "{}", w.message);
        // Esc borra la búsqueda (no vuelve de pantalla); otro Esc sí vuelve.
        press(&mut w, KeyCode::Esc);
        assert_eq!(w.current_title(), "Zona horaria");
        assert_eq!(w.single(Id::Timezone), "UTC");
        press(&mut w, KeyCode::Esc);
        assert_eq!(w.current_title(), "Nombre de la máquina");
    }

    #[test]
    fn the_language_is_picked_from_a_list_too() {
        let mut w = wizard();
        fill_until(&mut w, "Idioma del sistema");
        assert_eq!(w.single(Id::Locale), "en_US.UTF-8");
        type_text(&mut w, "es_ar");
        assert_eq!(w.single(Id::Locale), "es_AR.UTF-8");
        press(&mut w, KeyCode::Enter);
        assert_eq!(w.answers().locale, "es_AR.UTF-8");
        // Las flechas se mueven dentro de lo filtrado y no se pasan del final.
        let mut w = wizard();
        fill_until(&mut w, "Idioma del sistema");
        type_text(&mut w, "es_");
        press(&mut w, KeyCode::Down);
        let second = w.single(Id::Locale).to_string();
        assert!(second.starts_with("es_") && second != "es_AR.UTF-8", "{second}");
        for _ in 0..50 {
            press(&mut w, KeyCode::Down);
        }
        assert!(w.single(Id::Locale).starts_with("es_"));
    }

    #[test]
    fn the_lists_come_from_the_system_and_have_a_fallback() {
        let dir = std::env::temp_dir().join(format!("fooos-wizard-lists-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Europe")).unwrap();
        std::fs::create_dir_all(dir.join("posix/Europe")).unwrap();
        for f in ["UTC", "Europe/Madrid", "Europe/Paris", "posix/Europe/Madrid", "zone.tab"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        // UTC primero, después las regiones en orden; sin `posix/` ni archivos sueltos.
        assert_eq!(timezones(&dir), ["UTC", "Europe/Madrid", "Europe/Paris"]);
        let supported = dir.join("SUPPORTED");
        std::fs::write(
            &supported,
            "de_DE.UTF-8 UTF-8\nde_DE ISO-8859-1\nca_ES@valencia UTF-8\nes_AR.UTF-8 UTF-8\n",
        )
        .unwrap();
        assert_eq!(locales(&supported), ["de_DE.UTF-8", "es_AR.UTF-8"], "solo UTF-8, sin variantes con @");
        let fallback = locales(&dir.join("no-existe"));
        assert!(
            fallback.contains(&"en_US.UTF-8".to_string()) && fallback.contains(&"es_AR.UTF-8".to_string())
        );
    }

    #[test]
    fn what_came_from_the_command_line_is_the_starting_point() {
        foo_i18n::set_language("es");
        let zone = std::env::temp_dir();
        let prefill = Prefill {
            user: Some("lu".into()),
            terminal: Some("foot".into()),
            keymap: Some("dvorak".into()),
            no_sudo: true,
            compositor: Some(Compositor::Hyprland),
            ..Prefill::default()
        };
        let w = Wizard::new(&prefill, zone, std::path::Path::new("/no/existe"), vec![]);
        assert_eq!(w.single(Id::Terminal), "foot");
        assert_eq!(w.single(Id::Compositor), "hyprland");
        assert_eq!(w.keymap(), "dvorak");
        assert_eq!(w.text_of(Id::User), "lu");
        assert!(!w.sudo());
    }

    #[test]
    fn the_language_comes_first_and_moving_over_it_redraws_everything_in_that_language() {
        let mut w = wizard();
        assert_eq!(w.current_title(), "Idioma");
        let codes: Vec<&str> = match &w.screens[0].kind {
            Kind::Single { items, .. } => items.iter().map(|c| c.value.as_str()).collect(),
            _ => panic!("la primera pantalla es una lista"),
        };
        assert!(codes.contains(&"es") && codes.contains(&"en"), "{codes:?}");
        if std::env::var("FOO_DEBUG_I18N").as_deref() != Ok("1") {
            assert!(!codes.contains(&foo_i18n::PSEUDO), "el pseudo-idioma solo con FOO_DEBUG_I18N=1");
        }
        // Con solo marcarlo, el título y la ayuda ya están en inglés.
        mark_language(&mut w, "en");
        assert_eq!(w.current_title(), en("installer-wizard-language-title"));
        assert_eq!(press(&mut w, KeyCode::Enter), Outcome::Language("en".into()));
        assert_eq!(w.current_title(), en("installer-wizard-keymap-title"));
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|f| w.draw(f)).unwrap();
        let shown = term.backend().to_string();
        let keymap_us = en("installer-keymap-us");
        assert!(shown.contains("step 2 of") && shown.contains(&keymap_us), "{shown}");
        assert_eq!(w.answers().language, "en");
        // Volver y elegir español deja todo como estaba.
        press(&mut w, KeyCode::Esc);
        mark_language(&mut w, "es");
        assert_eq!(press(&mut w, KeyCode::Enter), Outcome::Language("es".into()));
        assert_eq!(w.current_title(), "Teclado");
    }

    #[test]
    fn changing_the_language_keeps_what_was_chosen_and_typed() {
        let mut w = wizard();
        fill_until(&mut w, "Usuario");
        type_text(&mut w, "ana");
        let extras = w.picked(Id::Extras);
        let user_screen = w.current;
        w.relocalize("en");
        assert_eq!(w.current, user_screen);
        assert_eq!(w.current_title(), en("installer-wizard-user-title"));
        assert_eq!(w.text_of(Id::User), "ana");
        assert_eq!(w.picked(Id::Extras), extras, "lo marcado sigue marcado");
        assert_eq!(w.single(Id::Disk), "/dev/vda");
        // Las opciones también cambian (la etiqueta, no el valor).
        let Kind::Single { items, .. } = &w.screens[w.index(Id::Compositor)].kind else { panic!() };
        assert_eq!(items[2].value, "none");
        assert_eq!(items[2].label, en("installer-compositor-none"));
    }
}
