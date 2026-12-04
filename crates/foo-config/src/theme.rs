//! Temas de colores de foo.
//!
//! Un tema es un archivo `<nombre>.json` con seis colores (`base`, `surface`, `accent`, `text`, `dim`
//! y `danger`). Los que vienen con foo están compilados adentro (carpeta `themes/` del repositorio) y
//! los propios van en `~/.config/foo/themes/` (junto al archivo de configuración); un tema propio con
//! el mismo nombre que uno de foo lo reemplaza. La configuración elige el tema (`theme.name`) y puede
//! pisar colores sueltos (`theme.accent`...). Decisiones: `docs/adr/0025-themes.md`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{Config, Error, Result};

/// Los seis colores, en el orden en que se muestran.
pub const KEYS: [&str; 6] = ["base", "surface", "accent", "text", "dim", "danger"];

/// El tema que se usa si no se elige otro (o si el elegido no existe): el verde (ADR 0024).
pub const DEFAULT: &str = "foo-green";

const BUILTIN: [(&str, &str); 17] = [
    ("foo", include_str!("../../../themes/foo.json")),
    ("foo-light", include_str!("../../../themes/foo-light.json")),
    ("foo-green", include_str!("../../../themes/foo-green.json")),
    ("foo-green-light", include_str!("../../../themes/foo-green-light.json")),
    ("foo-blue", include_str!("../../../themes/foo-blue.json")),
    ("foo-blue-light", include_str!("../../../themes/foo-blue-light.json")),
    ("foo-pink", include_str!("../../../themes/foo-pink.json")),
    ("foo-pink-light", include_str!("../../../themes/foo-pink-light.json")),
    ("foo-orange", include_str!("../../../themes/foo-orange.json")),
    ("foo-orange-light", include_str!("../../../themes/foo-orange-light.json")),
    ("foo-teal", include_str!("../../../themes/foo-teal.json")),
    ("foo-teal-light", include_str!("../../../themes/foo-teal-light.json")),
    ("catppuccin-mocha", include_str!("../../../themes/catppuccin-mocha.json")),
    ("nord", include_str!("../../../themes/nord.json")),
    ("gruvbox", include_str!("../../../themes/gruvbox.json")),
    ("tokyo-night", include_str!("../../../themes/tokyo-night.json")),
    ("rose-pine", include_str!("../../../themes/rose-pine.json")),
];

/// Los roles de Material 3 que la UI usa además de los seis colores, con los nombres de `matugen`.
/// Los seis colores ya son roles de M3: `base` es `surface`, `surface` es `surface_container_high`,
/// `accent` es `primary`, `text` es `on_surface`, `dim` es `on_surface_variant` y `danger` es `error`.
/// Un tema que no los trae los recibe calculados a partir de los seis ([`Colors::complete`]).
pub const ROLES: [&str; 25] = [
    "surface_container_lowest",
    "surface_container_low",
    "surface_container",
    "surface_container_highest",
    "outline",
    "outline_variant",
    "on_primary",
    "primary_container",
    "on_primary_container",
    "secondary_container",
    "on_secondary_container",
    "on_error",
    "error_container",
    "on_error_container",
    "tertiary_container",
    "on_tertiary_container",
    "secondary",
    "inverse_surface",
    "inverse_on_surface",
    "inverse_primary",
    // Fuera de M3: los colores de categoría del diseño (las iniciales del lanzador) y el de «listo».
    "cyan_container",
    "on_cyan_container",
    "olive_container",
    "on_olive_container",
    "success",
];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Colors {
    pub base: String,
    pub surface: String,
    pub accent: String,
    pub text: String,
    pub dim: String,
    pub danger: String,
    /// Los roles de M3 ([`ROLES`]); vacíos hasta [`Colors::complete`] si el tema no los trae.
    #[serde(flatten)]
    pub roles: Roles,
}

/// Los roles de Material 3 de [`ROLES`]. En el JSON van al lado de los seis colores.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Roles {
    pub surface_container_lowest: String,
    pub surface_container_low: String,
    pub surface_container: String,
    pub surface_container_highest: String,
    pub outline: String,
    pub outline_variant: String,
    pub on_primary: String,
    pub primary_container: String,
    pub on_primary_container: String,
    pub secondary_container: String,
    pub on_secondary_container: String,
    pub on_error: String,
    pub error_container: String,
    pub on_error_container: String,
    pub tertiary_container: String,
    pub on_tertiary_container: String,
    pub secondary: String,
    pub inverse_surface: String,
    pub inverse_on_surface: String,
    pub inverse_primary: String,
    pub cyan_container: String,
    pub on_cyan_container: String,
    pub olive_container: String,
    pub on_olive_container: String,
    pub success: String,
}

impl Roles {
    fn slot(&mut self, key: &str) -> Option<&mut String> {
        Some(match key {
            "surface_container_lowest" => &mut self.surface_container_lowest,
            "surface_container_low" => &mut self.surface_container_low,
            "surface_container" => &mut self.surface_container,
            "surface_container_highest" => &mut self.surface_container_highest,
            "outline" => &mut self.outline,
            "outline_variant" => &mut self.outline_variant,
            "on_primary" => &mut self.on_primary,
            "primary_container" => &mut self.primary_container,
            "on_primary_container" => &mut self.on_primary_container,
            "secondary_container" => &mut self.secondary_container,
            "on_secondary_container" => &mut self.on_secondary_container,
            "on_error" => &mut self.on_error,
            "error_container" => &mut self.error_container,
            "on_error_container" => &mut self.on_error_container,
            "tertiary_container" => &mut self.tertiary_container,
            "on_tertiary_container" => &mut self.on_tertiary_container,
            "secondary" => &mut self.secondary,
            "inverse_surface" => &mut self.inverse_surface,
            "inverse_on_surface" => &mut self.inverse_on_surface,
            "inverse_primary" => &mut self.inverse_primary,
            "cyan_container" => &mut self.cyan_container,
            "on_cyan_container" => &mut self.on_cyan_container,
            "olive_container" => &mut self.olive_container,
            "on_olive_container" => &mut self.on_olive_container,
            "success" => &mut self.success,
            _ => return None,
        })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        Some(match key {
            "surface_container_lowest" => &self.surface_container_lowest,
            "surface_container_low" => &self.surface_container_low,
            "surface_container" => &self.surface_container,
            "surface_container_highest" => &self.surface_container_highest,
            "outline" => &self.outline,
            "outline_variant" => &self.outline_variant,
            "on_primary" => &self.on_primary,
            "primary_container" => &self.primary_container,
            "on_primary_container" => &self.on_primary_container,
            "secondary_container" => &self.secondary_container,
            "on_secondary_container" => &self.on_secondary_container,
            "on_error" => &self.on_error,
            "error_container" => &self.error_container,
            "on_error_container" => &self.on_error_container,
            "tertiary_container" => &self.tertiary_container,
            "on_tertiary_container" => &self.on_tertiary_container,
            "secondary" => &self.secondary,
            "inverse_surface" => &self.inverse_surface,
            "inverse_on_surface" => &self.inverse_on_surface,
            "inverse_primary" => &self.inverse_primary,
            "cyan_container" => &self.cyan_container,
            "on_cyan_container" => &self.on_cyan_container,
            "olive_container" => &self.olive_container,
            "on_olive_container" => &self.on_olive_container,
            "success" => &self.success,
            _ => return None,
        })
    }
}

