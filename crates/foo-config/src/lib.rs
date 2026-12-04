//! Configuración de foo.
//!
//! Un solo archivo JSON, `$XDG_CONFIG_HOME/foo/config.json` (o `~/.config/foo/config.json`).
//! `FOO_CONFIG` lo reemplaza por otra ruta. Si no existe, rige la configuración por defecto.
//!
//! Lo leen `food` (para servirlo a la UI) y `foo config` (para consultarlo y cambiarlo).
//! La UI no toca el archivo: pide la configuración a `food` y la cambia con `foo config set`.

pub mod export;
pub mod night;
pub mod theme;
pub mod wallpaper;
pub mod weather;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// El archivo no es JSON válido, o no respeta el esquema.
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Estilo de la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarStyle {
    /// La del diseño (artboard «Topbar»): arriba, cápsulas sueltas a los costados y el notch con la
    /// hora en el centro, que se despliega con los paneles.
    #[default]
    Modular,
    /// La del diseño con una franja de fondo detrás de las cápsulas.
    Solid,
    /// La de antes (opcional): franja a todo el ancho; los extremos se abren contra los costados.
    Fill,
    /// La de antes (opcional): pestaña centrada sobre el borde, con los módulos configurables.
    Notch,
}

/// Borde de la pantalla donde va la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarPosition {
    Bottom,
    #[default]
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bar {
    /// Si se muestra la barra. Apagada no hay ninguna (ni la del diseño ni la de antes) y no reserva
    /// lugar en la pantalla.
    pub enabled: bool,
    pub style: BarStyle,
    /// Borde de la pantalla: `bottom`, `top`, `left` o `right`.
    pub position: BarPosition,
    /// Grosor de la barra en píxeles lógicos (24 a 80): su alto si va arriba o abajo,
    /// su ancho si va a un costado. Se llama `height` por compatibilidad.
    pub height: u32,
    /// Largo de la barra en porcentaje de la pantalla (10 a 100). Solo cuenta en `notch`.
    pub width: u32,
    /// Qué módulos van en cada parte de la barra y en qué orden (solo en los estilos de antes).
    pub layout: BarLayout,
    /// En los estilos del diseño: todo dentro del notch («isla») en vez de cápsulas a los costados.
    pub island: bool,
    /// En los estilos del diseño: el notch central, del que se despliegan los paneles.
    pub notch: bool,
    /// En los estilos del diseño: al pasar el mouse, el notch muestra la fecha completa y el clima.
    pub expand: bool,
    /// En qué monitores va la barra (nombres de salida, `DP-1`). Vacío: en todos.
    pub monitors: Vec<String>,
    /// En los estilos del diseño: qué módulos van a cada lado; los de un mismo grupo comparten cápsula.
    pub modules: BarModules,
    /// En los estilos del diseño: el aspecto de cada módulo.
    pub styles: BarStyles,
}

impl Bar {
    /// Si la barra que se dibuja es la del diseño (`modular` o `solid`, en cualquier borde): esa lee
    /// `bar.modules`. Con `fill` o `notch` es la de antes y lee `bar.layout`. Es la misma cuenta que
    /// hace `shell/shell.qml` (`designBar`).
    pub fn uses_design(&self) -> bool {
        matches!(self.style, BarStyle::Modular | BarStyle::Solid)
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            enabled: true,
            style: BarStyle::default(),
            position: BarPosition::default(),
            height: 40,
            width: 34,
            layout: BarLayout::default(),
            island: false,
            notch: true,
            expand: true,
            monitors: Vec::new(),
            modules: BarModules::default(),
            styles: BarStyles::default(),
        }
    }
}

/// Los módulos que se pueden poner en la barra: `(id, id del mensaje con su descripción)`. El orden
/// es el del diseño por defecto. Un módulo que no está en ninguna parte del [`BarLayout`] está oculto.
/// La descripción en el idioma elegido sale de [`bar_module_description`].
pub const BAR_MODULES: [(&str, &str); 17] = [
    ("launcher", "config-bar-module-launcher"),
    ("workspaces", "config-bar-module-workspaces"),
    ("title", "config-bar-module-title"),
    ("clock", "config-bar-module-clock"),
    ("foodies", "config-bar-module-foodies"),
    ("tray", "config-bar-module-tray"),
    ("notifications", "config-bar-module-notifications"),
    ("media", "config-bar-module-media"),
    ("cpu", "config-bar-module-cpu"),
    ("memory", "config-bar-module-memory"),
    ("network", "config-bar-module-network"),
    ("wifi", "config-bar-module-wifi"),
    ("bluetooth", "config-bar-module-bluetooth"),
    ("volume", "config-bar-module-volume"),
    ("battery", "config-bar-module-battery"),
    ("settings", "config-bar-module-settings"),
    ("status", "config-bar-module-status"),
];

/// Los módulos de la barra del diseño (artboard «Configuración», página Barra).
pub const DESIGN_MODULES: [&str; 14] = [
    "launcher",
    "workspaces",
    "media",
    "clock",
    "weather",
    "tray",
    "sysmon",
    "keyboard",
    "network",
    "bluetooth",
    "volume",
    "battery",
    "layout",
    "power",
];

/// Dónde va cada módulo de la barra del diseño: a la izquierda, en el notch o a la derecha. Cada lado es
/// una lista de grupos y los módulos de un grupo comparten cápsula. Uno que no está, no se muestra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BarModules {
    pub left: Vec<Vec<String>>,
    pub center: Vec<Vec<String>>,
    pub right: Vec<Vec<String>>,
}

impl Default for BarModules {
    fn default() -> Self {
        let groups = |list: &[&[&str]]| -> Vec<Vec<String>> {
            list.iter().map(|g| g.iter().map(|m| m.to_string()).collect()).collect()
        };
        Self {
            left: groups(&[&["launcher"], &["workspaces"], &["media"]]),
            center: groups(&[&["clock", "weather"]]),
            right: groups(&[
                &["tray"],
                &["sysmon"],
                &["keyboard", "network", "bluetooth", "volume", "battery"],
                &["layout", "power"],
            ]),
        }
    }
}

impl BarModules {
    /// Dónde está un módulo ahora: izquierda (`Start`), notch (`Center`), derecha (`End`) o ninguna
    /// (`Hidden`).
    pub fn section_of(&self, id: &str) -> BarSection {
        let has = |groups: &Vec<Vec<String>>| groups.iter().any(|g| g.iter().any(|m| m == id));
        if has(&self.left) {
            BarSection::Start
        } else if has(&self.center) {
            BarSection::Center
        } else if has(&self.right) {
            BarSection::End
        } else {
            BarSection::Hidden
        }
    }

    /// Los módulos que no están en ninguna parte, en el orden de [`DESIGN_MODULES`].
    pub fn hidden(&self) -> Vec<String> {
        DESIGN_MODULES
            .iter()
            .filter(|id| self.section_of(id) == BarSection::Hidden)
            .map(|id| id.to_string())
            .collect()
    }

    /// Mueve un módulo a una parte, como un grupo propio en la posición `index` (desde 0, contando
    /// grupos; al final si no se dice o se pasa). `Hidden` lo saca de la barra. Si venía de un grupo
    /// con otros módulos, los demás se quedan juntos. Falla si el módulo no existe.
    pub fn move_module(&mut self, id: &str, to: BarSection, index: Option<usize>) -> Result<()> {
        if !DESIGN_MODULES.contains(&id) {
            let modules = DESIGN_MODULES.join(", ");
            return Err(Error::Invalid(t!("config-bar-module-unknown", id = id, modules = modules)));
        }
        for groups in [&mut self.left, &mut self.center, &mut self.right] {
            for group in groups.iter_mut() {
                group.retain(|m| m != id);
            }
            groups.retain(|group| !group.is_empty());
        }
        let target = match to {
            BarSection::Start => &mut self.left,
            BarSection::Center => &mut self.center,
            BarSection::End => &mut self.right,
            BarSection::Hidden => return Ok(()),
        };
        let at = index.map_or(target.len(), |i| i.min(target.len()));
        target.insert(at, vec![id.to_string()]);
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        let mut seen: Vec<&str> = Vec::new();
        for (part, groups) in [("left", &self.left), ("center", &self.center), ("right", &self.right)] {
            for group in groups {
                if group.is_empty() {
                    return Err(Error::Invalid(t!("config-bar-modules-empty-group", part = part)));
                }
                for id in group {
                    if !DESIGN_MODULES.contains(&id.as_str()) {
                        let modules = DESIGN_MODULES.join(", ");
                        let message =
                            t!("config-bar-modules-unknown", part = part, id = id, modules = modules);
                        return Err(Error::Invalid(message));
                    }
                    if seen.contains(&id.as_str()) {
                        return Err(Error::Invalid(t!("config-bar-modules-repeated", id = id)));
                    }
                    seen.push(id);
                }
            }
        }
        Ok(())
    }
}

/// El aspecto de cada módulo de la barra del diseño (página Barra, «Diseño de cada módulo»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BarStyles {
    /// `pills` (el activo se estira), `numbers` o `dots`.
    pub workspaces: String,
    /// `classic` (fecha corta y hora), `stacked` (hora y fecha numérica) o `time`.
    pub clock: String,
    /// `classic` (carátula, título y controles), `compact` o `hidden` (desaparece sin música).
    pub media: String,
    /// `text` (etiqueta y valor), `minimal` o `bars`.
    pub sysmon: String,
    /// `both` (ícono y nombre), `icon` o `text`.
    pub network: String,
    /// `both` (ícono y porcentaje), `icon` o `text`.
    pub volume: String,
}

impl Default for BarStyles {
    fn default() -> Self {
        Self {
            workspaces: "pills".into(),
            clock: "classic".into(),
            media: "classic".into(),
            sysmon: "text".into(),
            network: "both".into(),
            volume: "both".into(),
        }
    }
}

impl BarStyles {
    fn validate(&self) -> Result<()> {
        for (key, value, allowed) in [
            ("bar.styles.workspaces", &self.workspaces, &["pills", "numbers", "dots"][..]),
            ("bar.styles.clock", &self.clock, &["classic", "stacked", "time"][..]),
            ("bar.styles.media", &self.media, &["classic", "compact", "hidden"][..]),
            ("bar.styles.sysmon", &self.sysmon, &["text", "minimal", "bars"][..]),
            ("bar.styles.network", &self.network, &["both", "icon", "text"][..]),
            ("bar.styles.volume", &self.volume, &["both", "icon", "text"][..]),
        ] {
            check_choice(key, value, allowed)?;
        }
        Ok(())
    }
}

/// Un valor que tiene que ser uno de `allowed`.
fn check_choice(key: &str, value: &str, allowed: &[&str]) -> Result<()> {
    if allowed.contains(&value) {
        return Ok(());
    }
    let options = allowed.join(", ");
    Err(Error::Invalid(t!("config-not-a-choice", key = key, value = value, options = options)))
}

