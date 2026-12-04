//! Luces RGB: qué componentes de la máquina las tienen y cómo cambiarlas.
//!
//! Se detectan por tres lados:
//! - **OpenRGB** (`openrgb --list-detailed`, 1.0 o más nuevo): reconoce y controla cientos de controladoras (placas
//!   madre, RAM, placas de video, ventiladores y AIO, tiras, teclados, mouses). Es el que cambia los
//!   colores. Si hay un servidor de OpenRGB corriendo, el CLI le habla a él y contesta enseguida; si no,
//!   revisa todo el hardware en cada llamada (unos segundos, más si recorre el bus I2C).
//! - **USB** (`/sys/bus/usb/devices`): fabricantes de RGB conocidos ([`MAKERS`]). No controla nada:
//!   sirve para mostrar lo que hay aunque falte OpenRGB o aunque OpenRGB no lo reconozca.
//! - **El kernel** (`/sys/class/leds`, LEDs multicolor): el teclado de muchas notebooks. Se controla
//!   escribiendo en sysfs, si hay permiso.
//!
//! Lo que se cambia se guarda ([`Saved`], `rgb.json` junto a la configuración) y `food` lo vuelve a
//! aplicar al arrancar: muchas controladoras olvidan los colores al apagarse.
//! Decisiones: docs/adr/0040-rgb-lighting.md.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::exec::{run_checked, ExecError};
use crate::{Error, Result};

/// Sin servidor, OpenRGB revisa cada bus (USB, HID, I2C) antes de contestar: listar o cambiar puede
/// tardar.
const TIMEOUT: Duration = Duration::from_secs(60);

/// El archivo de lo guardado, en la carpeta de la configuración de foo.
pub const SAVED_FILE: &str = "rgb.json";

/// El puerto del servidor de OpenRGB (`openrgb --server`). Con el servidor corriendo, el CLI de OpenRGB
/// le habla a él y contesta enseguida (0,04 s en la máquina de desarrollo, contra 25 s sin servidor).
pub const SERVER_PORT: u16 = 6742;

/// Los argumentos con los que `food` deja corriendo el servidor: sin GUI y sin conectarse a otro.
pub const SERVER_ARGS: [&str; 2] = ["--server", "--noautoconnect"];

/// Si hay un servidor de OpenRGB escuchando en esta máquina.
pub fn server_listening() -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], SERVER_PORT));
    TcpStream::connect_timeout(&address, Duration::from_millis(300)).is_ok()
}

/// Los tipos de componente que se informan (`kind`): los de OpenRGB, en kebab-case. Cualquier otro
/// queda como `other`.
pub const KINDS: [&str; 19] = [
    "motherboard",
    "dram",
    "gpu",
    "cooler",
    "led-strip",
    "keyboard",
    "keypad",
    "mouse",
    "mouse-mat",
    "headset",
    "headset-stand",
    "gamepad",
    "light",
    "speaker",
    "case",
    "storage",
    "microphone",
    "accessory",
    "other",
];

/// De dónde salió un componente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Openrgb,
    Usb,
    Kernel,
}

/// Por qué un componente detectado no se puede controlar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Blocked {
    /// No está instalado OpenRGB.
    BackendMissing,
    /// OpenRGB está pero no lo lista: no lo reconoce, o no tiene permiso (sus reglas de udev se
    /// aplican después de reiniciar).
    NotListed,
}

/// Un modo de luz de un componente (`Static`, `Breathing`, `Rainbow`…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mode {
    pub name: String,
    /// Si el modo usa los colores que se eligen (estático, respiración…) o pone los suyos (arcoíris,
    /// apagado). Lo deduce el nombre: el CLI de OpenRGB no lo dice.
    pub colors: bool,
}

/// Un componente con luces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// Lo que se pasa a `foo rgb set`: `openrgb:<nombre>`, `kernel:<led>` o `usb:<vid>:<pid>`. Dos
    /// componentes de OpenRGB con el mismo nombre quedan `openrgb:<nombre> #2`, `#3`…
    pub id: String,
    pub name: String,
    /// Uno de [`KINDS`].
    pub kind: String,
    pub source: Source,
    pub controllable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<Blocked>,
    /// El número en `openrgb --list-detailed` (cambia si cambia el hardware).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub modes: Vec<Mode>,
    #[serde(default)]
    pub active_mode: Option<String>,
    #[serde(default)]
    pub zones: Vec<String>,
    #[serde(default)]
    pub leds: usize,
    /// El color de ahora (`RRGGBB`), si se puede leer: solo los del kernel (el CLI de OpenRGB no lo da).
    #[serde(default)]
    pub color: Option<String>,
    /// El brillo de ahora, de 0 a 100, si se puede leer (los del kernel).
    #[serde(default)]
    pub brightness: Option<u32>,
}

/// Con qué se controlan las luces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backend {
    /// El programa: `openrgb` o `$FOO_OPENRGB`.
    pub program: String,
    pub installed: bool,
    /// Por qué falló la lista de OpenRGB, si falló.
    #[serde(default)]
    pub error: Option<String>,
    /// Si hay buses I2C a la vista (`/dev/i2c-*`): sin el módulo `i2c-dev`, OpenRGB no ve la RAM ni
    /// muchas placas madre y de video.
    pub i2c: bool,
}

/// Todo lo detectado: primero lo que se controla con OpenRGB, después el kernel y al final lo que
/// solo se vio por USB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub backend: Backend,
    pub devices: Vec<Device>,
}