impl Colors {
    /// Uno de los seis colores o de los roles de M3.
    pub fn get(&self, key: &str) -> Option<&str> {
        Some(match key {
            "base" => &self.base,
            "surface" => &self.surface,
            "accent" => &self.accent,
            "text" => &self.text,
            "dim" => &self.dim,
            "danger" => &self.danger,
            _ => return self.roles.get(key),
        })
    }

    fn slot(&mut self, key: &str) -> Option<&mut String> {
        Some(match key {
            "base" => &mut self.base,
            "surface" => &mut self.surface,
            "accent" => &mut self.accent,
            "text" => &mut self.text,
            "dim" => &mut self.dim,
            "danger" => &mut self.danger,
            _ => return self.roles.slot(key),
        })
    }

    /// Completa los roles de M3 que falten calculándolos a partir de los seis colores, mezclándolos
    /// como hace Material 3 con sus tonos (aproximado: un tema hecho con `matugen` los trae exactos).
    pub fn complete(&mut self) {
        let dark = luminance(&self.base).unwrap_or(0.0) < 0.4;
        let (base, surface, accent) = (self.base.clone(), self.surface.clone(), self.accent.clone());
        let (text, dim, danger) = (self.text.clone(), self.dim.clone(), self.danger.clone());
        // El texto sobre un color: blanco, el fondo oscurecido o negro, el que más contraste dé.
        let on = |color: &str| -> String {
            let candidates = ["#ffffff".to_string(), mix(&base, "#000000", 0.6), "#000000".to_string()];
            candidates
                .into_iter()
                .max_by(|a, b| {
                    let (ca, cb) = (contrast(a, color).unwrap_or(0.0), contrast(b, color).unwrap_or(0.0));
                    ca.total_cmp(&cb)
                })
                .unwrap_or_else(|| "#ffffff".to_string())
        };
        let derived = [
            (
                "surface_container_lowest",
                if dark { mix(&base, "#000000", 0.35) } else { mix(&base, "#ffffff", 0.7) },
            ),
            ("surface_container_low", mix(&base, &surface, 0.35)),
            ("surface_container", mix(&base, &surface, 0.65)),
            ("surface_container_highest", mix(&surface, &text, 0.08)),
            ("outline", dim.clone()),
            ("outline_variant", mix(&surface, &dim, 0.35)),
            ("on_primary", on(&accent)),
            ("primary_container", mix(&base, &accent, if dark { 0.35 } else { 0.25 })),
            ("on_primary_container", mix(&text, &accent, if dark { 0.3 } else { 0.4 })),
            ("secondary_container", mix(&surface, &accent, 0.18)),
            ("on_secondary_container", text.clone()),
            ("on_error", on(&danger)),
            ("error_container", mix(&base, &danger, 0.35)),
            ("on_error_container", mix(&text, &danger, 0.25)),
            // Sin un terciario propio, el contenedor terciario es el secundario corrido hacia el error.
            ("tertiary_container", mix(&mix(&surface, &accent, 0.18), &danger, 0.3)),
            ("on_tertiary_container", mix(&text, &danger, 0.3)),
            // El secundario: el primario apagado hacia el texto. Los inversos (el aviso de abajo):
            // el texto como fondo, el fondo como texto y el primario del modo contrario.
            ("secondary", mix(&dim, &accent, 0.25)),
            ("inverse_surface", text.clone()),
            ("inverse_on_surface", mix(&base, &text, 0.12)),
            (
                "inverse_primary",
                if dark { mix(&accent, "#000000", 0.5) } else { mix(&accent, "#ffffff", 0.5) },
            ),
            // Los de categoría y «listo» no dependen del acento: son los del diseño (artboard
            // «Launcher» y «LauncherInstall»), en su versión oscura o clara.
            ("cyan_container", (if dark { "#0f4c5c" } else { "#b8eaff" }).to_string()),
            ("on_cyan_container", (if dark { "#b8eaff" } else { "#001f28" }).to_string()),
            ("olive_container", (if dark { "#4c4c1f" } else { "#e6e6a8" }).to_string()),
            ("on_olive_container", (if dark { "#e6e6a8" } else { "#1c1d00" }).to_string()),
            ("success", (if dark { "#b7f397" } else { "#386a20" }).to_string()),
        ];
        for (key, value) in derived {
            if let Some(slot) = self.roles.slot(key) {
                if parse_color(slot).is_none() {
                    *slot = value;
                }
            }
        }
    }
}

/// Luminancia relativa (WCAG) de un `#rrggbb`.
fn luminance(color: &str) -> Option<f64> {
    let hex = color.strip_prefix('#')?;
    let channel = |i: usize| {
        let v = u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()? as f64 / 255.0;
        Some(if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) })
    };
    Some(0.2126 * channel(0)? + 0.7152 * channel(2)? + 0.0722 * channel(4)?)
}

/// Mezcla dos `#rrggbb`: `amount` 0 es `a` y 1 es `b`. Si alguno no es un color, devuelve `a`.
pub(crate) fn mix(a: &str, b: &str, amount: f64) -> String {
    let rgb = |c: &str| -> Option<[f64; 3]> {
        let hex = c.strip_prefix('#')?;
        let ch = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok().map(f64::from);
        Some([ch(0)?, ch(2)?, ch(4)?])
    };
    match (rgb(a), rgb(b)) {
        (Some(x), Some(y)) => {
            let c = |i: usize| (x[i] + (y[i] - x[i]) * amount).round().clamp(0.0, 255.0) as u8;
            format!("#{:02x}{:02x}{:02x}", c(0), c(1), c(2))
        }
        _ => a.to_string(),
    }
}

/// El contenido de un archivo de tema.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    #[serde(default)]
    pub description: String,
    pub colors: Colors,
}

/// Un tema disponible.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Info {
    pub name: String,
    pub description: String,
    /// `true` si viene con foo; `false` si es un archivo propio (aunque reemplace a uno de foo).
    pub builtin: bool,
    /// Sus seis colores (para mostrar una muestra).
    pub colors: Colors,
}

/// El tema que se muestra: el elegido (o el que sale del fondo) con los colores pisados aplicados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resolved {
    /// El tema que se está usando de verdad (`wallpaper` si los colores salen del fondo).
    pub name: String,
    /// El estilo visual de la UI (`theme.style`: `material`, `glass` o `pixel`).
    pub style: String,
    /// De dónde salen los colores: `theme` (un tema con nombre) o `wallpaper` (la imagen de fondo).
    pub source: String,
    /// La imagen de la que salieron los colores, si `source` es `wallpaper`.
    pub image: Option<String>,
    pub colors: Colors,
    /// Los colores que la configuración pisa (`base`, `accent`...).
    pub overridden: Vec<String>,
    /// Por qué no se pudo usar lo pedido (el tema no existe, `matugen` falló...): se usó otro.
    pub error: Option<String>,
}

/// El redondeo de esquinas de las ventanas por defecto (`theme.radius`), en píxeles, y el máximo.
pub const DEFAULT_RADIUS: u32 = 12;
pub const MAX_RADIUS: u32 = 32;

/// Los esquemas de `matugen` que se aceptan (`theme.scheme`).
pub const SCHEMES: [&str; 10] = [
    "tonal-spot",
    "content",
    "expressive",
    "fidelity",
    "fruit-salad",
    "monochrome",
    "neutral",
    "rainbow",
    "vibrant",
    "smart",
];