/// La descripción de un módulo de la barra en el idioma del programa, o `None` si no existe.
pub fn bar_module_description(id: &str) -> Option<String> {
    BAR_MODULES.iter().find(|(m, _)| *m == id).map(|(_, message)| foo_i18n::tr(message, &[]))
}

/// La lista de módulos para los mensajes de error: `launcher, workspaces, …`.
fn module_list() -> String {
    BAR_MODULES.iter().map(|(m, _)| *m).collect::<Vec<_>>().join(", ")
}

/// Dónde va cada módulo de la barra. En una barra vertical, `start` es arriba y `end`, abajo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BarLayout {
    #[serde(deserialize_with = "module_ids")]
    pub start: Vec<String>,
    #[serde(deserialize_with = "module_ids")]
    pub center: Vec<String>,
    #[serde(deserialize_with = "module_ids")]
    pub end: Vec<String>,
}

/// Los ids de módulo que cambiaron de nombre: `(viejo, nuevo)`. Un diseño guardado con el viejo se
/// lee con el nuevo (y así se guarda la próxima vez).
const RENAMED_MODULES: [(&str, &str); 1] = [("companion", "foodies")];

/// El id de hoy de un módulo: el mismo, o el nuevo si cambió de nombre ([`RENAMED_MODULES`]).
fn current_module_id(id: &str) -> &str {
    RENAMED_MODULES.iter().find(|(old, _)| *old == id).map_or(id, |(_, new)| new)
}

/// Lee una lista de módulos pasando los ids viejos a los nuevos.
fn module_ids<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Vec<String>, D::Error> {
    let ids = Vec::<String>::deserialize(deserializer)?;
    Ok(ids.iter().map(|id| current_module_id(id).to_string()).collect())
}

impl Default for BarLayout {
    fn default() -> Self {
        let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        Self {
            start: ids(&["launcher", "workspaces", "title"]),
            center: ids(&["clock"]),
            end: ids(&[
                "foodies",
                "tray",
                "notifications",
                "media",
                "cpu",
                "memory",
                "network",
                "wifi",
                "bluetooth",
                "volume",
                "battery",
                "settings",
                "status",
            ]),
        }
    }
}

/// Una parte de la barra donde puede ir un módulo (o ninguna: oculto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarSection {
    Start,
    Center,
    End,
    Hidden,
}

impl BarSection {
    pub fn name(self) -> &'static str {
        match self {
            BarSection::Start => "start",
            BarSection::Center => "center",
            BarSection::End => "end",
            BarSection::Hidden => "hidden",
        }
    }

    pub fn from_name(name: &str) -> Option<BarSection> {
        match name.trim().to_ascii_lowercase().as_str() {
            "start" | "left" | "top" => Some(BarSection::Start),
            "center" | "centre" => Some(BarSection::Center),
            "end" | "right" | "bottom" => Some(BarSection::End),
            "hidden" | "hide" => Some(BarSection::Hidden),
            _ => None,
        }
    }
}

impl BarLayout {
    /// Dónde está un módulo ahora.
    pub fn section_of(&self, id: &str) -> BarSection {
        if self.start.iter().any(|m| m == id) {
            BarSection::Start
        } else if self.center.iter().any(|m| m == id) {
            BarSection::Center
        } else if self.end.iter().any(|m| m == id) {
            BarSection::End
        } else {
            BarSection::Hidden
        }
    }

    /// Los módulos que no están en ninguna parte, en el orden de [`BAR_MODULES`].
    pub fn hidden(&self) -> Vec<String> {
        BAR_MODULES
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.section_of(id) == BarSection::Hidden)
            .map(String::from)
            .collect()
    }

    /// Mueve un módulo a una parte, en la posición `index` (desde 0; al final si no se dice o se
    /// pasa). `Hidden` lo saca de la barra. Falla si el módulo no existe.
    pub fn move_module(&mut self, id: &str, to: BarSection, index: Option<usize>) -> Result<()> {
        let id = current_module_id(id);
        if !BAR_MODULES.iter().any(|(known, _)| *known == id) {
            return Err(Error::Invalid(t!("config-bar-module-unknown", id = id, modules = module_list())));
        }
        for list in [&mut self.start, &mut self.center, &mut self.end] {
            list.retain(|m| m != id);
        }
        let target = match to {
            BarSection::Start => &mut self.start,
            BarSection::Center => &mut self.center,
            BarSection::End => &mut self.end,
            BarSection::Hidden => return Ok(()),
        };
        let at = index.map_or(target.len(), |i| i.min(target.len()));
        target.insert(at, id.to_string());
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        let mut seen: Vec<&str> = Vec::new();
        for (part, list) in [("start", &self.start), ("center", &self.center), ("end", &self.end)] {
            for id in list {
                if !BAR_MODULES.iter().any(|(known, _)| known == id) {
                    let modules = module_list();
                    let message =
                        t!("config-bar-layout-not-a-module", part = part, id = id, modules = modules);
                    return Err(Error::Invalid(message));
                }
                if seen.contains(&id.as_str()) {
                    return Err(Error::Invalid(t!("config-bar-layout-repeated", id = id)));
                }
                seen.push(id);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Launcher {
    /// Terminal para las aplicaciones que lo piden (`Terminal=true`). Vacío: se usa `$TERMINAL`
    /// y, si no, el primero que haya instalado. Un solo programa (`kitty`) corre las
    /// aplicaciones con `-e`; con varias palabras (`foot -a foo -e`) se usa tal cual como prefijo.
    pub terminal: String,
    /// Cuántos resultados muestra el lanzador (3 a 60).
    pub results: u32,
    /// Búsqueda de archivos del lanzador (se usa con el prefijo `f `).
    pub files: LauncherFiles,
    /// La pestaña con la que se abre: `apps`, `emoji` o `packages`.
    pub tab: String,
    /// Al elegir un emoji: `copy` (al portapapeles) o `type` (copiarlo y escribirlo).
    pub emoji: String,
    /// La búsqueda de paquetes.
    pub packages: LauncherPackages,
    /// La pestaña Portapapeles (el historial de `cliphist`), si `cliphist` está instalado.
    pub clipboard: bool,
    /// Lo que foo tiene y el diseño no (ADR 0016): las pestañas Ventanas y Archivos, los prefijos
    /// `w `, `f `, `e `, `p `, los comandos con `>` y los íconos de las aplicaciones.
    pub extras: bool,
}

impl Default for Launcher {
    fn default() -> Self {
        Self {
            terminal: String::new(),
            results: 8,
            files: LauncherFiles::default(),
            tab: "apps".into(),
            emoji: "copy".into(),
            packages: LauncherPackages::default(),
            clipboard: true,
            extras: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LauncherPackages {
    /// Buscar también en AUR (con paru o yay).
    pub aur: bool,
    /// Buscar también en Flatpak.
    pub flatpak: bool,
    /// Cuántas letras hacen falta para empezar a buscar (1 a 5).
    pub min_chars: u32,
}

impl Default for LauncherPackages {
    fn default() -> Self {
        Self { aur: true, flatpak: true, min_chars: 2 }
    }
}

/// El dock (artboard «Dock, capturas y bloqueo»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dock {
    pub enabled: bool,
    /// Se oculta y aparece al llevar el mouse abajo.
    pub autohide: bool,
    /// Reserva su espacio: las ventanas no lo tapan.
    pub exclusive: bool,
    /// Muestra también las aplicaciones abiertas que no están fijadas.
    pub running: bool,
    /// El tamaño de los íconos en píxeles (32 a 72).
    pub size: u32,
    /// Las aplicaciones fijadas (ids de `.desktop`), en orden.
    pub pinned: Vec<String>,
}

impl Default for Dock {
    fn default() -> Self {
        Self { enabled: true, autohide: false, exclusive: false, running: true, size: 48, pinned: Vec::new() }
    }
}

/// La pantalla de bloqueo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lock {
    /// Con los colores del tema de foo.
    pub theme: bool,
    /// Con el fondo de pantalla desenfocado.
    pub blur: bool,
    /// Bloquear antes de suspender.
    pub before_sleep: bool,
}

impl Default for Lock {
    fn default() -> Self {
        Self { theme: true, blur: true, before_sleep: true }
    }
}

/// Qué pasa cuando no se usa la computadora, en minutos (0 a 60; 0 es nunca).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Idle {
    /// Atenuar la pantalla, como aviso.
    pub dim: u32,
    pub lock: u32,
    /// Apagar la pantalla.
    pub off: u32,
    pub suspend: u32,
    /// No suspender mientras suena audio (música, videos, llamadas).
    pub media_inhibit: bool,
}

impl Default for Idle {
    fn default() -> Self {
        Self { dim: 4, lock: 5, off: 10, suspend: 30, media_inhibit: true }
    }
}

/// La ventana de ajustes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SettingsWindow {
    /// Muestra también las páginas que no están en el diseño (foodies, animaciones, sistema) y la
    /// búsqueda. Apagado por defecto: se ve solo lo del diseño.
    pub extra_pages: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LauncherFiles {
    /// Apagar esto desactiva la búsqueda de archivos: no se recorre ninguna carpeta.
    pub enabled: bool,
    /// Carpetas donde se buscan archivos. Vacío: la carpeta del usuario. `~` al principio vale
    /// por la carpeta del usuario. No se entra en carpetas ocultas ni en `node_modules` o `target`.
    pub roots: Vec<String>,
}

impl Default for LauncherFiles {
    fn default() -> Self {
        Self { enabled: true, roots: Vec::new() }
    }
}

/// Esquina de la pantalla (los foodies, las notificaciones).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

/// Dónde se apilan las tarjetas de notificación: una esquina, o arriba al centro (debajo del notch
/// de la barra).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationPosition {
    TopLeft,
    TopCenter,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl NotificationPosition {
    /// El valor de la configuración (`top-center`...).
    pub fn as_str(self) -> &'static str {
        match self {
            NotificationPosition::TopLeft => "top-left",
            NotificationPosition::TopCenter => "top-center",
            NotificationPosition::TopRight => "top-right",
            NotificationPosition::BottomLeft => "bottom-left",
            NotificationPosition::BottomRight => "bottom-right",
        }
    }
}

/// Los foodies: un foodie (una mascota animada) por agente de IA que corre, con las crías de sus
/// subagentes. Lo que hace cada uno lo guarda `food` (también cuándo se duerme); acá solo se elige
/// dónde se muestran.
///
/// Sin `deny_unknown_fields` a propósito: una configuración vieja con `companion` (la de la mascota de antes, con
/// `mode`, `scale`, `skin` y `sleep_after`) se sigue leyendo. Lo que coincide (`enabled`, `corner`,
/// `connect_agents`) se queda, lo demás se ignora, y al guardar queda como `foodies`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Foodies {
    /// Apagar esto esconde a todos los foodies; `food` sigue guardando el estado de los agentes.
    pub enabled: bool,
    /// Los foodies parados en una esquina de la pantalla, sobre el dock.
    pub dock: bool,
    /// La esquina del dock: `top-left`, `top-right`, `bottom-left` o `bottom-right`.
    pub corner: Corner,
    /// Tamaño de un foodie en el dock, en píxeles lógicos (48 a 160). Las crías miden el 72 %.
    pub size: u32,
    /// Los mini-foodies en la barra (el módulo `foodies`) y el panel de agentes que abren.
    pub bar: bool,
    /// Al arrancar, `food` conecta con los foodies los agentes que ya se usan (los hooks de Claude
    /// Code y el plugin de OpenCode). Apagarlo deja esa configuración como está; lo ya conectado no
    /// se quita.
    pub connect_agents: bool,
    /// Lo que foo tiene y el artboard de los foodies no (ADR 0020): Robotín durmiendo en la barra sin
    /// agentes, el aviso de «ningún agente» en el panel y las horas en «hace cuánto». Apagado.
    pub extras: bool,
}

impl Default for Foodies {
    fn default() -> Self {
        Self {
            enabled: true,
            dock: true,
            corner: Corner::default(),
            size: 96,
            bar: true,
            connect_agents: true,
            extras: false,
        }
    }
}

/// En qué monitores se muestran las tarjetas de notificación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationMonitors {
    /// Solo en el monitor que tiene el foco.
    #[default]
    Focused,
    /// En todos.
    All,
}