/// Dónde mirar: el sistema de verdad o, en las pruebas, carpetas y programas de mentira.
#[derive(Debug, Clone)]
pub struct Env {
    pub program: String,
    pub path: Option<OsString>,
    /// `/sys`.
    pub sys: PathBuf,
    /// `/dev`.
    pub dev: PathBuf,
}

impl Env {
    pub fn system() -> Self {
        Self {
            program: std::env::var("FOO_OPENRGB")
                .ok()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "openrgb".into()),
            path: std::env::var_os("PATH"),
            sys: PathBuf::from("/sys"),
            dev: PathBuf::from("/dev"),
        }
    }

    fn leds(&self) -> PathBuf {
        self.sys.join("class/leds")
    }

    /// Si OpenRGB está instalado (sin correrlo).
    pub fn openrgb_installed(&self) -> bool {
        installed(&self.program, self.path.as_deref())
    }
}

/// Un fabricante de RGB que se reconoce por USB.
struct Maker {
    vendor: u16,
    name: &'static str,
    /// El tipo, si el fabricante hace una sola cosa; si no, sale del nombre del producto.
    kind: Option<&'static str>,
    /// Si el fabricante hace también cosas sin luces: alguna de estas palabras tiene que estar en el
    /// nombre del producto (en minúsculas).
    needs: &'static [&'static str],
    /// Si el número de fabricante lo comparten otros: solo estos productos.
    products: &'static [u16],
}

const fn maker(vendor: u16, name: &'static str) -> Maker {
    Maker { vendor, name, kind: None, needs: &[], products: &[] }
}

/// Los fabricantes de RGB conocidos por USB.
const MAKERS: &[Maker] = &[
    Maker { kind: Some("motherboard"), ..maker(0x26ce, "ASRock") },
    maker(0x1b1c, "Corsair"),
    maker(0x1532, "Razer"),
    maker(0x1038, "SteelSeries"),
    Maker { needs: &["hyperx"], ..maker(0x0951, "HyperX") },
    Maker { needs: &["hyperx"], ..maker(0x03f0, "HyperX") },
    maker(0x1e7d, "Roccat"),
    maker(0x2516, "Cooler Master"),
    maker(0x1e71, "NZXT"),
    // RGB Fusion 2 de Gigabyte: controladoras de ITE, que también hace otras cosas.
    Maker { kind: Some("motherboard"), products: &[0x5702, 0x5711, 0x8297], ..maker(0x048d, "Gigabyte") },
    maker(0x1462, "MSI"),
    Maker { needs: &["aura", "rog", "tuf"], ..maker(0x0b05, "ASUS") },
    Maker { needs: &["gaming", "lightspeed", "rgb"], ..maker(0x046d, "Logitech") },
    Maker { kind: Some("keyboard"), ..maker(0x3434, "Keychron") },
    Maker { needs: &["lian", "uni"], ..maker(0x0cf2, "Lian Li") },
    maker(0x264a, "Thermaltake"),
    Maker { kind: Some("keyboard"), ..maker(0x31e3, "Wooting") },
    maker(0x3842, "EVGA"),
];

/// Detecta todo. Nunca falla: lo que no responde no aparece (y si es OpenRGB, `backend.error` dice por qué).
pub fn detect() -> Report {
    detect_in(&Env::system())
}

pub fn detect_in(env: &Env) -> Report {
    let mut backend = Backend {
        program: env.program.clone(),
        installed: installed(&env.program, env.path.as_deref()),
        error: None,
        i2c: fs::read_dir(&env.dev)
            .map(|dir| dir.flatten().any(|e| e.file_name().to_string_lossy().starts_with("i2c-")))
            .unwrap_or(false),
    };
    let mut devices = Vec::new();
    if backend.installed {
        match run_checked(&env.program, &["--list-detailed"], TIMEOUT) {
            Ok(text) => devices = parse_list(&text),
            Err(ExecError::Missing) => backend.installed = false,
            Err(e) => backend.error = Some(tool_error(e).to_string()),
        }
    }
    devices.extend(scan_leds(&env.leds()));
    let listed = devices.clone();
    for (mut device, maker) in scan_usb(&env.sys.join("bus/usb/devices")) {
        // Si OpenRGB ya muestra algo de ese fabricante, es (casi seguro) este mismo.
        let maker = maker.to_lowercase();
        if listed.iter().any(|d| d.source == Source::Openrgb && d.name.to_lowercase().contains(&maker)) {
            continue;
        }
        device.blocked = Some(if backend.installed { Blocked::NotListed } else { Blocked::BackendMissing });
        devices.push(device);
    }
    Report { backend, devices }
}

/// Si `program` está (una ruta, o un nombre en el `PATH`), sin correrlo.
fn installed(program: &str, path: Option<&OsStr>) -> bool {
    if program.contains('/') {
        return Path::new(program).is_file();
    }
    path.is_some_and(|p| std::env::split_paths(p).any(|dir| dir.join(program).is_file()))
}

fn tool_error(e: ExecError) -> Error {
    e.into_error("openrgb", &t!("system-rgb-requirement"))
}

/// El tipo de OpenRGB (`Motherboard`, `LED Strip`…) como uno de [`KINDS`].
fn kind_of(text: &str) -> String {
    let kind = text.trim().to_lowercase().replace(' ', "-");
    if KINDS.contains(&kind.as_str()) {
        kind
    } else {
        "other".into()
    }
}