/// El esquema por defecto.
pub const DEFAULT_SCHEME: &str = "tonal-spot";

/// La tipografía por defecto (la misma que usa Taurus).
pub const DEFAULT_FONT: &str = "Roboto Flex";

/// ¿Es un nombre de familia de letra razonable? Letras, números, espacios y `- _ . +`, hasta 64.
pub fn valid_font(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '+'))
}

/// La tipografía monoespaciada por defecto: ninguna. Vacío quiere decir que foo no opina y cada app
/// (kitty, neovim...) sigue con la que tenga en su configuración.
pub const DEFAULT_MONO_FONT: &str = "";

/// ¿Sirve como `theme.mono_font`? Vacío (no opinar) o el nombre de una familia razonable.
pub fn valid_mono_font(name: &str) -> bool {
    name.is_empty() || valid_font(name)
}

/// De la salida de `fc-list --format '%{family[0]}\n' :spacing=100` saca las familias monoespaciadas
/// que sirven de letra principal: sin repetidas, ordenadas, con un nombre válido y sin las de emoji ni
/// las de símbolos sueltos (`Symbols Nerd Font`), que son monoespaciadas pero no se pueden leer.
pub fn parse_mono_families(fc_list: &str) -> Vec<String> {
    let mut families: Vec<String> = fc_list
        .lines()
        .map(str::trim)
        .filter(|name| valid_font(name))
        .filter(|name| {
            let lower = name.to_lowercase();
            !lower.contains("emoji") && !lower.contains("symbols")
        })
        .map(str::to_string)
        .collect();
    families.sort_by_key(|name| name.to_lowercase());
    families.dedup();
    families
}

/// Las familias monoespaciadas instaladas (las ve `fc-list`). Vacío si `fc-list` no está o falla.
pub fn installed_mono_fonts() -> Vec<String> {
    let output =
        std::process::Command::new("fc-list").args(["--format", "%{family[0]}\\n", ":spacing=100"]).output();
    match output {
        Ok(out) if out.status.success() => parse_mono_families(&String::from_utf8_lossy(&out.stdout)),
        _ => Vec::new(),
    }
}

/// Lo que hace falta del sistema para resolver un tema.
#[derive(Debug, Clone)]
pub struct Env {
    /// Carpeta de los temas propios.
    pub themes_dir: PathBuf,
    /// Carpeta donde se guardan las paletas ya generadas.
    pub cache_dir: PathBuf,
    /// El programa que saca los colores de una imagen.
    pub matugen: PathBuf,
    /// El programa que saca un cuadro de un video (para los colores y las miniaturas).
    pub ffmpeg: PathBuf,
}

impl Env {
    /// El del sistema: carpetas de la configuración y el caché del usuario, y `matugen` del `PATH`
    /// (o el que diga `FOO_MATUGEN`).
    pub fn system() -> Env {
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(std::env::temp_dir);
        Env {
            themes_dir: user_dir(),
            cache_dir: cache.join("foo").join("palettes"),
            matugen: std::env::var_os("FOO_MATUGEN").map(PathBuf::from).unwrap_or_else(|| "matugen".into()),
            ffmpeg: std::env::var_os("FOO_FFMPEG").map(PathBuf::from).unwrap_or_else(|| "ffmpeg".into()),
        }
    }

    /// Dónde se guardan los colores dominantes de las imágenes (uno por archivo).
    pub fn tints_dir(&self) -> PathBuf {
        self.cache_dir.with_file_name("tints")
    }

    /// Dónde se guardan los cuadros sacados de los videos.
    pub fn posters_dir(&self) -> PathBuf {
        self.cache_dir.with_file_name("posters")
    }
}

/// Normaliza un color a `#rrggbb` en minúsculas. Acepta `#rgb` y `#rrggbb`.
pub fn parse_color(text: &str) -> Option<String> {
    let hex = text.trim().strip_prefix('#')?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        6 => Some(format!("#{}", hex.to_ascii_lowercase())),
        3 => Some(format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>().to_ascii_lowercase())),
        _ => None,
    }
}

/// ¿Es un nombre de tema válido? (el nombre de un archivo: sin rutas)
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Carpeta de los temas propios.
pub fn user_dir() -> PathBuf {
    crate::path().parent().map(|p| p.join("themes")).unwrap_or_else(|| PathBuf::from("themes"))
}

fn parse(text: &str, origin: &str) -> Result<Theme> {
    let theme: Theme = serde_json::from_str(text).map_err(|e| {
        Error::Invalid(t!("config-theme-file-invalid", origin = origin, reason = e.to_string()))
    })?;
    let mut colors = theme.colors.clone();
    for key in KEYS {
        let raw = theme.colors.get(key).unwrap_or_default();
        let color = parse_color(raw).ok_or_else(|| {
            let value = format!("{raw:?}");
            Error::Invalid(t!("config-theme-file-color-invalid", origin = origin, key = key, value = value))
        })?;
        if let Some(slot) = colors.slot(key) {
            *slot = color;
        }
    }
    // Los roles de M3 son optativos; si están, tienen que ser colores.
    for key in ROLES {
        let raw = theme.colors.get(key).unwrap_or_default();
        if raw.is_empty() {
            continue;
        }
        let color = parse_color(raw).ok_or_else(|| {
            let value = format!("{raw:?}");
            Error::Invalid(t!("config-theme-file-color-invalid", origin = origin, key = key, value = value))
        })?;
        if let Some(slot) = colors.slot(key) {
            *slot = color;
        }
    }
    colors.complete();
    Ok(Theme { colors, ..theme })
}

/// Busca un tema por nombre: primero entre los propios y después entre los de foo.
pub fn load(name: &str) -> Result<Theme> {
    load_in(&user_dir(), name)
}