/// El servidor de notificaciones (ver `docs/adr/0019-servidor-de-notifications.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Notifications {
    /// Dónde se apilan las tarjetas: una esquina o arriba al centro (`top-center`).
    pub position: NotificationPosition,
    /// Cuántos segundos se muestra una tarjeta normal (1 a 120). Las de urgencia baja duran un
    /// poco menos y las críticas no vencen solas.
    pub timeout: u32,
    /// Cuántas tarjetas se muestran a la vez como máximo (1 a 8).
    pub max_visible: u32,
    /// Cuántas notificaciones guarda el historial (10 a 500).
    pub history: u32,
    /// En qué monitores se muestran las tarjetas.
    pub monitors: NotificationMonitors,
    /// Suena el sonido que pide una notificación (hints `sound-name` y `sound-file`), si hay un
    /// reproductor instalado (`pw-play`, `paplay` o `canberra-gtk-play`).
    pub sound: bool,
    /// Volumen de esos sonidos, de 0 a 100 (propio: no cambia el volumen del sistema).
    pub sound_volume: u32,
    /// Un sonido del tema (`message-new-instant`...) para las notificaciones que no piden ninguno
    /// (las de urgencia baja no suenan). Vacío: ninguno.
    pub default_sound: String,
    /// Agrupar en pantalla las tarjetas de una misma aplicación: se ve la más nueva y «N más».
    /// Apagado por defecto (el diseño no agrupa).
    pub group: bool,
    /// Con «no molestar», las notificaciones críticas (batería baja...) se muestran igual.
    pub critical_in_dnd: bool,
    /// Aplicaciones silenciadas (por su nombre o su `.desktop`, sin distinguir mayúsculas): lo que
    /// mandan va directo al historial, sin tarjeta ni sonido. Lo cambia `foo notify mute|unmute`.
    pub muted_apps: Vec<String>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            position: NotificationPosition::TopRight,
            timeout: 7,
            max_visible: 4,
            history: 100,
            monitors: NotificationMonitors::Focused,
            sound: true,
            sound_volume: 100,
            default_sound: String::new(),
            // El diseño (artboard «NotifyOSD») no agrupa: es un agregado de foo, apagado por defecto.
            group: false,
            critical_in_dnd: true,
            muted_apps: Vec::new(),
        }
    }
}

/// Con qué día empieza la semana en el calendario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekStart {
    #[default]
    Monday,
    Sunday,
}

/// El calendario que se abre desde el reloj de la barra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Calendar {
    /// Con qué día empieza la semana.
    pub week_start: WeekStart,
    /// Muestra el número de semana del año (ISO) a la izquierda de cada fila.
    pub week_numbers: bool,
    /// Archivos `.ics` y carpetas con `.ics` de donde leer eventos (se leen, no se tocan; `~` vale
    /// por la carpeta del usuario). Los eventos propios (`foo calendar add`) van aparte.
    pub ics: Vec<String>,
    /// Cuántos minutos antes de un evento con hora llega la notificación (0 a 120; 0: no avisa).
    pub remind_minutes: u32,
}

impl Default for Calendar {
    fn default() -> Self {
        Self { week_start: WeekStart::default(), week_numbers: false, ics: Vec::new(), remind_minutes: 10 }
    }
}

/// Uso de CPU y memoria en la barra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stats {
    /// Muestra las pastillas de CPU y memoria. Apagado, no se mide nada.
    pub enabled: bool,
    /// Desde qué porcentaje la pastilla se pone en alerta (50 a 100).
    pub warn: u32,
}

impl Default for Stats {
    fn default() -> Self {
        Self { enabled: true, warn: 90 }
    }
}

/// La bandeja del sistema (los íconos de las aplicaciones que se quedan abiertas).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tray {
    /// Apagarla no muestra ningún ícono en la barra (por ejemplo, si ya usás otra bandeja). Las
    /// aplicaciones siguen funcionando igual.
    pub enabled: bool,
}

impl Default for Tray {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Las animaciones de la interfaz (menús, lanzador, notificaciones...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Animations {
    /// Apagadas, todo aparece y desaparece de golpe (sin movimiento).
    pub enabled: bool,
    /// Qué tan rápidas, en porcentaje (50 a 200; 100 es lo normal, 200 es el doble de rápido).
    pub speed: u32,
    /// Los menús de la barra (calendario, Wi-Fi, Bluetooth, música...).
    pub menus: bool,
    /// El lanzador de aplicaciones.
    pub launcher: bool,
    /// El visor de fondos de pantalla.
    pub wallpaper_picker: bool,
    /// Las tarjetas de notificación: cómo entran y cómo se van.
    pub notifications: bool,
    /// El diálogo de autorización (polkit).
    pub polkit: bool,
    /// La bienvenida del primer inicio.
    pub welcome: bool,
    /// El cambio de pestaña en el lanzador y en los ajustes.
    pub tabs: bool,
    /// Las filas que entran o salen de una lista (redes, dispositivos, eventos).
    pub lists: bool,
    /// La barra al arrancar la sesión: sube desde el borde.
    pub bar: bool,
    /// El cambio de tema o de fondo: los colores se funden.
    pub theme: bool,
    /// Cómo pasa el resaltado de un workspace al siguiente en la barra.
    pub workspace: WorkspaceAnimation,
}

/// La animación del módulo de workspaces de la barra al cambiar de workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceAnimation {
    /// La pastilla de color viaja estirándose hasta el workspace nuevo.
    Slide,
    /// El workspace nuevo aparece con un rebote.
    Pop,
    /// El workspace que se deja estalla en chispas y el nuevo aparece con un rebote.
    #[default]
    Explode,
    /// Sin animación: cambia de golpe.
    Off,
}

impl Default for Animations {
    fn default() -> Self {
        Self {
            enabled: true,
            speed: 100,
            menus: true,
            launcher: true,
            wallpaper_picker: true,
            notifications: true,
            polkit: true,
            welcome: true,
            tabs: true,
            lists: true,
            bar: true,
            theme: true,
            workspace: WorkspaceAnimation::Explode,
        }
    }
}

/// Dónde aparece el OSD (el cartel del volumen y el brillo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsdPosition {
    Top,
    #[default]
    Bottom,
}

/// El OSD: el cartel que aparece un instante al cambiar el volumen o el brillo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Osd {
    /// Apagarlo no muestra ningún cartel; el volumen y el brillo se cambian igual.
    pub enabled: bool,
    /// Arriba o abajo, centrado.
    pub position: OsdPosition,
    /// Cuánto se queda a la vista después del último cambio, en milisegundos (500 a 5000).
    pub timeout: u32,
}

impl Default for Osd {
    fn default() -> Self {
        Self { enabled: true, position: OsdPosition::Bottom, timeout: 1500 }
    }
}

/// El menú de energía (`foo power menu`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Power {
    /// Segundos de la cuenta regresiva antes de hibernar, cerrar sesión, reiniciar o apagar (3 a 30).
    pub countdown: u32,
    /// Qué acciones del menú piden confirmación (con la cuenta regresiva) antes de hacerse.
    pub confirm: PowerConfirm,
}

impl Default for Power {
    fn default() -> Self {
        Self { countdown: 10, confirm: PowerConfirm::default() }
    }
}

/// `power.confirm`: apagada, la acción se hace apenas se elige.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PowerConfirm {
    pub hibernate: bool,
    pub logout: bool,
    pub reboot: bool,
    pub poweroff: bool,
}

impl Default for PowerConfirm {
    fn default() -> Self {
        Self { hibernate: true, logout: true, reboot: true, poweroff: true }
    }
}

/// Claro u oscuro, para los colores que salen del fondo de pantalla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    /// Según qué tan clara es la imagen.
    Auto,
}

/// El estilo visual de toda la UI (`theme.style`): las formas, los bordes, la transparencia, la letra
/// y el movimiento de todos los módulos a la vez. Los colores siguen saliendo del tema. ADR 0045.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeStyle {
    /// Material 3, el del diseño.
    #[default]
    Material,
    /// Vidrio: paneles translúcidos sobre lo que hay detrás desenfocado, borde con brillo.
    Glass,
    /// Pixel art: esquinas rectas, bordes y sombras duras, letra de píxeles.
    Pixel,
}

impl ThemeStyle {
    /// Todos, en el orden en que se ofrecen.
    pub const ALL: [ThemeStyle; 3] = [ThemeStyle::Material, ThemeStyle::Glass, ThemeStyle::Pixel];

    /// El id que va en la configuración y en `--json`.
    pub fn id(self) -> &'static str {
        match self {
            ThemeStyle::Material => "material",
            ThemeStyle::Glass => "glass",
            ThemeStyle::Pixel => "pixel",
        }
    }

    /// El estilo con ese id, si existe.
    pub fn from_id(id: &str) -> Option<ThemeStyle> {
        ThemeStyle::ALL.into_iter().find(|s| s.id() == id)
    }
}