/// El tipo, por el nombre del producto, cuando el fabricante hace de todo.
fn guess_kind(product: &str) -> &'static str {
    let product = product.to_lowercase();
    const WORDS: [(&str, &str); 13] = [
        ("keyboard", "keyboard"),
        ("mouse mat", "mouse-mat"),
        ("mousepad", "mouse-mat"),
        ("mouse", "mouse"),
        ("headset stand", "headset-stand"),
        ("headset", "headset"),
        ("strip", "led-strip"),
        ("lighting node", "led-strip"),
        ("fan", "cooler"),
        ("hub", "cooler"),
        ("commander", "cooler"),
        ("kraken", "cooler"),
        ("cooler", "cooler"),
    ];
    WORDS.iter().find(|(word, _)| product.contains(word)).map_or("other", |(_, kind)| kind)
}

/// Si un modo usa los colores elegidos: no los que se ponen solos ni el apagado.
fn takes_colors(mode: &str) -> bool {
    let mode = mode.to_lowercase();
    !["off", "rainbow", "spectrum", "color cycle", "colour cycle", "random", "music", "audio"]
        .iter()
        .any(|word| mode.contains(word))
}

/// Las palabras de una línea `Modes:`, `Zones:` o `LEDs:` de OpenRGB, con si están entre corchetes (el
/// modo activo). Las que tienen espacios van entre comillas: `[Direct] Static 'Spectrum Cycle'`, y
/// también se acepta `['Spectrum Cycle']` o `'[Direct]'`.
fn words(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let bracket = chars[i] == '[';
        if bracket {
            i += 1;
        }
        let mut word = String::new();
        if chars.get(i) == Some(&'\'') {
            i += 1;
            // Hasta la comilla que cierra: la que sigue un espacio, un corchete o el final.
            while i < chars.len()
                && !(chars[i] == '\'' && chars.get(i + 1).map_or(true, |c| c.is_whitespace() || *c == ']'))
            {
                word.push(chars[i]);
                i += 1;
            }
            i += 1;
        } else {
            while i < chars.len() && !(if bracket { chars[i] == ']' } else { chars[i].is_whitespace() }) {
                word.push(chars[i]);
                i += 1;
            }
        }
        if bracket {
            while i < chars.len() && chars[i] != ']' {
                i += 1;
            }
            i += 1;
        }
        let word = word.trim();
        let (word, active) = match word.strip_prefix('[').and_then(|w| w.strip_suffix(']')) {
            Some(inner) => (inner, true),
            None => (word, bracket),
        };
        if !word.is_empty() {
            found.push((word.to_string(), active));
        }
    }
    found
}

/// Los componentes de `openrgb --list-detailed`:
///
/// ```text
/// 0: ASRock Polychrome USB
///   Type:           Motherboard
///   Location:       HID: /dev/hidraw0
///   Modes: Off [Static] Breathing 'Spectrum Cycle'
///   Zones: 'RGB LED 1 Header' 'Addressable Header 1'
///   LEDs: 'RGB LED 1' 'Addressable 1'
/// ```
fn parse_list(text: &str) -> Vec<Device> {
    let mut devices: Vec<Device> = Vec::new();
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            // Un componente nuevo (`N: nombre`); cualquier otra cosa (avisos, el registro) no cuenta.
            let Some((index, name)) = line.split_once(':') else { continue };
            let (Ok(index), name) = (index.trim().parse::<u32>(), name.trim()) else { continue };
            if name.is_empty() {
                continue;
            }
            devices.push(Device {
                id: String::new(),
                name: name.to_string(),
                kind: "other".into(),
                source: Source::Openrgb,
                controllable: true,
                blocked: None,
                index: Some(index),
                location: String::new(),
                modes: Vec::new(),
                active_mode: None,
                zones: Vec::new(),
                leds: 0,
                color: None,
                brightness: None,
            });
            continue;
        }
        let (Some(device), Some((key, value))) = (devices.last_mut(), line.trim().split_once(':')) else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Type" => device.kind = kind_of(value),
            "Location" => device.location = value.to_string(),
            "Modes" => {
                let modes = words(value);
                device.active_mode = modes.iter().find(|(_, active)| *active).map(|(name, _)| name.clone());
                device.modes =
                    modes.into_iter().map(|(name, _)| Mode { colors: takes_colors(&name), name }).collect();
            }
            "Zones" => device.zones = words(value).into_iter().map(|(name, _)| name).collect(),
            "LEDs" => device.leds = words(value).len(),
            _ => {}
        }
    }
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    for device in &mut devices {
        let count = seen.entry(device.name.clone()).or_insert(0);
        *count += 1;
        device.id = if *count == 1 {
            format!("openrgb:{}", device.name)
        } else {
            format!("openrgb:{} #{count}", device.name)
        };
    }
    devices
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// Los componentes USB de fabricantes de RGB conocidos, con el nombre del fabricante. Uno por modelo.
fn scan_usb(dir: &Path) -> Vec<(Device, &'static str)> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    // Las interfaces (`1-2:1.0`) no son dispositivos.
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().contains(':'))
        .map(|e| e.path())
        .collect();
    paths.sort();
    let mut found: Vec<(Device, &'static str)> = Vec::new();
    for path in paths {
        let hex = |file: &str| read_trimmed(&path.join(file)).and_then(|s| u16::from_str_radix(&s, 16).ok());
        let (Some(vendor), Some(product_id)) = (hex("idVendor"), hex("idProduct")) else { continue };
        let product = read_trimmed(&path.join("product")).unwrap_or_default();
        let product = product.split_whitespace().collect::<Vec<_>>().join(" ");
        let lower = product.to_lowercase();
        let Some(maker) = MAKERS.iter().find(|m| {
            m.vendor == vendor
                && (m.products.is_empty() || m.products.contains(&product_id))
                && (m.needs.is_empty() || m.needs.iter().any(|word| lower.contains(word)))
        }) else {
            continue;
        };
        let id = format!("usb:{vendor:04x}:{product_id:04x}");
        if found.iter().any(|(d, _)| d.id == id) {
            continue;
        }
        let name = if product.is_empty() {
            maker.name.to_string()
        } else if lower.contains(&maker.name.to_lowercase()) {
            product.clone()
        } else {
            format!("{} {product}", maker.name)
        };
        found.push((
            Device {
                id,
                name,
                kind: maker.kind.unwrap_or_else(|| guess_kind(&product)).to_string(),
                source: Source::Usb,
                controllable: false,
                blocked: None,
                index: None,
                location: format!("USB {vendor:04x}:{product_id:04x}"),
                modes: Vec::new(),
                active_mode: None,
                zones: Vec::new(),
                leds: 0,
                color: None,
                brightness: None,
            },
            maker.name,
        ));
    }
    found
}