/// Como [`load`], con la carpeta de temas propios a elección.
pub fn load_in(dir: &Path, name: &str) -> Result<Theme> {
    if !valid_name(name) {
        return Err(Error::Invalid(t!("config-theme-name-rules", value = format!("{name:?}"))));
    }
    let file = dir.join(format!("{name}.json"));
    match fs::read_to_string(&file) {
        Ok(text) => return parse(&text, &file.display().to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    BUILTIN
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(n, text)| parse(text, n))
        .unwrap_or_else(|| Err(Error::Invalid(t!("config-theme-not-found", name = name))))
}

/// Todos los temas: los de foo y los propios, ordenados por nombre.
pub fn list() -> Vec<Info> {
    list_in(&user_dir())
}

/// Como [`list`], con la carpeta de temas propios a elección.
pub fn list_in(dir: &Path) -> Vec<Info> {
    let mut all: Vec<Info> = BUILTIN
        .iter()
        .filter_map(|(name, text)| {
            parse(text, name).ok().map(|t| Info {
                name: name.to_string(),
                description: t.description,
                builtin: true,
                colors: t.colors,
            })
        })
        .collect();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            if path.extension().and_then(|e| e.to_str()) != Some("json") || !valid_name(&name) {
                continue;
            }
            let Ok(theme) = fs::read_to_string(&path).map_err(Error::from).and_then(|t| parse(&t, &name))
            else {
                continue;
            };
            all.retain(|i| i.name != name);
            all.push(Info { name, description: theme.description, builtin: false, colors: theme.colors });
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// El tema que corresponde a la configuración. Nunca falla: si el elegido no se puede usar, cae al
/// de foo y lo dice en `error`.
pub fn resolve(config: &Config) -> Resolved {
    resolve_with(&Env::system(), config)
}

/// El tema que corresponde al modo: con `light`, `<nombre>-light` si existe; con `dark`, el nombre sin
/// `-light` si existe. Con `auto` (o sin variante) queda el nombre elegido.
pub fn named_for_mode(dir: &Path, name: &str, mode: crate::ThemeMode) -> String {
    let candidate = match mode {
        crate::ThemeMode::Light if !name.ends_with("-light") => format!("{name}-light"),
        crate::ThemeMode::Dark => match name.strip_suffix("-light") {
            Some(dark) => dark.to_string(),
            None => return name.to_string(),
        },
        _ => return name.to_string(),
    };
    if load_in(dir, &candidate).is_ok() {
        candidate
    } else {
        name.to_string()
    }
}

/// El mensaje de pánico si el tema compilado no se puede leer: es para quien desarrolla, no se traduce.
const BUILTIN_IS_VALID: &str = "el tema de foo compilado es válido"; // i18n: no

/// Como [`resolve`], con el entorno a elección.
pub fn resolve_with(env: &Env, config: &Config) -> Resolved {
    let dir = env.themes_dir.as_path();
    let mut error = None;
    let mut from_wallpaper = None;
    if config.theme.auto {
        let image = config.wallpaper.image.trim();
        let generated = if image.is_empty() {
            Err(Error::Invalid(t!("config-theme-no-wallpaper")))
        } else {
            from_image(env, Path::new(image), config.theme.mode, &config.theme.scheme)
        };
        match generated {
            Ok(colors) => from_wallpaper = Some((image.to_string(), colors)),
            Err(e) => error = Some(e.to_string()),
        }
    }
    let (name, source, image, base_colors) = match from_wallpaper {
        Some((image, colors)) => ("wallpaper".to_string(), "wallpaper", Some(image), colors),
        None => {
            // El modo también elige entre un tema y su variante clara (`foo` ↔ `foo-light`), si existe.
            let wanted = named_for_mode(dir, &config.theme.name, config.theme.mode);
            let (name, theme) = match load_in(dir, &wanted) {
                Ok(theme) if wanted != config.theme.name => (wanted, theme),
                Ok(theme) => (config.theme.name.clone(), theme),
                Err(e) => {
                    error.get_or_insert_with(|| e.to_string());
                    let fallback = load_in(dir, DEFAULT).unwrap_or_else(|_| {
                        let (_, text) = BUILTIN.iter().find(|(n, _)| *n == DEFAULT).expect(BUILTIN_IS_VALID);
                        parse(text, DEFAULT).expect(BUILTIN_IS_VALID)
                    });
                    (DEFAULT.to_string(), fallback)
                }
            };
            (name, "theme", None, theme.colors)
        }
    };
    let mut colors = base_colors;
    let mut overridden = Vec::new();
    for (key, raw) in config.theme.overrides() {
        if let (Some(color), Some(slot)) = (parse_color(raw), colors.slot(key)) {
            *slot = color;
            overridden.push(key.to_string());
        }
    }
    // Un color pisado cambia los roles de M3 que salen de él: se vuelven a calcular todos.
    if !overridden.is_empty() {
        colors.roles = Roles::default();
    }
    colors.complete();
    let style = config.theme.style.id().to_string();
    Resolved { name, style, source: source.to_string(), image, colors, overridden, error }
}

// ---- colores que salen de una imagen ----

/// Pasa lo que imprime `matugen image --json hex` a los seis colores de foo. `mode` es `dark` o
/// `light`: `matugen` trae los dos y se toma el pedido.
fn parse_matugen(json: &str, mode: &str) -> Result<Colors> {
    let tree: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| Error::Invalid(t!("config-matugen-bad-json", reason = e.to_string())))?;
    let pick = |name: &str| -> Result<String> {
        tree.pointer(&format!("/colors/{name}/{mode}/color"))
            .and_then(|v| v.as_str())
            .and_then(parse_color)
            .ok_or_else(|| Error::Invalid(t!("config-matugen-missing-color", name = name)))
    };
    let mut colors = Colors {
        base: pick("surface")?,
        surface: pick("surface_container_high")?,
        accent: pick("primary")?,
        text: pick("on_surface")?,
        dim: pick("on_surface_variant")?,
        danger: pick("error")?,
        roles: Roles::default(),
    };
    // Los roles de M3 salen tal cual de `matugen`; si falta alguno, se calcula.
    for key in ROLES {
        if let (Ok(color), Some(slot)) = (pick(key), colors.roles.slot(key)) {
            *slot = color;
        }
    }
    colors.complete();
    Ok(colors)
}

/// Un número que identifica la imagen y cómo se pidió, para guardar la paleta (FNV-1a de 64 bits).
/// `v3`: la paleta guardada trae los roles de M3 (con el contenedor terciario).
pub(crate) fn cache_key(image: &Path, size: u64, modified_secs: u64, mode: &str, scheme: &str) -> String {
    let text = format!("v4|{}|{size}|{modified_secs}|{mode}|{scheme}", image.display());
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn run_matugen(env: &Env, image: &Path, mode: &str, scheme: &str) -> Result<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut command = Command::new(&env.matugen);
    command
        .args(["image"])
        .arg(image)
        .args(["--json", "hex", "--dry-run", "-q", "--prefer", "saturation", "-m", mode, "-t"])
        .arg(format!("scheme-{scheme}"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Un programa recién escrito puede dar «text file busy» un instante.
    let mut child = None;
    for attempt in 0..5 {
        match command.spawn() {
            Ok(c) => {
                child = Some(c);
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(Error::Invalid(t!("config-matugen-not-installed")))
            }
            Err(e) if e.raw_os_error() == Some(26) && attempt < 4 => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(Error::Invalid(t!("config-matugen-run-failed", reason = e.to_string()))),
        }
    }
    let mut child = child.ok_or_else(|| Error::Invalid(t!("config-matugen-not-started")))?;
    let (mut stdout, mut stderr) = (child.stdout.take(), child.stderr.take());
    // Se leen en hilos aparte: si no, una salida grande llena el pipe y `matugen` se queda trabado.
    let out = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(s) = stdout.as_mut() {
            let _ = s.read_to_string(&mut text);
        }
        text
    });
    let err = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(s) = stderr.as_mut() {
            let _ = s.read_to_string(&mut text);
        }
        text
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Invalid(t!("config-matugen-timeout", seconds = 20)));
            }
            Err(e) => return Err(Error::Invalid(format!("matugen: {e}"))),
        }
    };
    let (stdout, stderr) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    if !status.success() {
        let reason = match stderr.lines().map(str::trim).find(|l| !l.is_empty()) {
            Some(line) => line.to_string(),
            None => t!("config-matugen-no-details"),
        };
        return Err(Error::Invalid(t!("config-matugen-failed", reason = reason)));
    }
    Ok(stdout)
}