/// El tema de colores: cuál se usa y, opcionalmente, colores sueltos que lo pisan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeSettings {
    /// El nombre del tema (`foo`, `nord`... o uno propio de `~/.config/foo/themes/`).
    pub name: String,
    /// El estilo visual de la UI (`material`, `glass` o `pixel`), aparte de los colores.
    pub style: ThemeStyle,
    /// Sacar los colores del fondo de pantalla (con `matugen`) en vez de usar `name`.
    pub auto: bool,
    /// Claro u oscuro para los colores automáticos.
    pub mode: ThemeMode,
    /// El esquema de `matugen` para los colores automáticos (uno de `theme::SCHEMES`).
    pub scheme: String,
    /// Escribir los colores también para otras apps (niri, Zen, GTK, Qt, kitty, foot): `export::sync`.
    /// Es el interruptor «Aplicar a GTK, Qt y terminal». Apagado, foo no toca nada fuera de su carpeta.
    pub apps: bool,
    /// A cuáles de esas apps (`theme.targets.gtk`, `.qt`, `.kitty`, `.foot`, `.borders`).
    pub targets: export::Targets,
    /// El redondeo de las esquinas de las ventanas, en píxeles (0 a 32). Lo aplica niri (`export`).
    pub radius: u32,
    /// La tipografía de la UI (el nombre de una familia instalada). Si no está instalada, Qt usa la
    /// de por defecto del sistema.
    pub font: String,
    /// La tipografía monoespaciada, la de las terminales y el código (kitty, neovim...): el nombre de una
    /// familia instalada. Vacío: foo no opina y cada app sigue con la suya. La UI no la usa: es la de
    /// `font`. La escribe `export::sync` para las apps de `theme.targets` (kitty, neovim).
    pub mono_font: String,
    /// Colores que pisan a los del tema, `#rrggbb`. Vacío: el del tema.
    pub base: String,
    pub surface: String,
    pub accent: String,
    pub text: String,
    pub dim: String,
    pub danger: String,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        let empty = String::new;
        Self {
            name: theme::DEFAULT.into(),
            style: ThemeStyle::default(),
            auto: false,
            apps: true,
            targets: export::Targets::default(),
            radius: theme::DEFAULT_RADIUS,
            mode: ThemeMode::Dark,
            scheme: theme::DEFAULT_SCHEME.into(),
            font: theme::DEFAULT_FONT.into(),
            mono_font: theme::DEFAULT_MONO_FONT.into(),
            base: empty(),
            surface: empty(),
            accent: empty(),
            text: empty(),
            dim: empty(),
            danger: empty(),
        }
    }
}

impl ThemeSettings {
    /// Los colores que pisan al tema, como `(clave, valor)`, sin los vacíos.
    pub fn overrides(&self) -> Vec<(&'static str, &str)> {
        [
            ("base", &self.base),
            ("surface", &self.surface),
            ("accent", &self.accent),
            ("text", &self.text),
            ("dim", &self.dim),
            ("danger", &self.danger),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| (k, v.as_str()))
        .collect()
    }
}

/// El idioma de la interfaz: `auto` (el del sistema) o uno de los que trae foo (`es`, `en` y el
/// pseudo-idioma de prueba `en-XA`; la lista sale de `foo_i18n::available`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Language(String);

impl Default for Language {
    fn default() -> Self {
        Language("auto".into())
    }
}

impl Language {
    /// Un idioma válido, o el error con los que hay.
    pub fn new(code: &str) -> std::result::Result<Language, String> {
        let available = foo_i18n::available();
        if code == "auto" || available.iter().any(|l| l == code) {
            Ok(Language(code.to_string()))
        } else {
            Err(t!("config-language-unknown", code = code, languages = available.join(", ")))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        Language::new(&raw).map_err(serde::de::Error::custom)
    }
}

/// Cómo se acomoda la imagen del fondo en la pantalla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperFit {
    /// Llena la pantalla recortando lo que sobre.
    #[default]
    Fill,
    /// Entra entera, con franjas si no coincide la proporción.
    Fit,
    /// Llena la pantalla deformando la imagen.
    Stretch,
    /// Tamaño original, centrada.
    Center,
}

/// En qué orden pasan los fondos solos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperOrder {
    /// Uno detrás de otro, por nombre.
    #[default]
    Sequential,
    /// Uno cualquiera (distinto del actual).
    Random,
}

/// El fondo de pantalla, que dibuja foo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Wallpaper {
    /// foo dibuja el fondo. Encendido (por defecto) y sin imagen, son las luces que flotan de la
    /// bienvenida y del inicio de sesión (ADR 0023). Apagado, no dibuja nada: sirve si ya usás otro
    /// programa.
    pub enabled: bool,
    /// La imagen actual (ruta completa).
    pub image: String,
    /// La carpeta de donde salen `next`, `previous` y `random`.
    pub dir: String,
    pub fit: WallpaperFit,
    /// Un fondo propio para algunos monitores: nombre del monitor (`DP-4`, `eDP-1`...) → imagen. Los
    /// monitores que no están acá usan `image`.
    pub monitors: BTreeMap<String, String>,
    /// Cada cuántos minutos cambia solo (0 a 1440; 0: no cambia solo). Cambia `image` (los monitores
    /// con fondo propio no).
    pub interval: u32,
    /// En qué orden cambia solo.
    pub order: WallpaperOrder,
    /// Los fondos marcados como favoritos (rutas completas): el visor los marca y los filtra.
    pub favorites: Vec<String>,
    /// Un video de fondo sigue reproduciéndose con la computadora a batería. Apagado (por defecto),
    /// se pausa mientras no esté enchufada, para no gastarla.
    pub video_on_battery: bool,
    /// Cómo aparece un fondo nuevo: `grow` (un círculo que crece; también vacío, lo de siempre),
    /// `fade` (fundido) o `none`.
    pub transition: String,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            // Una instalación nueva ve el mismo fondo que la bienvenida (ADR 0023).
            enabled: true,
            image: String::new(),
            dir: String::new(),
            fit: WallpaperFit::default(),
            monitors: BTreeMap::new(),
            interval: 0,
            order: WallpaperOrder::default(),
            favorites: Vec::new(),
            video_on_battery: false,
            transition: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// El idioma de la interfaz (`auto`: el del sistema).
    pub language: Language,
    pub bar: Bar,
    pub launcher: Launcher,
    /// Antes `companion`: se lee con los dos nombres y se guarda como `foodies`.
    #[serde(alias = "companion")]
    pub foodies: Foodies,
    pub notifications: Notifications,
    pub osd: Osd,
    pub power: Power,
    pub tray: Tray,
    pub animations: Animations,
    pub theme: ThemeSettings,
    pub wallpaper: Wallpaper,
    pub calendar: Calendar,
    pub stats: Stats,
    pub dock: Dock,
    pub lock: Lock,
    pub idle: Idle,
    pub settings: SettingsWindow,
    /// El clima de Open-Meteo (apagado por defecto).
    pub weather: weather::Weather,
    /// La luz nocturna (ver `night.rs`).
    pub night: night::Night,
}

impl Config {
    fn validate(&self) -> Result<()> {
        self.bar.layout.validate()?;
        self.bar.modules.validate()?;
        self.bar.styles.validate()?;
        check_choice(
            "launcher.tab",
            &self.launcher.tab,
            &["apps", "emoji", "packages", "clipboard", "windows", "files"],
        )?;
        check_choice("launcher.emoji", &self.launcher.emoji, &["copy", "type"])?;
        check_choice("wallpaper.transition", &self.wallpaper.transition, &["", "grow", "fade", "none"])?;
        check_range("launcher.packages.min_chars", self.launcher.packages.min_chars, 1, 5)?;
        check_range("dock.size", self.dock.size, 32, 72)?;
        for (key, value) in [
            ("idle.dim", self.idle.dim),
            ("idle.lock", self.idle.lock),
            ("idle.off", self.idle.off),
            ("idle.suspend", self.idle.suspend),
        ] {
            check_range(key, value, 0, 60)?;
        }
        for (key, value, min, max) in [
            ("bar.height", self.bar.height, 24, 80),
            ("bar.width", self.bar.width, 10, 100),
            ("animations.speed", self.animations.speed, 50, 200),
        ] {
            check_range(key, value, min, max)?;
        }
        if self.launcher.files.roots.iter().any(|r| r.trim().is_empty()) {
            return Err(Error::Invalid(t!("config-empty-paths", key = "launcher.files.roots")));
        }
        check_range("launcher.results", self.launcher.results, 3, 60)?;
        check_range("foodies.size", self.foodies.size, 48, 160)?;
        check_range("power.countdown", self.power.countdown, 3, 30)?;
        self.weather.validate()?;
        self.night.validate()?;
        check_range("calendar.remind_minutes", self.calendar.remind_minutes, 0, 120)?;
        if self.calendar.ics.iter().any(|p| p.trim().is_empty() || p.len() > 1000) {
            return Err(Error::Invalid(t!("config-empty-paths", key = "calendar.ics")));
        }
        if self.wallpaper.favorites.len() > 500
            || self.wallpaper.favorites.iter().any(|f| f.trim().is_empty() || f.len() > 4096)
        {
            let message = t!("config-wallpaper-favorites-invalid", max = 500, max_length = 4096);
            return Err(Error::Invalid(message));
        }
        if self.wallpaper.interval > 1440 {
            let (key, value) = ("wallpaper.interval", self.wallpaper.interval);
            let message = t!("config-out-of-range-minutes", key = key, min = 0, max = 1440, value = value);
            return Err(Error::Invalid(message));
        }
        for (monitor, image) in &self.wallpaper.monitors {
            if monitor.trim().is_empty() || monitor.len() > 64 || image.trim().is_empty() {
                return Err(Error::Invalid(t!("config-wallpaper-monitors-invalid", max_length = 64)));
            }
        }
        check_range("stats.warn", self.stats.warn, 50, 100)?;
        check_range("notifications.sound_volume", self.notifications.sound_volume, 0, 100)?;
        let default_sound = &self.notifications.default_sound;
        let valid_sound = default_sound.is_empty()
            || (default_sound.len() <= 64
                && !default_sound.starts_with('.')
                && default_sound.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')));
        if !valid_sound {
            let value = format!("{default_sound:?}");
            return Err(Error::Invalid(t!("config-default-sound-invalid", value = value)));
        }
        if !theme::valid_name(&self.theme.name) {
            let value = format!("{:?}", self.theme.name);
            return Err(Error::Invalid(t!("config-theme-name-invalid", value = value)));
        }
        if !theme::valid_font(&self.theme.font) {
            let value = format!("{:?}", self.theme.font);
            return Err(Error::Invalid(t!("config-theme-font-invalid", value = value)));
        }
        if !theme::valid_mono_font(&self.theme.mono_font) {
            let value = format!("{:?}", self.theme.mono_font);
            return Err(Error::Invalid(t!("config-theme-mono-font-invalid", value = value)));
        }
        check_range("theme.radius", self.theme.radius, 0, theme::MAX_RADIUS)?;
        if !theme::SCHEMES.contains(&self.theme.scheme.as_str()) {
            let (schemes, value) = (theme::SCHEMES.join(", "), format!("{:?}", self.theme.scheme));
            return Err(Error::Invalid(t!("config-theme-scheme-invalid", schemes = schemes, value = value)));
        }
        for (key, value) in self.theme.overrides() {
            if theme::parse_color(value).is_none() {
                let (key, value) = (format!("theme.{key}"), format!("{value:?}"));
                return Err(Error::Invalid(t!("config-theme-color-invalid", key = key, value = value)));
            }
        }
        if !(500..=5000).contains(&self.osd.timeout) {
            let (key, value) = ("osd.timeout", self.osd.timeout);
            let message =
                t!("config-out-of-range-milliseconds", key = key, min = 500, max = 5000, value = value);
            return Err(Error::Invalid(message));
        }
        let n = &self.notifications;
        for (key, value, min, max) in [
            ("notifications.timeout", n.timeout, 1, 120),
            ("notifications.max_visible", n.max_visible, 1, 8),
            ("notifications.history", n.history, 10, 500),
        ] {
            check_range(key, value, min, max)?;
        }
        let valid_app = |app: &String| !app.trim().is_empty() && app.chars().count() <= 128;
        if n.muted_apps.len() > 200 || !n.muted_apps.iter().all(valid_app) {
            return Err(Error::Invalid(t!("config-muted-apps-invalid", max = 200, max_length = 128)));
        }
        Ok(())
    }

    /// Valor de una clave con puntos (`bar.style`), o `None` si no existe.
    pub fn get(&self, key: &str) -> Option<Value> {
        let mut value = serde_json::to_value(self).ok()?;
        for part in key.split('.') {
            value = value.get(part)?.clone();
        }
        Some(value)
    }
}

/// Ruta del archivo de configuración.
pub fn path() -> PathBuf {
    if let Some(custom) = std::env::var_os("FOO_CONFIG") {
        return PathBuf::from(custom);
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("foo").join("config.json")
}

/// Carga la configuración de la ruta por defecto (ver [`path`]).
pub fn load() -> Result<Config> {
    load_from(&path())
}

/// Carga la configuración de `file`. Si no existe, devuelve la de por defecto.
pub fn load_from(file: &Path) -> Result<Config> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(e.into()),
    };
    let config: Config =
        serde_json::from_str(&text).map_err(|e| Error::Invalid(format!("{}: {e}", file.display())))?;
    config.validate()?;
    Ok(config)
}