/// Los LEDs multicolor del kernel con rojo, verde y azul (`multi_index`).
fn scan_leds(dir: &Path) -> Vec<Device> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        let Some(index) = read_trimmed(&path.join("multi_index")) else { continue };
        let channels: Vec<&str> = index.split_whitespace().collect();
        if !["red", "green", "blue"].iter().all(|c| channels.contains(c)) {
            continue;
        }
        let Some(max) = read_trimmed(&path.join("max_brightness")).and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if max == 0 {
            continue;
        }
        let intensity: Vec<u32> = read_trimmed(&path.join("multi_intensity"))
            .unwrap_or_default()
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .collect();
        let channel = |name: &str| {
            let at = channels.iter().position(|c| *c == name)?;
            Some((intensity.get(at)?.min(&max) * 255 + max / 2) / max)
        };
        let color = match (channel("red"), channel("green"), channel("blue")) {
            (Some(r), Some(g), Some(b)) => Some(format!("{r:02X}{g:02X}{b:02X}")),
            _ => None,
        };
        let brightness = read_trimmed(&path.join("brightness"))
            .and_then(|s| s.parse::<u32>().ok())
            .map(|b| (b.min(max) * 100 + max / 2) / max);
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        found.push(Device {
            id: format!("kernel:{name}"),
            kind: if name.contains("kbd") { "keyboard" } else { "light" }.into(),
            location: path.display().to_string(),
            name,
            source: Source::Kernel,
            controllable: true,
            blocked: None,
            index: None,
            modes: Vec::new(),
            active_mode: None,
            zones: Vec::new(),
            leds: 1,
            color,
            brightness,
        });
    }
    found
}

/// Un cambio de luces. Lo que no trae no se toca.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `RRGGBB`, en mayúsculas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<String>,
    /// De 0 a 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brightness: Option<u32>,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        self.mode.is_none() && self.colors.is_empty() && self.brightness.is_none()
    }

    /// Pone `newer` encima: lo que trae pisa a lo de antes.
    pub fn merge(&mut self, newer: &Change) {
        if newer.mode.is_some() {
            self.mode.clone_from(&newer.mode);
        }
        if !newer.colors.is_empty() {
            self.colors.clone_from(&newer.colors);
        }
        if newer.brightness.is_some() {
            self.brightness = newer.brightness;
        }
    }
}

/// Un color `RRGGBB` (con `#` o sin), en mayúsculas.
pub fn parse_color(text: &str) -> Result<String> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(hex.to_ascii_uppercase())
    } else {
        Err(Error::Invalid(t!("system-rgb-invalid-color", value = text)))
    }
}

/// Un brillo de 0 a 100.
pub fn parse_brightness(text: &str) -> Result<u32> {
    text.trim()
        .trim_end_matches('%')
        .parse::<u32>()
        .ok()
        .filter(|b| *b <= 100)
        .ok_or_else(|| Error::Invalid(t!("system-rgb-invalid-brightness", value = text)))
}

/// Si para aplicar un cambio a `id` hace falta detectar antes: siempre, salvo los LEDs del kernel. A
/// OpenRGB se le pasa el número del componente, que sale de la lista.
pub fn needs_report(id: &str) -> bool {
    !id.starts_with("kernel:")
}

/// Cambia las luces de varios componentes: los de OpenRGB, en una sola llamada. `report` hace falta
/// para los ids en los que [`needs_report`] da `true`.
pub fn apply_in(env: &Env, report: Option<&Report>, changes: &[(String, Change)]) -> Result<()> {
    let mut args: Vec<String> = Vec::new();
    for (id, change) in changes.iter().filter(|(_, c)| !c.is_empty()) {
        let device = report.and_then(|r| r.devices.iter().find(|d| d.id == *id));
        if let Some(led) = id.strip_prefix("kernel:") {
            set_led(&env.leds().join(led), id, change)?;
            continue;
        }
        let name = match (id.strip_prefix("openrgb:"), device) {
            (Some(name), _) => name,
            (None, Some(device)) => {
                return Err(Error::Unavailable(t!(
                    "system-rgb-not-controllable",
                    device = device.name.as_str()
                )))
            }
            (None, None) => return Err(Error::Invalid(t!("system-rgb-not-found", device = id.as_str()))),
        };
        // Siempre por número: con un nombre, `--device` busca el texto y cambia a todos los que lo
        // contienen (probado: `--device "ENE DRAM"` cambió los cuatro módulos de RAM).
        let Some(index) = device.and_then(|d| d.index) else {
            return Err(Error::Invalid(t!("system-rgb-not-found", device = name)));
        };
        args.extend(["--device".into(), index.to_string()]);
        if let Some(mode) = &change.mode {
            // Con la lista a mano, el modo se valida y va con el nombre exacto.
            let mode = match device.filter(|d| !d.modes.is_empty()) {
                Some(d) => match d.modes.iter().find(|m| m.name.eq_ignore_ascii_case(mode)) {
                    Some(found) => found.name.clone(),
                    None => {
                        let modes = d.modes.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", ");
                        return Err(Error::Invalid(t!(
                            "system-rgb-unknown-mode",
                            mode = mode.as_str(),
                            device = d.name.as_str(),
                            modes = modes
                        )));
                    }
                },
                None => mode.clone(),
            };
            args.extend(["--mode".into(), mode]);
        }
        if !change.colors.is_empty() {
            args.extend(["--color".into(), change.colors.join(",")]);
        }
        if let Some(brightness) = change.brightness {
            args.extend(["--brightness".into(), brightness.min(100).to_string()]);
        }
    }
    if args.is_empty() {
        return Ok(());
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run_checked(&env.program, &args, TIMEOUT).map(|_| ()).map_err(tool_error)
}