/// Los colores de una imagen. La paleta se guarda en el caché (por imagen, fecha, modo y esquema):
/// cambiar de fondo la genera una vez y volver a uno ya visto es instantáneo.
pub fn from_image(env: &Env, image: &Path, mode: crate::ThemeMode, scheme: &str) -> Result<Colors> {
    let meta = fs::metadata(image).map_err(|e| {
        let (path, reason) = (image.display().to_string(), e.to_string());
        Error::Invalid(t!("config-wallpaper-unreadable", path = path, reason = reason))
    })?;
    if !meta.is_file() {
        return Err(Error::Invalid(t!("config-not-a-file", path = image.display().to_string())));
    }
    let (matugen_mode, key_mode) = match mode {
        crate::ThemeMode::Dark => ("dark", "dark"),
        crate::ThemeMode::Light => ("light", "light"),
        crate::ThemeMode::Auto => ("smart", "smart"),
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let cached =
        env.cache_dir.join(format!("{}.json", cache_key(image, meta.len(), modified, key_mode, scheme)));
    if let Some(colors) =
        fs::read_to_string(&cached).ok().and_then(|t| serde_json::from_str::<Colors>(&t).ok())
    {
        if KEYS.iter().all(|k| colors.get(k).and_then(parse_color).is_some()) {
            return Ok(colors);
        }
    }
    // De un video se toma un cuadro (matugen lee imágenes).
    let source = match crate::wallpaper::kind_of(image) {
        Some(crate::wallpaper::Kind::Video) => crate::wallpaper::poster(env, image)?,
        _ => image.to_path_buf(),
    };
    let json = run_matugen(env, &source, matugen_mode, scheme)?;
    // En `smart` matugen elige el modo y lo dice en `is_dark_mode`.
    let chosen = match mode {
        crate::ThemeMode::Auto => {
            let dark = serde_json::from_str::<serde_json::Value>(&json)
                .ok()
                .and_then(|v| v.get("is_dark_mode").and_then(|d| d.as_bool()))
                .unwrap_or(true);
            if dark {
                "dark"
            } else {
                "light"
            }
        }
        _ => matugen_mode,
    };
    let colors = parse_matugen(&json, chosen)?;
    // Guardar es una comodidad: si no se puede, no es un error.
    if fs::create_dir_all(&env.cache_dir).is_ok() {
        if let Ok(text) = serde_json::to_string(&colors) {
            let tmp = cached.with_extension("tmp");
            if fs::write(&tmp, text).is_ok() {
                let _ = fs::rename(&tmp, &cached);
            }
        }
    }
    Ok(colors)
}

/// Contraste entre dos colores `#rrggbb` (de 1 a 21, como WCAG).
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (luminance(a)?, luminance(b)?);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los tests que escriben un programa de mentira y lo ejecutan no pueden correr a la vez: si
    /// otro hilo hace `fork` mientras se escribe el script, el `exec` falla con «Text file busy».
    fn script_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn colors_are_normalized() {
        assert_eq!(parse_color("#8DE4F5").as_deref(), Some("#8de4f5"));
        assert_eq!(parse_color(" #fa0 ").as_deref(), Some("#ffaa00"));
        for bad in ["", "8de4f5", "#12345", "#1234567", "#gggggg", "red", "#"] {
            assert_eq!(parse_color(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn font_names_are_plain_family_names() {
        for ok in [
            "Adwaita Mono",
            "JetBrains Mono",
            "Iosevka Nerd Font",
            "Noto Sans CJK JP",
            "DejaVu Sans Mono",
            "Fira Code",
        ] {
            assert!(valid_font(ok), "{ok}");
        }
        for bad in ["", "   ", "a;b", "a\nb", "a{b}", "a\"b", &"x".repeat(65)] {
            assert!(!valid_font(bad), "{bad:?}");
        }
    }

    #[test]
    fn the_monospace_font_may_be_empty_but_never_odd() {
        assert!(valid_mono_font(""), "vacío es no opinar");
        assert!(valid_mono_font("JetBrains Mono") && valid_mono_font("FiraCode Nerd Font Mono"));
        for bad in ["   ", "a;b", "a\"b", "a\\b", "x\ny", &"x".repeat(65)] {
            assert!(!valid_mono_font(bad), "{bad:?}");
        }
    }

    #[test]
    fn the_installed_monospace_list_is_clean_sorted_and_without_emoji_or_symbols() {
        let raw =
            "Noto Color Emoji\nJetBrains Mono\nadwaita Mono\nSymbols Nerd Font Mono\n\nJetBrains Mono\n\
                   FreeMono\nnombre;raro\n  Hack  \n";
        assert_eq!(parse_mono_families(raw), ["adwaita Mono", "FreeMono", "Hack", "JetBrains Mono"]);
        assert!(parse_mono_families("").is_empty());
    }

    #[test]
    fn theme_names_cannot_be_paths() {
        assert!(valid_name("rose-pine") && valid_name("mi_tema2"));
        for bad in ["", "../x", "a/b", "Nord", "a b", &"a".repeat(33)] {
            assert!(!valid_name(bad), "{bad:?}");
        }
        assert!(load("../config").is_err());
    }

    #[test]
    fn every_builtin_theme_is_valid_and_readable() {
        for (name, text) in BUILTIN {
            let theme = parse(text, name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!theme.description.is_empty(), "{name}: sin descripción");
            let c = &theme.colors;
            // El texto se lee sobre el fondo y sobre las superficies; lo apagado se distingue; el
            // acento se ve sobre el fondo y el fondo se lee encima del acento (pastillas rellenas).
            for (what, a, b, min) in [
                ("text/base", &c.text, &c.base, 7.0),
                ("text/surface", &c.text, &c.surface, 4.5),
                ("dim/base", &c.dim, &c.base, 3.0),
                ("accent/base", &c.accent, &c.base, 4.5),
                ("danger/base", &c.danger, &c.base, 3.0),
            ] {
                let ratio = contrast(a, b).unwrap();
                assert!(ratio >= min, "{name}: {what} tiene contraste {ratio:.2} (mínimo {min})");
            }
        }
        assert!(BUILTIN.iter().any(|(n, _)| *n == DEFAULT));
        let names: Vec<&str> = BUILTIN.iter().map(|(n, _)| *n).collect();
        let mut sorted = names.clone();
        sorted.dedup();
        assert_eq!(names.len(), sorted.len(), "nombres repetidos");
    }

    #[test]
    fn contrast_matches_wcag_extremes() {
        assert!((contrast("#000000", "#ffffff").unwrap() - 21.0).abs() < 1e-9);
        assert!((contrast("#777777", "#777777").unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(contrast("rojo", "#ffffff"), None);
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-theme-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    const MINE: &str = r##"{"description":"mío","colors":{"base":"#101010","surface":"#202020","accent":"#ff8800","text":"#eeeeee","dim":"#888888","danger":"#ff0000"}}"##;

    #[test]
    fn user_themes_are_listed_and_replace_builtin_ones_with_the_same_name() {
        let dir = temp_dir("list");
        fs::write(dir.join("mio.json"), MINE).unwrap();
        fs::write(dir.join("nord.json"), MINE).unwrap(); // reemplaza al de foo
        fs::write(dir.join("roto.json"), "no es json").unwrap(); // se saltea
        fs::write(dir.join("Mayus.json"), MINE).unwrap(); // nombre inválido: se saltea
        fs::write(dir.join("notas.txt"), MINE).unwrap(); // no es .json
        let all = list_in(&dir);
        let names: Vec<&str> = all.iter().map(|i| i.name.as_str()).collect();
        assert!(names.contains(&"mio") && names.contains(&"foo") && names.contains(&"gruvbox"));
        assert!(!names.contains(&"roto") && !names.contains(&"Mayus") && !names.contains(&"notas"));
        assert_eq!(names.iter().filter(|n| **n == "nord").count(), 1, "sin repetidos");
        assert!(!all.iter().find(|i| i.name == "nord").unwrap().builtin, "ganó el propio");
        assert!(all.iter().find(|i| i.name == "foo").unwrap().builtin);
        assert!(names.windows(2).all(|w| w[0] < w[1]), "ordenados: {names:?}");
        assert_eq!(
            all.iter().find(|i| i.name == "nord").unwrap().colors.accent,
            "#ff8800",
            "la muestra es la del propio"
        );
        assert_eq!(all.iter().find(|i| i.name == "foo").unwrap().colors.accent, "#d0bcff");
        assert_eq!(load_in(&dir, "nord").unwrap().colors.accent, "#ff8800");
        assert_eq!(load_in(&dir, "gruvbox").unwrap().colors.accent, "#fabd2f");
        assert!(load_in(&dir, "roto").is_err());
        assert!(load_in(&dir, "no-existe").unwrap_err().to_string().contains("foo theme list"));
    }

    #[test]
    fn resolve_applies_overrides_and_falls_back_to_foo_with_the_reason() {
        let _lock = script_lock();
        let dir = temp_dir("resolve");
        let mut config = Config::default();
        let plain = resolve_with(&test_env(&dir), &config);
        assert_eq!((plain.name.as_str(), plain.colors.accent.as_str()), ("foo-green", "#9cd67d"));
        assert!(plain.overridden.is_empty() && plain.error.is_none());

        config.theme.name = "nord".into();
        config.theme.accent = "#FA0".into();
        let nord = resolve_with(&test_env(&dir), &config);
        assert_eq!(nord.name, "nord");
        assert_eq!(nord.colors.accent, "#ffaa00", "el color suelto pisa y se normaliza");
        assert_eq!(nord.colors.base, "#2e3440", "lo demás es del tema");
        assert_eq!(nord.overridden, ["accent"]);

        config.theme.name = "no-existe".into();
        let missing = resolve_with(&test_env(&dir), &config);
        assert_eq!(missing.name, "foo-green", "cae al tema por defecto");
        assert!(missing.error.unwrap().contains("no-existe"));
        assert_eq!(missing.colors.accent, "#ffaa00", "los colores sueltos siguen valiendo");
    }

    // ---- colores desde una imagen ----

    /// Lo que imprime `matugen` (recortado a lo que foo lee), con valores de modo oscuro y claro.
    const MATUGEN_JSON: &str = r##"{"is_dark_mode":true,"mode":"dark","colors":{
        "surface":{"dark":{"color":"#121318"},"light":{"color":"#faf8ff"}},
        "surface_container_high":{"dark":{"color":"#292a2f"},"light":{"color":"#e8e7ee"}},
        "primary":{"dark":{"color":"#b1c5ff"},"light":{"color":"#445e91"}},
        "on_surface":{"dark":{"color":"#e2e2e9"},"light":{"color":"#1a1b20"}},
        "on_surface_variant":{"dark":{"color":"#c5c6d0"},"light":{"color":"#44474f"}},
        "error":{"dark":{"color":"#ffb4ab"},"light":{"color":"#ba1a1a"}}}}"##;

    /// Un `matugen` de mentira: un script que anota cada llamada y responde `body`.
    fn fake_matugen(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("matugen");
        fs::write(&path, format!("#!/bin/sh\necho \"$@\" >> \"{}/calls\"\n{body}\n", dir.display())).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn calls(dir: &Path) -> Vec<String> {
        fs::read_to_string(dir.join("calls")).unwrap_or_default().lines().map(str::to_string).collect()
    }

    fn test_env(dir: &Path) -> Env {
        Env {
            themes_dir: dir.to_path_buf(),
            cache_dir: dir.join("cache"),
            matugen: dir.join("matugen"),
            ffmpeg: dir.join("ffmpeg"),
        }
    }

    fn with_image(dir: &Path) -> PathBuf {
        let image = dir.join("fondo.png");
        fs::write(&image, b"no es una imagen de verdad: el matugen de mentira no la mira").unwrap();
        image
    }

    #[test]
    fn material_colors_map_to_the_six_of_foo() {
        let dark = parse_matugen(MATUGEN_JSON, "dark").unwrap();
        assert_eq!(
            (dark.base.as_str(), dark.surface.as_str(), dark.accent.as_str()),
            ("#121318", "#292a2f", "#b1c5ff")
        );
        assert_eq!(
            (dark.text.as_str(), dark.dim.as_str(), dark.danger.as_str()),
            ("#e2e2e9", "#c5c6d0", "#ffb4ab")
        );
        let light = parse_matugen(MATUGEN_JSON, "light").unwrap();
        assert_eq!((light.base.as_str(), light.accent.as_str()), ("#faf8ff", "#445e91"));
        for (what, colors) in [("dark", &dark), ("light", &light)] {
            assert!(contrast(&colors.text, &colors.base).unwrap() >= 7.0, "{what}");
            assert!(contrast(&colors.accent, &colors.base).unwrap() >= 4.5, "{what}");
        }
        for bad in ["", "no es json", "{}", r#"{"colors":{"surface":{"dark":{"color":"rojo"}}}}"#] {
            assert!(parse_matugen(bad, "dark").is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_palette_is_generated_once_and_then_read_from_the_cache() {
        let _lock = script_lock();
        let dir = temp_dir("matugen-cache");
        let body = format!("cat <<'JSON'\n{MATUGEN_JSON}\nJSON");
        fake_matugen(&dir, &body);
        let (env, image) = (test_env(&dir), with_image(&dir));
        let first = from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap();
        assert_eq!(first.accent, "#b1c5ff");
        let second = from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap();
        assert_eq!(first, second);
        assert_eq!(calls(&dir).len(), 1, "la segunda vez salió del caché: {:?}", calls(&dir));
        // Los argumentos que se le pasan a matugen.
        let call = &calls(&dir)[0];
        for piece in [
            "image",
            "fondo.png",
            "--json hex",
            "--dry-run",
            "-m dark",
            "-t scheme-tonal-spot",
            "--prefer saturation",
        ] {
            assert!(call.contains(piece), "{piece} en {call}");
        }
        // Otro modo o esquema es otra paleta; otra fecha de la imagen también.
        from_image(&env, &image, crate::ThemeMode::Light, "tonal-spot").unwrap();
        assert!(calls(&dir)[1].contains("-m light"));
        from_image(&env, &image, crate::ThemeMode::Dark, "vibrant").unwrap();
        assert!(calls(&dir)[2].contains("scheme-vibrant"));
        assert_eq!(calls(&dir).len(), 3);
        fs::write(&image, b"otra imagen, con otro tamanio").unwrap();
        from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap();
        assert_eq!(calls(&dir).len(), 4, "la imagen cambió");
        // Una paleta guardada que se rompió se vuelve a generar.
        for entry in fs::read_dir(dir.join("cache")).unwrap().flatten() {
            fs::write(entry.path(), "basura").unwrap();
        }
        from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap();
        assert_eq!(calls(&dir).len(), 5);
    }

    /// Un `ffmpeg` de mentira: anota cada llamada y escribe un archivo en el último argumento.
    fn fake_ffmpeg(dir: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("ffmpeg");
        fs::write(
            &path,
            format!(
                "#!/bin/sh\necho \"$@\" >> \"{}/ffmpeg-calls\"\nfor last; do :; done\n{body}\n",
                dir.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn ffmpeg_calls(dir: &Path) -> Vec<String> {
        fs::read_to_string(dir.join("ffmpeg-calls")).unwrap_or_default().lines().map(str::to_string).collect()
    }

    #[test]
    fn the_tint_of_an_image_comes_from_its_average_color_and_is_cached() {
        let _lock = script_lock();
        let dir = temp_dir("tint");
        let env = test_env(&dir);
        let image = dir.join("a.png");
        fs::write(&image, b"png").unwrap();
        // Sin ffmpeg: no hay color (y no es un error: el visor solo no muestra ese filtro).
        assert_eq!(crate::wallpaper::tint(&env, &image), None);
        // Un promedio rojo (200, 30, 30).
        fake_ffmpeg(&dir, "printf '\\310\\036\\036'");
        assert_eq!(crate::wallpaper::tint(&env, &image), Some("red"));
        assert!(ffmpeg_calls(&dir)[0].contains("scale=1:1"));
        let calls = ffmpeg_calls(&dir).len();
        assert_eq!(crate::wallpaper::tint(&env, &image), Some("red"));
        assert_eq!(ffmpeg_calls(&dir).len(), calls, "la segunda vez salió del caché");
        // Una salida que no son tres bytes no cuenta y no se guarda.
        let other = dir.join("b.png");
        fs::write(&other, b"png").unwrap();
        fake_ffmpeg(&dir, "printf 'x'");
        assert_eq!(crate::wallpaper::tint(&env, &other), None);
        fake_ffmpeg(&dir, "printf '\\040\\040\\040'");
        assert_eq!(crate::wallpaper::tint(&env, &other), Some("dark"), "se volvió a intentar");
    }

    #[test]
    fn a_video_gives_a_cached_poster_and_its_colors() {
        foo_i18n::set_language("es");
        let _lock = script_lock();
        let dir = temp_dir("video");
        let env = test_env(&dir);
        let video = dir.join("fondo.mp4");
        fs::write(&video, b"no es un video de verdad").unwrap();
        // Sin ffmpeg: un error que dice cómo conseguirlo.
        let missing = crate::wallpaper::poster(&env, &video).unwrap_err().to_string();
        assert!(missing.contains("falta `ffmpeg`") && missing.contains("pacman -S ffmpeg"), "{missing}");
        // Con ffmpeg: saca el cuadro una vez y después sale del caché.
        fake_ffmpeg(&dir, "echo png > \"$last\"");
        let poster = crate::wallpaper::poster(&env, &video).unwrap();
        assert!(poster.starts_with(env.posters_dir()) && poster.extension().unwrap() == "png");
        assert_eq!(ffmpeg_calls(&dir).len(), 1);
        assert!(ffmpeg_calls(&dir)[0].contains("-ss 1") && ffmpeg_calls(&dir)[0].contains("scale=640:-2"));
        assert_eq!(crate::wallpaper::poster(&env, &video).unwrap(), poster);
        assert_eq!(ffmpeg_calls(&dir).len(), 1, "la segunda vez salió del caché");
        // Si el video cambia (otro tamaño), es otro cuadro.
        fs::write(&video, b"otro video, mas largo que el anterior").unwrap();
        assert_ne!(crate::wallpaper::poster(&env, &video).unwrap(), poster);

        // Los colores de un video salen de su cuadro: matugen recibe el PNG, no el video.
        fake_matugen(&dir, &format!("cat <<'JSON'\n{MATUGEN_JSON}\nJSON"));
        let colors = from_image(&env, &video, crate::ThemeMode::Dark, "tonal-spot").unwrap();
        assert_eq!(colors.accent, "#b1c5ff");
        let call = calls(&dir).pop().unwrap();
        assert!(call.contains("posters") && call.contains(".png") && !call.contains("fondo.mp4"), "{call}");
    }

    #[test]
    fn a_broken_ffmpeg_is_a_clear_error_and_leaves_no_poster() {
        foo_i18n::set_language("es");
        let _lock = script_lock();
        let dir = temp_dir("video-broken");
        let env = test_env(&dir);
        let video = dir.join("roto.webm");
        fs::write(&video, b"x").unwrap();
        // Falla siempre (sale con error y no escribe nada): se intenta con y sin `-ss` y se rinde.
        fake_ffmpeg(&dir, "exit 1");
        let err = crate::wallpaper::poster(&env, &video).unwrap_err().to_string();
        assert!(err.contains("no pudo sacar un cuadro"), "{err}");
        assert_eq!(ffmpeg_calls(&dir).len(), 2, "con un segundo adentro y sin saltar");
        // El video no existe.
        assert!(crate::wallpaper::poster(&env, &dir.join("no-esta.mp4")).is_err());
        // Si el primer intento falla (video corto) y el segundo sirve, se usa ese.
        fake_ffmpeg(&dir, "case \"$*\" in *-ss*) exit 1;; esac; echo png > \"$last\"");
        fs::remove_file(dir.join("ffmpeg-calls")).unwrap();
        assert!(crate::wallpaper::poster(&env, &video).is_ok());
        assert_eq!(ffmpeg_calls(&dir).len(), 2);
    }

    #[test]
    fn auto_mode_uses_what_matugen_chose() {
        let _lock = script_lock();
        let dir = temp_dir("matugen-smart");
        let light = MATUGEN_JSON.replace("\"is_dark_mode\":true", "\"is_dark_mode\":false");
        fake_matugen(&dir, &format!("cat <<'JSON'\n{light}\nJSON"));
        let colors =
            from_image(&test_env(&dir), &with_image(&dir), crate::ThemeMode::Auto, "tonal-spot").unwrap();
        assert_eq!(colors.base, "#faf8ff", "la imagen es clara: salió el modo claro");
        assert!(calls(&dir)[0].contains("-m smart"));
    }

    #[test]
    fn matugen_problems_are_clear_errors() {
        foo_i18n::set_language("es");
        let _lock = script_lock();
        let dir = temp_dir("matugen-errors");
        let (env, image) = (test_env(&dir), with_image(&dir));
        // No está instalado.
        let missing = from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap_err().to_string();
        assert!(missing.contains("falta `matugen`") && missing.contains("pacman -S matugen"), "{missing}");
        // Falla.
        fake_matugen(&dir, "echo 'Failed to get source color.' >&2\nexit 1");
        let failed = from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").unwrap_err().to_string();
        assert!(failed.contains("Failed to get source color"), "{failed}");
        // Contesta cualquier cosa.
        fake_matugen(&dir, "echo no-es-json");
        assert!(from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").is_err());
        // La imagen no existe o es una carpeta.
        let gone = from_image(&env, &dir.join("no.png"), crate::ThemeMode::Dark, "tonal-spot")
            .unwrap_err()
            .to_string();
        assert!(gone.contains("no pude leer el fondo"), "{gone}");
        assert!(from_image(&env, &dir, crate::ThemeMode::Dark, "tonal-spot").is_err());
        // Una salida enorme no lo traba.
        fake_matugen(&dir, "head -c 3000000 /dev/zero | tr '\\0' ' '\ncat <<'JSON'\n{}\nJSON");
        assert!(from_image(&env, &image, crate::ThemeMode::Dark, "tonal-spot").is_err());
    }

    #[test]
    fn auto_theme_comes_from_the_wallpaper_and_falls_back_with_the_reason() {
        foo_i18n::set_language("es");
        let _lock = script_lock();
        let dir = temp_dir("auto-resolve");
        fake_matugen(&dir, &format!("cat <<'JSON'\n{MATUGEN_JSON}\nJSON"));
        let env = test_env(&dir);
        let mut config = Config::default();
        config.theme.auto = true;
        config.theme.name = "nord".into();
        config.wallpaper.image = with_image(&dir).display().to_string();

        let auto = resolve_with(&env, &config);
        assert_eq!((auto.name.as_str(), auto.source.as_str()), ("wallpaper", "wallpaper"));
        assert_eq!(auto.image.as_deref(), Some(config.wallpaper.image.as_str()));
        assert_eq!(auto.colors.accent, "#b1c5ff");
        assert!(auto.error.is_none());
        // Los colores sueltos siguen pisando.
        config.theme.accent = "#ff0000".into();
        let pisado = resolve_with(&env, &config);
        assert_eq!((pisado.colors.accent.as_str(), pisado.colors.base.as_str()), ("#ff0000", "#121318"));
        assert_eq!(pisado.overridden, ["accent"]);
        config.theme.accent.clear();

        // Sin fondo elegido: se usa el tema con nombre y se dice por qué.
        config.wallpaper.image.clear();
        let none = resolve_with(&env, &config);
        assert_eq!((none.name.as_str(), none.source.as_str()), ("nord", "theme"));
        assert!(none.error.unwrap().contains("foo wallpaper set"));
        // El fondo desapareció.
        config.wallpaper.image = dir.join("borrado.png").display().to_string();
        let gone = resolve_with(&env, &config);
        assert_eq!(gone.name, "nord");
        assert!(gone.error.unwrap().contains("no pude leer el fondo"));
        // Auto apagado: ni se mira la imagen.
        config.theme.auto = false;
        config.wallpaper.image = with_image(&dir).display().to_string();
        let calls_before = calls(&dir).len();
        let off = resolve_with(&env, &config);
        assert_eq!(off.source, "theme");
        assert_eq!(calls(&dir).len(), calls_before);
    }

    #[test]
    fn broken_theme_files_are_rejected_with_a_clear_message() {
        foo_i18n::set_language("es");
        for (text, expect) in [
            ("no es json", "tema t"),
            (r##"{"colors":{"base":"#000000"}}"##, "tema t"),
            (
                r##"{"colors":{"base":"negro","surface":"#000","accent":"#000","text":"#000","dim":"#000","danger":"#000"}}"##,
                "base tiene que ser un color",
            ),
            (
                r##"{"colors":{"base":"#000","surface":"#000","accent":"#000","text":"#000","dim":"#000","danger":"#000"},"extra":1}"##,
                "tema t",
            ),
        ] {
            let err = parse(text, "t").unwrap_err().to_string();
            assert!(err.contains(expect), "{err}");
        }
        // Los atajos #rgb se expanden.
        let ok = parse(
            r##"{"colors":{"base":"#000","surface":"#111","accent":"#fa0","text":"#fff","dim":"#888","danger":"#f00"}}"##,
            "t",
        )
        .unwrap();
        assert_eq!(ok.colors.accent, "#ffaa00");
    }

    fn all_roles_are_colors(colors: &Colors, what: &str) {
        for key in KEYS.iter().chain(ROLES.iter()) {
            let value = colors.get(key).unwrap_or_default();
            assert!(parse_color(value).is_some(), "{what}: {key} = {value:?}");
        }
    }

    #[test]
    fn every_theme_has_all_material_3_roles() {
        for (name, text) in BUILTIN {
            all_roles_are_colors(&parse(text, name).unwrap().colors, name);
        }
        // El de foo y los de los ajustes de color del diseño traen sus roles exactos (no calculados).
        let foo = load_in(Path::new("/nonexistent"), "foo").unwrap().colors;
        assert_eq!(foo.roles.primary_container, "#4f378b");
        assert_eq!(foo.roles.surface_container, "#211f26");
        assert_eq!(foo.roles.tertiary_container, "#633b48");
        let green = load_in(Path::new("/nonexistent"), "foo-green").unwrap().colors;
        assert_eq!(green.roles.primary_container, "#235107");
        assert_eq!(foo.roles.inverse_on_surface, "#322f35");
        assert_eq!(foo.roles.secondary, "#ccc2dc");
        let dir = Path::new("/nonexistent");
        // El modo elige la variante clara si existe, y vuelve a la oscura.
        assert_eq!(named_for_mode(dir, "foo-blue", crate::ThemeMode::Light), "foo-blue-light");
        assert_eq!(named_for_mode(dir, "foo-blue-light", crate::ThemeMode::Dark), "foo-blue");
        assert_eq!(named_for_mode(dir, "nord", crate::ThemeMode::Light), "nord");
        assert_eq!(named_for_mode(dir, "foo", crate::ThemeMode::Auto), "foo");
        // Un tema sin roles los recibe calculados, con contraste para leer.
        let nord = load_in(Path::new("/nonexistent"), "nord").unwrap().colors;
        assert!(contrast(&nord.roles.on_primary, &nord.accent).unwrap() >= 4.5);
        assert!(contrast(&nord.roles.on_error, &nord.danger).unwrap() >= 4.5);
        // Un rol que no es un color es un error, como los seis.
        let bad = r##"{"colors":{"base":"#000","surface":"#111","accent":"#fa0","text":"#fff","dim":"#888","danger":"#f00","outline":"gris"}}"##;
        assert!(parse(bad, "t").unwrap_err().to_string().contains("outline"));
    }

    #[test]
    fn overriding_a_color_recomputes_the_roles() {
        let _lock = script_lock();
        let dir = temp_dir("roles");
        let mut config = Config::default();
        config.theme.accent = "#ff8800".into();
        let resolved = resolve_with(&test_env(&dir), &config);
        all_roles_are_colors(&resolved.colors, "pisado");
        assert_ne!(resolved.colors.roles.primary_container, "#235107", "ya no es el verde del tema");
        assert_eq!(resolved.colors.roles.primary_container, mix(&resolved.colors.base, "#ff8800", 0.35));
    }

    #[test]
    fn matugen_roles_are_taken_as_they_come() {
        let mut tree = serde_json::json!({ "colors": {} });
        for (i, key) in
            ["surface", "surface_container_high", "primary", "on_surface", "on_surface_variant", "error"]
                .iter()
                .chain(ROLES.iter())
                .enumerate()
        {
            tree["colors"][key] = serde_json::json!({ "dark": { "color": format!("#0000{i:02x}") } });
        }
        let colors = parse_matugen(&tree.to_string(), "dark").unwrap();
        assert_eq!(colors.accent, "#000002");
        assert_eq!(colors.roles.surface_container_lowest, "#000006");
        assert_eq!(colors.roles.on_error_container, "#000013");
        // El JSON lleva los roles al lado de los seis colores (lo que lee la UI).
        let json = serde_json::to_value(&colors).unwrap();
        assert_eq!(json["primary_container"], "#00000d");
        assert_eq!(json["accent"], "#000002");
    }
}