/// Cambia una clave (`bar.style`, `bar.width`...) y guarda el archivo.
///
/// `raw` se interpreta como JSON (`42`, `true`, `"fill"`) y, si no lo es, como texto
/// (`fill`). Si el resultado no respeta el esquema, no se escribe nada.
pub fn set_in(file: &Path, key: &str, raw: &str) -> Result<Config> {
    let current = load_from(file)?;
    let mut tree = serde_json::to_value(&current).map_err(|e| Error::Invalid(e.to_string()))?;

    let mut parts: Vec<&str> = key.split('.').collect();
    let last = parts.pop().filter(|p| !p.is_empty()).ok_or_else(|| unknown(key))?;
    let mut node = &mut tree;
    for part in parts {
        node = node.get_mut(part).filter(|n| n.is_object()).ok_or_else(|| unknown(key))?;
    }
    let slot = node.as_object_mut().and_then(|o| o.get_mut(last)).ok_or_else(|| unknown(key))?;
    *slot = serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_string()));

    let updated: Config = serde_json::from_value(tree)
        .map_err(|e| Error::Invalid(t!("config-value-invalid", key = key, reason = e.to_string())))?;
    updated.validate()?;
    save_to(file, &updated)?;
    Ok(updated)
}

/// Cambia varias cosas de la configuración de una vez (un solo guardado) y la valida.
pub fn modify_in(file: &Path, change: impl FnOnce(&mut Config)) -> Result<Config> {
    let mut config = load_from(file)?;
    change(&mut config);
    config.validate()?;
    save_to(file, &config)?;
    Ok(config)
}

/// Falla si `value` no está entre `min` y `max` (los dos incluidos).
fn check_range(key: &str, value: u32, min: u32, max: u32) -> Result<()> {
    if (min..=max).contains(&value) {
        return Ok(());
    }
    Err(Error::Invalid(t!("config-out-of-range", key = key, min = min, max = max, value = value)))
}

fn unknown(key: &str) -> Error {
    Error::Invalid(t!("config-key-unknown", key = key))
}