/// Un LED multicolor del kernel: el primer color va a `multi_intensity` y el brillo a `brightness`.
/// Los modos no existen ahí y se ignoran.
fn set_led(dir: &Path, id: &str, change: &Change) -> Result<()> {
    let not_found = || Error::Invalid(t!("system-rgb-not-found", device = id));
    let max = read_trimmed(&dir.join("max_brightness"))
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|m| *m > 0)
        .ok_or_else(not_found)?;
    let write = |file: &str, value: String| {
        let path = dir.join(file);
        fs::write(&path, value).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => {
                Error::Failed(t!("system-rgb-no-permission", path = path.display().to_string()))
            }
            _ => Error::Failed(e.to_string()),
        })
    };
    if let Some(color) = change.colors.first() {
        let color = parse_color(color)?;
        let channel = |at: usize| u32::from_str_radix(&color[at..at + 2], 16).unwrap_or(0);
        let index = read_trimmed(&dir.join("multi_index")).ok_or_else(not_found)?;
        let values: Vec<String> = index
            .split_whitespace()
            .map(|name| match name {
                "red" => channel(0),
                "green" => channel(2),
                "blue" => channel(4),
                _ => 0,
            })
            .map(|v| ((v * max + 127) / 255).to_string())
            .collect();
        write("multi_intensity", values.join(" "))?;
    }
    if let Some(brightness) = change.brightness {
        write("brightness", ((brightness.min(100) * max + 50) / 100).to_string())?;
    }
    Ok(())
}

/// Lo que se eligió para cada componente, para volver a ponerlo al arrancar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default)]
    pub devices: BTreeMap<String, Change>,
}

impl Saved {
    /// Lo guardado; nada si no hay archivo o no se entiende.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let failed = |e: std::io::Error| Error::Failed(e.to_string());
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(failed)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| Error::Failed(e.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, text + "\n").map_err(failed)?;
        fs::rename(&tmp, path).map_err(failed)
    }

    pub fn remember(&mut self, id: &str, change: &Change) {
        self.devices.entry(id.to_string()).or_default().merge(change);
    }
}