/// Escribe la configuración completa de forma atómica (archivo temporal + rename).
fn save_to(file: &Path, config: &Config) -> Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut text = serde_json::to_string_pretty(config).map_err(|e| Error::Invalid(e.to_string()))?;
    text.push('\n');
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_design_bar_reads_bar_modules_only_when_it_is_drawn() {
        let mut bar = Bar::default();
        assert!(bar.uses_design());
        bar.style = BarStyle::Solid;
        assert!(bar.uses_design());
        bar.style = BarStyle::Fill;
        assert!(!bar.uses_design());
        bar.style = BarStyle::Modular;
        for position in [BarPosition::Bottom, BarPosition::Left, BarPosition::Right] {
            bar.position = position;
            assert!(bar.uses_design());
        }
    }

    #[test]
    fn moving_a_design_module_makes_it_a_group_of_its_own() {
        let mut modules = BarModules::default();
        assert_eq!(modules.section_of("clock"), BarSection::Center);
        modules.move_module("clock", BarSection::End, None).unwrap();
        assert_eq!(modules.section_of("clock"), BarSection::End);
        // `clock` venía con `weather` en un grupo: `weather` se queda sola en el notch.
        assert_eq!(modules.center, vec![vec!["weather".to_string()]]);
        assert_eq!(modules.right.last(), Some(&vec!["clock".to_string()]));
        modules.validate().unwrap();

        // La posición cuenta grupos, desde 0, y se pasa al final si es muy grande.
        modules.move_module("power", BarSection::Start, Some(0)).unwrap();
        assert_eq!(modules.left.first(), Some(&vec!["power".to_string()]));
        modules.move_module("battery", BarSection::Start, Some(99)).unwrap();
        assert_eq!(modules.left.last(), Some(&vec!["battery".to_string()]));
        modules.validate().unwrap();
    }

    #[test]
    fn hiding_a_design_module_takes_it_out_and_drops_empty_groups() {
        let mut modules = BarModules::default();
        modules.move_module("launcher", BarSection::Hidden, None).unwrap();
        assert_eq!(modules.section_of("launcher"), BarSection::Hidden);
        assert_eq!(modules.hidden(), vec!["launcher".to_string()]);
        assert!(modules.left.iter().all(|g| !g.is_empty() && !g.contains(&"launcher".to_string())));
        modules.validate().unwrap();
    }

    #[test]
    fn a_module_of_the_old_bar_is_not_a_design_module() {
        let mut modules = BarModules::default();
        let before = modules.clone();
        assert!(modules.move_module("title", BarSection::Start, None).is_err());
        assert_eq!(modules, before);
    }

    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-config-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("config.json")
    }

    #[test]
    fn the_default_layout_has_every_module_exactly_once() {
        let layout = BarLayout::default();
        let mut all: Vec<&str> =
            layout.start.iter().chain(&layout.center).chain(&layout.end).map(String::as_str).collect();
        all.sort_unstable();
        let mut known: Vec<&str> = BAR_MODULES.iter().map(|(id, _)| *id).collect();
        known.sort_unstable();
        assert_eq!(all, known);
        assert!(layout.hidden().is_empty());
        assert!(layout.validate().is_ok());
        assert_eq!(layout.section_of("clock"), BarSection::Center);
        assert_eq!(layout.section_of("nope"), BarSection::Hidden);
    }

    #[test]
    fn every_bar_module_has_a_description_in_spanish_and_english() {
        let (es, en) = (foo_i18n::Localizer::new("es"), foo_i18n::Localizer::new("en"));
        for (_, message) in BAR_MODULES {
            assert!(es.has(message) && en.has(message), "falta {message} en los catálogos");
        }
        assert_eq!(en.format("config-bar-module-foodies", &[]), "The foodies, the agents' mascots");
        foo_i18n::set_language("es");
        assert_eq!(bar_module_description("clock").as_deref(), Some("Hora y fecha (abre el calendario)"));
        assert_eq!(bar_module_description("nope"), None);
    }

    /// Los textos entre comillas dentro de los corchetes que siguen a `marker` en `text`.
    fn quoted_after(text: &str, marker: &str) -> Vec<String> {
        let start = text.find(marker).unwrap_or_else(|| panic!("no está {marker:?}"));
        let open = start + text[start..].find('[').unwrap();
        let close = open + text[open..].find(']').unwrap();
        text[open + 1..close].split('"').skip(1).step_by(2).map(String::from).collect()
    }

    #[test]
    fn the_ui_lists_of_bar_modules_match_the_config() {
        let shell = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shell");
        let ids: Vec<&str> = BAR_MODULES.iter().map(|(id, _)| *id).collect();

        // El editor de la ventana de ajustes: `{ id: "...", label: "..." }` en el mismo orden.
        let editor = fs::read_to_string(shell.join("settings/LayoutEditor.qml")).unwrap();
        let in_editor: Vec<String> = editor
            .lines()
            .filter_map(|l| l.trim().strip_prefix("{ id: \"")?.split('"').next().map(String::from))
            .collect();
        assert_eq!(in_editor, ids, "shell/settings/LayoutEditor.qml tiene que listar los mismos módulos");

        // El diseño por defecto que usa la UI hasta que `food` contesta.
        let client = fs::read_to_string(shell.join("FooClient.qml")).unwrap();
        let layout = BarLayout::default();
        for (part, expected) in [("start", &layout.start), ("center", &layout.center), ("end", &layout.end)] {
            assert_eq!(
                &quoted_after(&client, &format!("{part}: [")),
                expected,
                "shell/FooClient.qml: el diseño por defecto de {part} no coincide"
            );
        }

        // Y todos los módulos tienen su componente en la barra.
        let bar = fs::read_to_string(shell.join("bar/Bar.qml")).unwrap();
        let handled = ["launcher", "workspaces", "title", "clock", "foodies", "tray", "status"];
        let pills = [
            "notifications",
            "media",
            "cpu",
            "memory",
            "network",
            "wifi",
            "bluetooth",
            "volume",
            "battery",
            "settings",
        ];
        for id in handled {
            assert!(bar.contains(&format!("case \"{id}\"")), "Bar.qml no maneja el módulo {id}");
        }
        let pills_qml = fs::read_to_string(shell.join("bar/SystemPills.qml")).unwrap();
        for id in pills {
            assert!(pills_qml.contains(&format!("\"{id}\"")), "SystemPills.qml no conoce la pastilla {id}");
        }
        let mut covered: Vec<&str> = handled.iter().chain(pills.iter()).copied().collect();
        covered.sort_unstable();
        let mut all = ids.clone();
        all.sort_unstable();
        assert_eq!(covered, all, "hay módulos sin componente (o componentes que no son módulos)");
    }

    #[test]
    fn the_sddm_theme_carries_the_same_foodie_engine_as_the_shell() {
        // SDDM carga sddm/foo/ sola, así que trae su copia del motor: tiene que ser la misma.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in ["FoodieDraw.js", "Foodie.qml"] {
            let shell = fs::read_to_string(root.join("shell/foodies").join(file)).unwrap();
            let sddm = fs::read_to_string(root.join("sddm/foo").join(file)).unwrap();
            assert!(shell == sddm, "sddm/foo/{file} no es igual a shell/foodies/{file}: copialo de nuevo");
        }
    }

    #[test]
    fn modules_move_between_sections_and_hide() {
        let mut layout = BarLayout::default();
        // Al final de otra parte, en una posición, y de vuelta.
        layout.move_module("clock", BarSection::End, None).unwrap();
        assert!(layout.center.is_empty() && layout.end.last().unwrap() == "clock");
        layout.move_module("clock", BarSection::Start, Some(1)).unwrap();
        assert_eq!(layout.start, ["launcher", "clock", "workspaces", "title"]);
        layout.move_module("clock", BarSection::Start, Some(99)).unwrap();
        assert_eq!(layout.start.last().unwrap(), "clock", "una posición que se pasa va al final");
        // Dentro de la misma parte: se reordena, no se duplica.
        layout.move_module("title", BarSection::Start, Some(0)).unwrap();
        assert_eq!(layout.start, ["title", "launcher", "workspaces", "clock"]);
        // Ocultar saca el módulo de todas las partes.
        layout.move_module("cpu", BarSection::Hidden, None).unwrap();
        assert_eq!(layout.hidden(), ["cpu"]);
        assert!(layout.validate().is_ok());
        // Un módulo que no existe es un error y no cambia nada.
        let before = layout.clone();
        assert!(layout.move_module("reloj", BarSection::End, None).is_err());
        assert_eq!(layout, before);
        assert_eq!(BarSection::from_name("LEFT"), Some(BarSection::Start));
        assert_eq!(BarSection::from_name("bottom"), Some(BarSection::End));
        assert_eq!(BarSection::from_name("arriba"), None);
    }

    #[test]
    fn the_layout_is_validated_when_set_from_the_config() {
        let file = temp("layout-set");
        let updated = set_in(&file, "bar.layout.start", r#"["workspaces","launcher"]"#).unwrap();
        assert_eq!(updated.bar.layout.start, ["workspaces", "launcher"]);
        // Un módulo que no existe, repetido o repetido entre partes no se guarda.
        for (key, value) in [
            ("bar.layout.start", r#"["reloj"]"#),
            ("bar.layout.start", r#"["clock","clock"]"#),
            ("bar.layout.center", r#"["launcher"]"#),
            ("bar.layout.end", r#"{"a":1}"#),
            ("bar.layout.nope", "[]"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().bar.layout.start, ["workspaces", "launcher"]);
        // Una configuración vieja sin `layout` sigue valiendo y usa el diseño por defecto.
        let old = temp("layout-old");
        fs::write(&old, r#"{"bar":{"style":"fill"}}"#).unwrap();
        assert_eq!(load_from(&old).unwrap().bar.layout, BarLayout::default());
    }

    #[test]
    fn calendar_and_stats_settings_have_defaults_and_validate() {
        let defaults = load_from(&temp("cal-defaults")).unwrap();
        assert_eq!(
            (defaults.calendar.week_start, defaults.calendar.week_numbers),
            (WeekStart::Monday, false)
        );
        assert_eq!((defaults.stats.enabled, defaults.stats.warn), (true, 90));
        let file = temp("cal-set");
        assert_eq!(
            set_in(&file, "calendar.week_start", "sunday").unwrap().calendar.week_start,
            WeekStart::Sunday
        );
        assert!(set_in(&file, "calendar.week_numbers", "true").unwrap().calendar.week_numbers);
        assert_eq!((defaults.calendar.remind_minutes, defaults.calendar.ics.len()), (10, 0));
        assert_eq!(set_in(&file, "calendar.remind_minutes", "0").unwrap().calendar.remind_minutes, 0);
        let ics = set_in(&file, "calendar.ics", r#"["~/.local/share/khal/calendars"]"#).unwrap().calendar.ics;
        assert_eq!(ics, ["~/.local/share/khal/calendars"]);
        for (key, value) in
            [("calendar.remind_minutes", "121"), ("calendar.ics", r#"[""]"#), ("calendar.ics", "\"x\"")]
        {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert!(!set_in(&file, "stats.enabled", "false").unwrap().stats.enabled);
        assert_eq!(set_in(&file, "stats.warn", "75").unwrap().stats.warn, 75);
        for (key, value) in [
            ("calendar.week_start", "friday"),
            ("calendar.week_numbers", "tal vez"),
            ("stats.warn", "49"),
            ("stats.warn", "101"),
            ("stats.enabled", "quizás"),
            ("stats.nope", "1"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().stats.warn, 75, "lo inválido no se guardó");
    }

    #[test]
    fn notification_monitors_and_sound_have_defaults_and_validate() {
        let defaults = load_from(&temp("notif-more-defaults")).unwrap().notifications;
        assert_eq!((defaults.monitors, defaults.sound), (NotificationMonitors::Focused, true));
        let file = temp("notif-more-set");
        assert_eq!(
            set_in(&file, "notifications.monitors", "all").unwrap().notifications.monitors,
            NotificationMonitors::All
        );
        assert!(!set_in(&file, "notifications.sound", "false").unwrap().notifications.sound);
        let n = set_in(&file, "notifications.sound_volume", "40").unwrap().notifications;
        assert_eq!((n.sound_volume, n.group, n.default_sound.as_str()), (40, false, ""));
        assert_eq!(
            set_in(&file, "notifications.default_sound", "message-new-instant")
                .unwrap()
                .notifications
                .default_sound,
            "message-new-instant"
        );
        assert!(set_in(&file, "notifications.group", "true").unwrap().notifications.group);
        assert!(!set_in(&file, "notifications.group", "false").unwrap().notifications.group);
        for (key, value) in [
            ("notifications.sound_volume", "101"),
            ("notifications.default_sound", "../x"),
            ("notifications.group", "tal vez"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        for (key, value) in [("notifications.monitors", "primary"), ("notifications.sound", "tal vez")] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().notifications.monitors, NotificationMonitors::All);
    }

    #[test]
    fn wallpaper_and_auto_theme_settings_have_defaults_and_validate() {
        let defaults = load_from(&temp("wall-defaults")).unwrap();
        // Sin imagen y encendido: las luces de la bienvenida (ADR 0023).
        assert!(defaults.wallpaper.enabled && defaults.wallpaper.image.is_empty());
        assert!(!set_in(&temp("wall-off"), "wallpaper.enabled", "false").unwrap().wallpaper.enabled);
        assert_eq!(defaults.wallpaper.fit, WallpaperFit::Fill);
        assert_eq!(defaults.language, Language::default());
        assert_eq!(defaults.language.as_str(), "auto");
        assert_eq!(
            set_in(&temp("lang-set"), "language", "en").unwrap().language,
            Language::new("en").unwrap()
        );
        assert_eq!(set_in(&temp("lang-xa"), "language", "en-XA").unwrap().language.as_str(), "en-XA");
        assert!(set_in(&temp("lang-bad"), "language", "fr").is_err());
        assert_eq!(
            (defaults.theme.auto, defaults.theme.mode, defaults.theme.scheme.as_str()),
            (false, ThemeMode::Dark, "tonal-spot")
        );
        let file = temp("wall-set");
        assert!(set_in(&file, "wallpaper.enabled", "true").unwrap().wallpaper.enabled);
        assert_eq!(set_in(&file, "wallpaper.fit", "center").unwrap().wallpaper.fit, WallpaperFit::Center);
        assert_eq!((defaults.wallpaper.interval, defaults.wallpaper.order), (0, WallpaperOrder::Sequential));
        assert!(defaults.wallpaper.monitors.is_empty());
        let w = set_in(&file, "wallpaper.interval", "30").unwrap().wallpaper;
        assert_eq!(w.interval, 30);
        assert_eq!(
            set_in(&file, "wallpaper.order", "random").unwrap().wallpaper.order,
            WallpaperOrder::Random
        );
        let w = set_in(&file, "wallpaper.monitors", r#"{"DP-4":"/x/a.png"}"#).unwrap().wallpaper;
        assert_eq!(w.monitors.get("DP-4").map(String::as_str), Some("/x/a.png"));
        assert!(defaults.wallpaper.favorites.is_empty() && !defaults.wallpaper.video_on_battery);
        let w = set_in(&file, "wallpaper.favorites", r#"["/x/a.png","/x/b.png"]"#).unwrap().wallpaper;
        assert_eq!(w.favorites, ["/x/a.png", "/x/b.png"]);
        assert!(set_in(&file, "wallpaper.video_on_battery", "true").unwrap().wallpaper.video_on_battery);
        let many = format!("[{}]", (0..501).map(|n| format!("\"/x/{n}.png\"")).collect::<Vec<_>>().join(","));
        for (key, value) in [
            ("wallpaper.favorites", many.as_str()),
            ("wallpaper.favorites", r#"[""]"#),
            ("wallpaper.favorites", r#""x""#),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}");
        }
        for (key, value) in [
            ("wallpaper.interval", "1441"),
            ("wallpaper.interval", "-1"),
            ("wallpaper.order", "alfabetico"),
            ("wallpaper.monitors", r#"{"":"/x.png"}"#),
            ("wallpaper.monitors", r#"{"DP-4":""}"#),
            ("wallpaper.monitors", r#"["a"]"#),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(set_in(&file, "wallpaper.image", "/x/a.png").unwrap().wallpaper.image, "/x/a.png");
        assert!(set_in(&file, "theme.auto", "true").unwrap().theme.auto);
        assert_eq!(set_in(&file, "theme.mode", "auto").unwrap().theme.mode, ThemeMode::Auto);
        assert_eq!(set_in(&file, "theme.scheme", "vibrant").unwrap().theme.scheme, "vibrant");
        assert_eq!(set_in(&file, "theme.radius", "20").unwrap().theme.radius, 20);
        assert_eq!(load_from(&temp("style-default")).unwrap().theme.style, ThemeStyle::Material);
        assert_eq!(set_in(&file, "theme.style", r#""glass""#).unwrap().theme.style, ThemeStyle::Glass);
        assert_eq!(set_in(&file, "theme.style", r#""pixel""#).unwrap().theme.style, ThemeStyle::Pixel);
        assert!(set_in(&file, "theme.style", r#""neon""#).is_err(), "un estilo que no existe");
        assert_eq!(load_from(&file).unwrap().theme.style, ThemeStyle::Pixel, "lo inválido no se guardó");
        assert_eq!(load_from(&file).unwrap().get("theme.style"), Some(serde_json::json!("pixel")));
        for style in ThemeStyle::ALL {
            assert_eq!(ThemeStyle::from_id(style.id()), Some(style));
            assert_eq!(serde_json::to_value(style).unwrap(), serde_json::json!(style.id()));
        }
        assert_eq!(set_in(&file, "theme.radius", "0").unwrap().theme.radius, 0, "0 deja las esquinas rectas");
        assert!(set_in(&file, "theme.radius", "33").is_err() && set_in(&file, "theme.radius", "-1").is_err());
        assert_eq!(load_from(&file).unwrap().theme.radius, 0, "lo inválido no se guardó");
        assert_eq!(defaults.theme.font, "Roboto Flex");
        assert_eq!(set_in(&file, "theme.font", "JetBrains Mono").unwrap().theme.font, "JetBrains Mono");
        for bad in ["\"\"", "\"a;b\"", "\"x\\ny\"", "5"] {
            assert!(set_in(&file, "theme.font", bad).is_err(), "theme.font={bad}");
        }
        assert!(set_in(&file, "theme.font", &format!("\"{}\"", "x".repeat(65))).is_err());
        assert_eq!(defaults.theme.mono_font, "", "por defecto foo no opina sobre la monoespaciada");
        assert_eq!(
            set_in(&file, "theme.mono_font", "JetBrains Mono").unwrap().theme.mono_font,
            "JetBrains Mono"
        );
        assert_eq!(
            set_in(&file, "theme.mono_font", "\"\"").unwrap().theme.mono_font,
            "",
            "vacío vuelve a no opinar"
        );
        for bad in ["\"a;b\"", "\"x\\ny\"", "5", "\"   \""] {
            assert!(set_in(&file, "theme.mono_font", bad).is_err(), "theme.mono_font={bad}");
        }
        assert!(set_in(&file, "theme.mono_font", &format!("\"{}\"", "x".repeat(65))).is_err());
        let config = set_in(&file, "theme.mono_font", "Hack").unwrap();
        assert_eq!((config.theme.font.as_str(), config.theme.mono_font.as_str()), ("JetBrains Mono", "Hack"));
        assert_eq!(
            config.get("theme.mono_font"),
            Some(serde_json::json!("Hack")),
            "es una clave de `foo config`"
        );
        for (key, value) in [
            ("wallpaper.fit", "diagonal"),
            ("wallpaper.enabled", "quizás"),
            ("wallpaper.nope", "1"),
            ("theme.mode", "gris"),
            ("theme.scheme", "arcoiris"),
            ("theme.auto", "tal vez"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().theme.scheme, "vibrant", "lo inválido no se guardó");
    }

    #[test]
    fn theme_settings_have_defaults_and_validate() {
        let defaults = load_from(&temp("theme-defaults")).unwrap().theme;
        assert_eq!(defaults.name, "foo-green", "el verde por defecto (ADR 0024)");
        assert!(defaults.overrides().is_empty());
        let file = temp("theme-set");
        assert_eq!(set_in(&file, "theme.name", "nord").unwrap().theme.name, "nord");
        assert_eq!(
            set_in(&file, "theme.accent", "#ff8800").unwrap().theme.overrides(),
            [("accent", "#ff8800")]
        );
        // Vaciar un color vuelve al del tema.
        assert!(set_in(&file, "theme.accent", "\"\"").unwrap().theme.overrides().is_empty());
        // Un color mal escrito, un nombre con ruta o una clave inexistente no escriben nada.
        for (key, value) in [
            ("theme.accent", "naranja"),
            ("theme.accent", "#12345"),
            ("theme.base", "8de4f5"),
            ("theme.name", "../x"),
            ("theme.name", "Nord"),
            ("theme.name", ""),
            ("theme.nope", "#000000"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().theme.name, "nord", "lo inválido no se guardó");
    }

    #[test]
    fn notification_settings_have_defaults_and_validate_their_ranges() {
        let defaults = load_from(&temp("notif-defaults")).unwrap().notifications;
        assert_eq!(
            (defaults.position, defaults.timeout, defaults.max_visible, defaults.history),
            (NotificationPosition::TopRight, 7, 4, 100)
        );
        let file = temp("notif-set");
        let updated = set_in(&file, "notifications.position", "bottom-left").unwrap();
        assert_eq!(updated.notifications.position, NotificationPosition::BottomLeft);
        assert_eq!(set_in(&file, "notifications.timeout", "12").unwrap().notifications.timeout, 12);
        // Fuera de rango o con otro tipo no se escribe nada.
        for (key, value) in [
            ("notifications.timeout", "0"),
            ("notifications.timeout", "121"),
            ("notifications.max_visible", "9"),
            ("notifications.history", "5"),
            ("notifications.history", "501"),
            ("notifications.position", "center"),
            ("notifications.nope", "1"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().notifications.timeout, 12, "lo inválido no se guardó");
    }

    #[test]
    fn notifications_top_center_critical_in_dnd_and_muted_apps() {
        let defaults = load_from(&temp("notif-settings-defaults")).unwrap().notifications;
        assert!(defaults.critical_in_dnd && defaults.muted_apps.is_empty());
        let file = temp("notif-settings");
        let config = set_in(&file, "notifications.position", "top-center").unwrap();
        assert_eq!(config.notifications.position, NotificationPosition::TopCenter);
        assert_eq!(config.get("notifications.position"), Some(Value::from("top-center")));
        assert_eq!(NotificationPosition::TopCenter.as_str(), "top-center");
        assert!(
            !set_in(&file, "notifications.critical_in_dnd", "false").unwrap().notifications.critical_in_dnd
        );
        let config = set_in(&file, "notifications.muted_apps", r#"["Telegram","discord"]"#).unwrap();
        assert_eq!(config.notifications.muted_apps, ["Telegram", "discord"]);
        let config = modify_in(&file, |c| c.notifications.muted_apps.push("Slack".into())).unwrap();
        assert_eq!(config.notifications.muted_apps.len(), 3);
        // Nombres vacíos o larguísimos no.
        for value in [r#"[""]"#, r#"["  "]"#, &format!("[{:?}]", "x".repeat(129))] {
            assert!(set_in(&file, "notifications.muted_apps", value).is_err(), "{value}");
        }
        // Los foodies siguen sin poder ir arriba al centro.
        assert!(set_in(&file, "foodies.corner", "top-center").is_err());
        assert_eq!(load_from(&file).unwrap().notifications.muted_apps.len(), 3, "lo inválido no se guardó");
    }

    #[test]
    fn animations_can_be_turned_off() {
        assert!(load_from(&temp("anim-default")).unwrap().animations.enabled);
        let file = temp("anim-set");
        assert!(!set_in(&file, "animations.enabled", "false").unwrap().animations.enabled);
        assert!(set_in(&file, "animations.enabled", "quizás").is_err());
        let a = load_from(&temp("anim-defaults")).unwrap().animations;
        assert_eq!(a.speed, 100);
        assert!(a.menus && a.launcher && a.wallpaper_picker && a.notifications && a.polkit && a.welcome);
        assert!(a.tabs && a.lists && a.bar && a.theme);
        assert_eq!(set_in(&file, "animations.speed", "150").unwrap().animations.speed, 150);
        assert!(!set_in(&file, "animations.launcher", "false").unwrap().animations.launcher);
        for key in ["tabs", "lists", "bar", "theme"] {
            set_in(&file, &format!("animations.{key}"), "false").unwrap();
            assert!(set_in(&file, &format!("animations.{key}"), "quizás").is_err(), "animations.{key}");
        }
        let a = load_from(&file).unwrap().animations;
        assert!(!a.tabs && !a.lists && !a.bar && !a.theme);
        for bad in ["10", "49", "201", "fast"] {
            assert!(set_in(&file, "animations.speed", bad).is_err(), "animations.speed={bad}");
        }
        assert_eq!(load_from(&file).unwrap().animations.speed, 150, "lo inválido no se guardó");
    }

    #[test]
    fn the_workspace_animation_can_be_chosen() {
        assert_eq!(
            load_from(&temp("ws-anim-default")).unwrap().animations.workspace,
            WorkspaceAnimation::Explode
        );
        let file = temp("ws-anim-set");
        for (raw, want) in [
            ("explode", WorkspaceAnimation::Explode),
            ("pop", WorkspaceAnimation::Pop),
            ("off", WorkspaceAnimation::Off),
            ("slide", WorkspaceAnimation::Slide),
        ] {
            assert_eq!(set_in(&file, "animations.workspace", raw).unwrap().animations.workspace, want);
        }
        assert!(set_in(&file, "animations.workspace", "boom").is_err());
        assert_eq!(
            load_from(&file).unwrap().animations.workspace,
            WorkspaceAnimation::Slide,
            "lo inválido no se guardó"
        );
    }

    #[test]
    fn tray_can_be_turned_off() {
        assert!(load_from(&temp("tray-default")).unwrap().tray.enabled);
        let file = temp("tray-set");
        assert!(!set_in(&file, "tray.enabled", "false").unwrap().tray.enabled);
        assert!(set_in(&file, "tray.enabled", "quizás").is_err());
        assert!(set_in(&file, "tray.nope", "1").is_err());
        assert!(!load_from(&file).unwrap().tray.enabled, "lo inválido no se guardó");
    }

    #[test]
    fn the_power_countdown_has_a_default_and_a_range() {
        assert_eq!(load_from(&temp("power-default")).unwrap().power.countdown, 10);
        let file = temp("power-set");
        assert_eq!(set_in(&file, "power.countdown", "5").unwrap().power.countdown, 5);
        for bad in ["2", "31", "diez"] {
            assert!(set_in(&file, "power.countdown", bad).is_err(), "{bad}");
        }
        assert_eq!(load_from(&file).unwrap().power.countdown, 5, "lo inválido no se guardó");
    }

    #[test]
    fn osd_settings_have_defaults_and_validate_their_ranges() {
        let defaults = load_from(&temp("osd-defaults")).unwrap().osd;
        assert_eq!(
            (defaults.enabled, defaults.position, defaults.timeout),
            (true, OsdPosition::Bottom, 1500)
        );
        let file = temp("osd-set");
        assert_eq!(set_in(&file, "osd.position", "top").unwrap().osd.position, OsdPosition::Top);
        assert!(!set_in(&file, "osd.enabled", "false").unwrap().osd.enabled);
        assert_eq!(set_in(&file, "osd.timeout", "3000").unwrap().osd.timeout, 3000);
        for (key, value) in [
            ("osd.timeout", "499"),
            ("osd.timeout", "5001"),
            ("osd.position", "left"),
            ("osd.enabled", "quizás"),
            ("osd.nope", "1"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value}");
        }
        assert_eq!(load_from(&file).unwrap().osd.timeout, 3000, "lo inválido no se guardó");
    }

    #[test]
    fn missing_file_gives_defaults() {
        let config = load_from(&temp("missing")).unwrap();
        assert_eq!(
            config.bar,
            Bar {
                enabled: true,
                style: BarStyle::Modular,
                position: BarPosition::Top,
                height: 40,
                width: 34,
                layout: BarLayout::default(),
                island: false,
                notch: true,
                expand: true,
                monitors: Vec::new(),
                modules: BarModules::default(),
                styles: BarStyles::default(),
            }
        );
        // Los módulos del diseño, en su orden; uno desconocido, repetido o un grupo vacío es un error.
        assert_eq!(config.bar.modules.center, vec![vec!["clock".to_string(), "weather".to_string()]]);
        assert_eq!(config.bar.modules.right[2].len(), 5);
        let file = temp("modules");
        assert!(set_in(&file, "bar.modules.left", r#"[["launcher"],["nope"]]"#).is_err());
        assert!(set_in(&file, "bar.modules.left", r#"[["launcher"],["power"]]"#).is_err());
        assert!(set_in(&file, "bar.modules.left", r#"[[]]"#).is_err());
        assert!(set_in(&file, "bar.styles.clock", r#""big""#).is_err());
        assert_eq!(set_in(&file, "bar.styles.clock", r#""time""#).unwrap().bar.styles.clock, "time");
    }

    #[test]
    fn partial_file_keeps_defaults() {
        let file = temp("partial");
        fs::write(&file, r#"{"bar":{"style":"fill"}}"#).unwrap();
        let config = load_from(&file).unwrap();
        assert_eq!(config.bar.style, BarStyle::Fill);
        assert_eq!((config.bar.height, config.bar.width), (40, 34));
    }

    #[test]
    fn set_persists_and_reloads() {
        let file = temp("set");
        let config = set_in(&file, "bar.style", "fill").unwrap();
        assert_eq!(config.bar.style, BarStyle::Fill);
        set_in(&file, "bar.width", "50").unwrap();
        let reloaded = load_from(&file).unwrap();
        assert_eq!((reloaded.bar.style, reloaded.bar.width), (BarStyle::Fill, 50));
        // Idempotente.
        assert_eq!(set_in(&file, "bar.width", "50").unwrap(), reloaded);
        // Apagar la barra y cambiarla de borde.
        assert!(!set_in(&file, "bar.enabled", "false").unwrap().bar.enabled);
        assert_eq!(set_in(&file, "bar.position", r#""left""#).unwrap().bar.position, BarPosition::Left);
        let reloaded = load_from(&file).unwrap();
        assert!(!reloaded.bar.enabled);
        assert_eq!(reloaded.bar.position, BarPosition::Left);
    }

    #[test]
    fn set_rejects_bad_input_without_writing() {
        let file = temp("bad");
        set_in(&file, "bar.height", "48").unwrap();
        let before = fs::read_to_string(&file).unwrap();
        for (key, value) in [
            ("bar.height", "500"),
            ("bar.width", "5"),
            ("bar.style", "flotante"),
            ("bar.position", "centro"),
            ("launcher.results", "2"),
            ("launcher.results", "61"),
            ("launcher.terminal", "5"),
            ("launcher.nope", "1"),
            ("bar.height", "alto"),
            ("bar.nope", "1"),
            ("nope", "1"),
            ("", "1"),
            ("bar", "1"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value} debería fallar");
        }
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }

    #[test]
    fn position_can_be_set_to_every_edge() {
        let file = temp("position");
        for edge in ["top", "left", "right", "bottom"] {
            let config = set_in(&file, "bar.position", edge).unwrap();
            assert_eq!(config.get("bar.position"), Some(Value::from(edge)));
        }
    }

    #[test]
    fn launcher_keys() {
        let file = temp("launcher");
        let config = set_in(&file, "launcher.terminal", "kitty").unwrap();
        assert_eq!(config.launcher.terminal, "kitty");
        // Con varias palabras, y volver a vacío.
        assert_eq!(
            set_in(&file, "launcher.terminal", "foot -a foo -e").unwrap().launcher.terminal,
            "foot -a foo -e"
        );
        assert_eq!(set_in(&file, "launcher.terminal", "").unwrap().launcher.terminal, "");
        assert_eq!(set_in(&file, "launcher.results", "10").unwrap().launcher.results, 10);
        assert_eq!(
            Config::default().launcher,
            Launcher {
                terminal: String::new(),
                results: 8,
                files: LauncherFiles::default(),
                tab: "apps".into(),
                emoji: "copy".into(),
                packages: LauncherPackages::default(),
                clipboard: true,
                extras: false,
            }
        );
        assert!(set_in(&file, "launcher.tab", r#""nope""#).is_err());
        assert_eq!(set_in(&file, "launcher.tab", r#""clipboard""#).unwrap().launcher.tab, "clipboard");
        assert!(set_in(&file, "launcher.extras", "true").unwrap().launcher.extras);
        assert_eq!(set_in(&file, "idle.suspend", "0").unwrap().idle.suspend, 0);
        assert!(set_in(&file, "idle.suspend", "61").is_err());
        assert!(!Config::default().settings.extra_pages, "por defecto, solo lo del diseño");
    }

    #[test]
    fn launcher_files_keys() {
        let file = temp("launcher-files");
        let config = Config::default();
        assert_eq!(config.get("launcher.files.enabled"), Some(Value::Bool(true)));
        assert_eq!(config.get("launcher.files.roots"), Some(Value::Array(vec![])));
        // Una lista se pasa como JSON.
        let set = set_in(&file, "launcher.files.roots", r#"["~/Documentos", "/mnt/datos"]"#).unwrap();
        assert_eq!(set.launcher.files.roots, ["~/Documentos", "/mnt/datos"]);
        assert!(!set_in(&file, "launcher.files.enabled", "false").unwrap().launcher.files.enabled);
        assert!(set_in(&file, "launcher.files.roots", r#"["ok", ""]"#).is_err());
        assert!(set_in(&file, "launcher.files.roots", "5").is_err());
        assert!(set_in(&file, "launcher.files.enabled", "quizás").is_err());
        assert_eq!(load_from(&file).unwrap().launcher.files.roots, ["~/Documentos", "/mnt/datos"]);
    }

    #[test]
    fn foodies_keys() {
        let file = temp("foodies");
        let config = Config::default();
        assert_eq!(config.get("foodies.enabled"), Some(Value::Bool(true)));
        assert_eq!(config.get("foodies.dock"), Some(Value::Bool(true)));
        assert_eq!(config.get("foodies.corner"), Some(Value::from("bottom-right")));
        assert_eq!(config.get("foodies.size"), Some(Value::from(96)));
        assert_eq!(config.get("foodies.bar"), Some(Value::Bool(true)));
        assert_eq!(config.get("foodies.connect_agents"), Some(Value::Bool(true)));
        assert!(config.get("companion").is_none());

        assert!(!set_in(&file, "foodies.enabled", "false").unwrap().foodies.enabled);
        assert!(!set_in(&file, "foodies.dock", "false").unwrap().foodies.dock);
        assert!(!set_in(&file, "foodies.bar", "false").unwrap().foodies.bar);
        assert!(!set_in(&file, "foodies.connect_agents", "false").unwrap().foodies.connect_agents);
        for (raw, corner) in [
            ("top-left", Corner::TopLeft),
            ("top-right", Corner::TopRight),
            ("bottom-left", Corner::BottomLeft),
            ("bottom-right", Corner::BottomRight),
        ] {
            assert_eq!(set_in(&file, "foodies.corner", raw).unwrap().foodies.corner, corner);
        }
        assert_eq!(set_in(&file, "foodies.size", "48").unwrap().foodies.size, 48);
        assert_eq!(set_in(&file, "foodies.size", "160").unwrap().foodies.size, 160);
        let reloaded = load_from(&file).unwrap();
        assert_eq!(
            reloaded.foodies,
            Foodies {
                enabled: false,
                dock: false,
                corner: Corner::BottomRight,
                size: 160,
                bar: false,
                connect_agents: false,
                extras: false
            }
        );
    }

    #[test]
    fn foodies_reject_bad_values_without_writing() {
        let file = temp("foodies-bad");
        set_in(&file, "foodies.size", "120").unwrap();
        let before = fs::read_to_string(&file).unwrap();
        for (key, value) in [
            ("foodies.size", "47"),
            ("foodies.size", "161"),
            ("foodies.size", "grande"),
            ("foodies.size", "96.5"),
            ("foodies.enabled", "quizás"),
            ("foodies.dock", "5"),
            ("foodies.corner", "centro"),
            ("foodies.corner", "bottom_right"),
            ("foodies.corner", "BottomRight"),
            // Las claves de la mascota de antes ya no existen.
            ("foodies.skin", "dots-robot"),
            ("foodies.mode", "overlay"),
            ("foodies.scale", "3"),
            ("foodies.sleep_after", "120"),
            ("companion.enabled", "false"),
            ("foodies.nope", "1"),
        ] {
            assert!(set_in(&file, key, value).is_err(), "{key}={value} debería fallar");
        }
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }

    #[test]
    fn an_old_companion_config_loads_as_foodies() {
        // La configuración de la mascota de antes: lo que coincide se queda, lo demás se ignora.
        let file = temp("foodies-migration");
        let old = r#"{
            "companion": {
                "enabled": false, "mode": "overlay", "corner": "top-left", "scale": 5,
                "skin": "dots-robot-pico", "sleep_after": 300, "connect_agents": false
            },
            "bar": { "layout": { "start": ["launcher"], "center": ["clock"], "end": ["companion", "tray"] } }
        }"#;
        fs::write(&file, old).unwrap();
        let config = load_from(&file).unwrap();
        assert_eq!(
            config.foodies,
            Foodies { enabled: false, corner: Corner::TopLeft, connect_agents: false, ..Foodies::default() }
        );
        assert_eq!(config.bar.layout.end, ["foodies", "tray"]);
        assert_eq!(config.bar.layout.section_of("foodies"), BarSection::End);

        // Al guardar queda con los nombres nuevos y sin las claves viejas.
        let saved = set_in(&file, "foodies.size", "64").unwrap();
        assert_eq!(saved.foodies.size, 64);
        let text = fs::read_to_string(&file).unwrap();
        let tree: Value = serde_json::from_str(&text).unwrap();
        assert!(tree.get("companion").is_none(), "{text}");
        assert_eq!(tree["foodies"]["corner"], "top-left");
        assert!(tree["foodies"].get("skin").is_none() && tree["foodies"].get("sleep_after").is_none());
        assert_eq!(tree["bar"]["layout"]["end"], serde_json::json!(["foodies", "tray"]));
        assert!(!text.contains("companion"), "{text}");
        assert_eq!(load_from(&file).unwrap(), saved);
    }

    #[test]
    fn a_saved_layout_with_companion_loads_as_foodies() {
        let file = temp("layout-companion");
        fs::write(&file, r#"{"bar":{"layout":{"start":["companion"],"center":[],"end":["clock"]}}}"#)
            .unwrap();
        let layout = load_from(&file).unwrap().bar.layout;
        assert_eq!(layout.start, ["foodies"]);
        assert!(layout.validate().is_ok());
        // `set` con el id viejo también sirve, y moverlo por su nombre viejo mueve el de ahora.
        let updated = set_in(&file, "bar.layout.end", r#"["clock","companion"]"#);
        assert!(updated.is_err(), "repetido entre partes: está en start como foodies");
        let mut layout = BarLayout::default();
        layout.move_module("companion", BarSection::Start, Some(0)).unwrap();
        assert_eq!(layout.start[0], "foodies");
        assert!(!layout.end.iter().any(|m| m == "foodies" || m == "companion"));
    }

    #[test]
    fn invalid_file_is_an_error() {
        let file = temp("garbage");
        fs::write(&file, "{ no es json").unwrap();
        assert!(matches!(load_from(&file), Err(Error::Invalid(_))));
        fs::write(&file, r#"{"bar":{"colour":"rojo"}}"#).unwrap();
        assert!(load_from(&file).is_err());
    }

    #[test]
    fn get_by_dotted_key() {
        let config = Config::default();
        assert_eq!(config.get("bar.width"), Some(Value::from(34)));
        assert_eq!(config.get("bar.style"), Some(Value::from("modular")));
        assert_eq!(config.get("bar.position"), Some(Value::from("top")));
        assert!(config.get("bar.nope").is_none());
    }
}