/// Vuelve a aplicar lo guardado en `path` a los componentes que siguen estando. Devuelve a cuántos.
/// Sin nada guardado no corre nada. Con `wait`, espera hasta ese tiempo a que aparezcan todos (el
/// servidor de OpenRGB recién arrancado tarda unos 20 s en detectar todo y, mientras, lista una parte).
pub fn restore_in(env: &Env, path: &Path, wait: Duration) -> Result<usize> {
    let saved = Saved::load(path);
    if saved.devices.is_empty() {
        return Ok(0);
    }
    let deadline = Instant::now() + wait;
    let report = loop {
        let report = detect_in(env);
        let all_there =
            saved.devices.keys().all(|id| report.devices.iter().any(|d| d.id == *id && d.controllable));
        if all_there || Instant::now() >= deadline {
            break report;
        }
        thread::sleep(Duration::from_secs(2));
    };
    let changes: Vec<(String, Change)> = saved
        .devices
        .into_iter()
        .filter(|(id, _)| report.devices.iter().any(|d| d.id == *id && d.controllable))
        .collect();
    apply_in(env, Some(&report), &changes)?;
    Ok(changes.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const LIST: &str = "\
Attempting to connect to local OpenRGB server.
0: ASRock Polychrome USB
  Type:           Motherboard
  Description:    ASRock Polychrome USB Device
  Version:        1.2
  Location:       HID: /dev/hidraw0
  Serial:
  Modes: Off [Static] Breathing 'Spectrum Cycle' Rainbow
  Zones: 'RGB LED 1 Header' 'Addressable Header 1'
  LEDs: 'RGB LED 1' 'Addressable 1' 'Addressable 2'

1: Corsair iCUE LINK System Hub
  Type:           Cooler
  Location:       HID: /dev/hidraw10
  Modes: ['Direct'] 'Color Pulse'
  Zones: 'Fans'
  LEDs: 'Fan 1'

2: Corsair iCUE LINK System Hub
  Type:           Something New
  Modes: '[Static]'
";

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-rgb-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Un `openrgb` de mentira que anota sus argumentos en `calls` y, con `--list-detailed`, imprime `LIST`.
    fn fake_openrgb(dir: &Path) -> String {
        let list = dir.join("list.txt");
        fs::write(&list, LIST).unwrap();
        let program = dir.join("openrgb");
        let script = format!(
            "#!/bin/sh\necho \"$@\" >> '{calls}'\n[ \"$1\" = --list-detailed ] && cat '{list}'\nexit 0\n",
            calls = dir.join("calls").display(),
            list = list.display()
        );
        fs::write(&program, script).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        program.display().to_string()
    }

    fn usb(sys: &Path, name: &str, vendor: &str, product_id: &str, product: &str) {
        let dir = sys.join("bus/usb/devices").join(name);
        write(&dir.join("idVendor"), &format!("{vendor}\n"));
        write(&dir.join("idProduct"), &format!("{product_id}\n"));
        write(&dir.join("product"), &format!("{product}\n"));
    }

    fn env(dir: &Path, program: String) -> Env {
        Env { program, path: None, sys: dir.join("sys"), dev: dir.join("dev") }
    }

    #[test]
    fn words_find_names_with_spaces_and_the_active_one() {
        let w = |t: &str| words(t);
        assert_eq!(
            w("Off [Static] 'Spectrum Cycle' Rainbow"),
            [
                ("Off".into(), false),
                ("Static".into(), true),
                ("Spectrum Cycle".into(), false),
                ("Rainbow".into(), false)
            ]
        );
        assert_eq!(w("['Color Pulse'] Direct"), [("Color Pulse".into(), true), ("Direct".into(), false)]);
        assert_eq!(w("'[Direct]' 'It''s'"), [("Direct".into(), true), ("It''s".into(), false)]);
        assert_eq!(w("[Spectrum Cycle] Off"), [("Spectrum Cycle".into(), true), ("Off".into(), false)]);
        assert!(w("").is_empty());
        assert!(w("   ").is_empty());
    }

    #[test]
    fn the_openrgb_list_gives_devices_modes_and_zones() {
        let devices = parse_list(LIST);
        assert_eq!(devices.len(), 3, "el aviso de conexión no es un componente");
        let board = &devices[0];
        assert_eq!(board.id, "openrgb:ASRock Polychrome USB");
        assert_eq!((board.index, board.kind.as_str()), (Some(0), "motherboard"));
        assert_eq!(board.location, "HID: /dev/hidraw0");
        assert_eq!(board.active_mode.as_deref(), Some("Static"));
        let modes: Vec<(&str, bool)> = board.modes.iter().map(|m| (m.name.as_str(), m.colors)).collect();
        assert_eq!(
            modes,
            [
                ("Off", false),
                ("Static", true),
                ("Breathing", true),
                ("Spectrum Cycle", false),
                ("Rainbow", false)
            ]
        );
        assert_eq!(board.zones, ["RGB LED 1 Header", "Addressable Header 1"]);
        assert_eq!(board.leds, 3);
        assert!(board.controllable && board.blocked.is_none());
        // Dos con el mismo nombre: el segundo lleva el número, y un tipo nuevo de OpenRGB es «other».
        assert_eq!(devices[1].id, "openrgb:Corsair iCUE LINK System Hub");
        assert_eq!(devices[1].kind, "cooler");
        assert_eq!(devices[1].active_mode.as_deref(), Some("Direct"));
        assert_eq!(devices[2].id, "openrgb:Corsair iCUE LINK System Hub #2");
        assert_eq!(devices[2].kind, "other");
        assert_eq!(devices[2].active_mode.as_deref(), Some("Static"));
        assert!(parse_list("").is_empty());
        assert!(parse_list("No devices found\n  Type: Motherboard\n").is_empty());
    }

    #[test]
    fn without_openrgb_the_usb_makers_show_as_detected_only() {
        let dir = temp("usb");
        let sys = dir.join("sys");
        usb(&sys, "5-1", "26ce", "01a2", "LED Controller");
        // Los nombres de esta máquina, tal cual los da sysfs (el de Keychron con un espacio al final).
        usb(&sys, "3-1", "3434", "d030", "Keychron Link ");
        usb(&sys, "6-1", "1b1c", "0c3f", "iCUE LINK System Hub");
        usb(&sys, "6-7.4", "1b1c", "0c3f", "iCUE LINK System Hub");
        usb(&sys, "6-2", "3633", "0016", "CH270-DIGITAL");
        usb(&sys, "6-3", "046d", "c548", "USB Receiver");
        usb(&sys, "2-1", "0fd9", "0092", "Elgato Facecam 4K");
        usb(&sys, "6-4", "048d", "1234", "ITE Device");
        write(&sys.join("bus/usb/devices/6-1:1.0/idVendor"), "1b1c");
        let report = detect_in(&env(&dir, dir.join("no-esta").display().to_string()));
        assert!(!report.backend.installed && !report.backend.i2c);
        let found: Vec<(&str, &str, &str)> =
            report.devices.iter().map(|d| (d.id.as_str(), d.name.as_str(), d.kind.as_str())).collect();
        assert_eq!(
            found,
            [
                ("usb:3434:d030", "Keychron Link", "keyboard"),
                ("usb:26ce:01a2", "ASRock LED Controller", "motherboard"),
                ("usb:1b1c:0c3f", "Corsair iCUE LINK System Hub", "cooler"),
            ],
            "el receptor de Logitech, la cámara, la pantalla del gabinete y el ITE que no es de RGB no \
             cuentan; un modelo, una vez"
        );
        assert!(report.devices.iter().all(|d| !d.controllable && d.blocked == Some(Blocked::BackendMissing)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn with_openrgb_its_devices_replace_the_usb_ones_of_the_same_maker() {
        let dir = temp("merge");
        let sys = dir.join("sys");
        usb(&sys, "5-1", "26ce", "01a2", "LED Controller");
        usb(&sys, "3-1", "3434", "d030", "Keychron Link");
        write(&dir.join("dev/i2c-0"), "");
        let report = detect_in(&env(&dir, fake_openrgb(&dir)));
        assert!(report.backend.installed && report.backend.i2c && report.backend.error.is_none());
        let ids: Vec<&str> = report.devices.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "openrgb:ASRock Polychrome USB",
                "openrgb:Corsair iCUE LINK System Hub",
                "openrgb:Corsair iCUE LINK System Hub #2",
                "usb:3434:d030",
            ]
        );
        assert_eq!(report.devices[3].blocked, Some(Blocked::NotListed));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_failing_openrgb_is_reported_and_the_rest_still_shows() {
        let dir = temp("failing");
        let program = dir.join("openrgb");
        fs::write(&program, "#!/bin/sh\necho 'no se pudo abrir el bus' >&2\nexit 1\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        usb(&dir.join("sys"), "5-1", "26ce", "01a2", "LED Controller");
        let report = detect_in(&env(&dir, program.display().to_string()));
        assert!(report.backend.installed);
        assert_eq!(report.backend.error.as_deref(), Some("no se pudo abrir el bus"));
        assert_eq!(report.devices.len(), 1);
        assert_eq!(report.devices[0].blocked, Some(Blocked::NotListed));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn installed_looks_in_the_path_without_running_anything() {
        let dir = temp("path");
        let program = fake_openrgb(&dir);
        assert!(installed(&program, None));
        assert!(installed("openrgb", Some(dir.as_os_str())));
        assert!(!installed("openrgb", None));
        assert!(!installed("openrgb", Some(OsStr::new("/no/esta"))));
        assert!(!dir.join("calls").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn changes_go_to_openrgb_in_one_call_with_the_exact_mode_name() {
        let dir = temp("apply");
        let env = env(&dir, fake_openrgb(&dir));
        let report = detect_in(&env);
        let red = Change { mode: Some("static".into()), colors: vec!["FF0000".into()], brightness: Some(80) };
        let off = Change { mode: Some("off".into()), ..Change::default() };
        apply_in(
            &env,
            Some(&report),
            &[
                ("openrgb:ASRock Polychrome USB".into(), red.clone()),
                (
                    "openrgb:Corsair iCUE LINK System Hub #2".into(),
                    Change { brightness: Some(150), ..Change::default() },
                ),
                ("openrgb:Corsair iCUE LINK System Hub".into(), Change::default()),
            ],
        )
        .unwrap();
        // Sin la lista no se cambia nada: por el nombre, OpenRGB cambiaría a todos los que lo contienen.
        let by_name = apply_in(&env, None, &[("openrgb:ASRock Polychrome USB".into(), off)]);
        assert!(matches!(by_name, Err(Error::Invalid(_))));
        let calls = fs::read_to_string(dir.join("calls")).unwrap();
        let calls: Vec<&str> = calls.lines().collect();
        assert_eq!(
            calls,
            [
                "--list-detailed",
                "--device 0 --mode Static --color FF0000 --brightness 80 --device 2 --brightness 100",
            ]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn wrong_targets_are_refused_before_running_anything() {
        let dir = temp("refused");
        let sys = dir.join("sys");
        usb(&sys, "3-1", "3434", "d030", "Keychron Link");
        let env = env(&dir, fake_openrgb(&dir));
        let report = detect_in(&env);
        let change = Change { mode: Some("Disco".into()), ..Change::default() };
        let refused =
            |id: &str, report: Option<&Report>| apply_in(&env, report, &[(id.into(), change.clone())]);
        assert!(matches!(refused("openrgb:ASRock Polychrome USB", Some(&report)), Err(Error::Invalid(_))));
        assert!(matches!(refused("usb:3434:d030", Some(&report)), Err(Error::Unavailable(_))));
        assert!(matches!(refused("usb:3434:d030", None), Err(Error::Invalid(_))));
        assert!(matches!(refused("openrgb:Placa #2", None), Err(Error::Invalid(_))), "repetido sin lista");
        assert!(matches!(refused("openrgb:No Existe", Some(&report)), Err(Error::Invalid(_))));
        let calls = fs::read_to_string(dir.join("calls")).unwrap();
        assert_eq!(calls.lines().collect::<Vec<_>>(), ["--list-detailed"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn only_kernel_leds_are_changed_without_detecting() {
        assert!(needs_report("openrgb:ASRock Polychrome USB"));
        assert!(needs_report("openrgb:Corsair Hub #2"));
        assert!(needs_report("usb:3434:d030"));
        assert!(!needs_report("kernel:rgb:kbd_backlight"));
    }

    #[test]
    fn kernel_multicolor_leds_are_read_and_written() {
        let dir = temp("leds");
        let led = dir.join("sys/class/leds/rgb:kbd_backlight");
        write(&led.join("multi_index"), "blue green red\n");
        write(&led.join("multi_intensity"), "0 128 255\n");
        write(&led.join("max_brightness"), "255\n");
        write(&led.join("brightness"), "128\n");
        // Uno de un solo color no es RGB.
        write(&dir.join("sys/class/leds/input6::capslock/max_brightness"), "1\n");
        let env = env(&dir, dir.join("no-esta").display().to_string());
        let report = detect_in(&env);
        assert_eq!(report.devices.len(), 1);
        let d = &report.devices[0];
        assert_eq!(
            (d.id.as_str(), d.kind.as_str(), d.source),
            ("kernel:rgb:kbd_backlight", "keyboard", Source::Kernel)
        );
        assert_eq!((d.color.as_deref(), d.brightness), (Some("FF8000"), Some(50)));
        assert!(d.controllable);

        let change =
            Change { colors: vec!["#00ff80".into()], brightness: Some(100), mode: Some("Static".into()) };
        apply_in(&env, None, &[("kernel:rgb:kbd_backlight".into(), change)]).unwrap();
        assert_eq!(read_trimmed(&led.join("multi_intensity")).unwrap(), "128 255 0");
        assert_eq!(read_trimmed(&led.join("brightness")).unwrap(), "255");
        let missing = apply_in(
            &env,
            None,
            &[("kernel:no-esta".into(), Change { brightness: Some(1), ..Change::default() })],
        );
        assert!(matches!(missing, Err(Error::Invalid(_))));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn colors_and_brightness_are_validated() {
        assert_eq!(parse_color("#ff8000").unwrap(), "FF8000");
        assert_eq!(parse_color(" 00aaFF ").unwrap(), "00AAFF");
        for bad in ["", "#fff", "red", "GG0000", "#1234567"] {
            assert!(matches!(parse_color(bad), Err(Error::Invalid(_))), "{bad}");
        }
        assert_eq!(parse_brightness("0").unwrap(), 0);
        assert_eq!(parse_brightness("100%").unwrap(), 100);
        for bad in ["101", "-1", "mucho", ""] {
            assert!(parse_brightness(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn saved_changes_merge_and_come_back_at_startup() {
        let dir = temp("saved");
        let path = dir.join("foo/rgb.json");
        let env = env(&dir, fake_openrgb(&dir));
        assert_eq!(restore_in(&env, &path, Duration::ZERO).unwrap(), 0);
        assert!(!dir.join("calls").exists(), "sin nada guardado no se corre OpenRGB");

        let mut saved = Saved::load(&path);
        saved.remember(
            "openrgb:ASRock Polychrome USB",
            &Change { mode: Some("Static".into()), colors: vec!["FF0000".into()], brightness: None },
        );
        saved
            .remember("openrgb:ASRock Polychrome USB", &Change { brightness: Some(30), ..Change::default() });
        saved.remember("openrgb:Ya No Está", &Change { brightness: Some(10), ..Change::default() });
        saved.save(&path).unwrap();
        let again = Saved::load(&path);
        assert_eq!(
            again.devices["openrgb:ASRock Polychrome USB"],
            Change { mode: Some("Static".into()), colors: vec!["FF0000".into()], brightness: Some(30) }
        );

        // Uno guardado no está: con espera, se reintenta hasta el plazo y se aplica el resto.
        let started = Instant::now();
        assert_eq!(
            restore_in(&env, &path, Duration::from_secs(3)).unwrap(),
            1,
            "lo que ya no está se saltea"
        );
        assert!(started.elapsed() >= Duration::from_secs(3));
        let calls = fs::read_to_string(dir.join("calls")).unwrap();
        let calls: Vec<&str> = calls.lines().collect();
        let (last, lists) = calls.split_last().unwrap();
        assert_eq!(*last, "--device 0 --mode Static --color FF0000 --brightness 30");
        assert!(lists.len() >= 2 && lists.iter().all(|c| *c == "--list-detailed"), "{calls:?}");
        fs::write(&path, "esto no es JSON").unwrap();
        assert!(Saved::load(&path).devices.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    /// La salida de verdad de OpenRGB 1.1 en la máquina de desarrollo (cuatro módulos de RAM, el hub de
    /// Corsair y la placa ASRock), tal cual.
    #[test]
    fn the_real_openrgb_1_1_list_of_the_development_machine() {
        let devices = parse_list(include_str!("../fixtures/openrgb-1.1-list-detailed.txt"));
        // Número, id, tipo, modo activo, cuántos modos, zonas y LEDs.
        let summary: Vec<String> = devices
            .iter()
            .map(|d| {
                format!(
                    "{:?} {} {} {:?} {} {} {}",
                    d.index,
                    d.id,
                    d.kind,
                    d.active_mode,
                    d.modes.len(),
                    d.zones.len(),
                    d.leds
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                "Some(0) openrgb:ENE DRAM dram Some(\"Rainbow\") 10 1 8",
                "Some(1) openrgb:ENE DRAM #2 dram Some(\"Rainbow\") 10 1 8",
                "Some(2) openrgb:ENE DRAM #3 dram Some(\"Rainbow\") 10 1 8",
                "Some(3) openrgb:ENE DRAM #4 dram Some(\"Rainbow\") 10 1 8",
                "Some(4) openrgb:Corsair iCUE Link System Hub cooler Some(\"Direct\") 1 0 0",
                "Some(5) openrgb:ASRock B850M Pro RS WiFi motherboard Some(\"Off\") 16 5 245",
            ]
        );
        let modes: Vec<&str> = devices[0].modes.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(
            modes,
            [
                "Direct",
                "Off",
                "Static",
                "Breathing",
                "Flashing",
                "Spectrum Cycle",
                "Rainbow",
                "Chase Fade",
                "Chase",
                "Random Flicker"
            ]
        );
        assert_eq!(devices[5].zones[4], "Addressable Header 3/Audio");
        assert_eq!(devices[5].location, "HID: /dev/hidraw0");
    }

    #[test]
    fn the_json_shape_is_stable() {
        let report = Report {
            backend: Backend { program: "openrgb".into(), installed: false, error: None, i2c: false },
            devices: parse_list(LIST).into_iter().take(1).collect(),
        };
        let value = serde_json::to_value(&report).unwrap();
        let device = &value["devices"][0];
        assert_eq!(device["source"], "openrgb");
        assert_eq!(device["index"], 0);
        assert_eq!(device["modes"][0], serde_json::json!({ "name": "Off", "colors": false }));
        assert!(device.get("blocked").is_none());
        assert_eq!(serde_json::to_value(Blocked::BackendMissing).unwrap(), "backend-missing");
        assert_eq!(serde_json::to_value(Blocked::NotListed).unwrap(), "not-listed");
    }
}
