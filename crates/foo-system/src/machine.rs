//! «Acerca de este equipo»: procesador, placas de video, memoria, placa madre, sistema, kernel,
//! nombre del equipo y tiempo encendido (`foo system info`). Solo lectura y sin root.
//!
//! Todo sale de archivos del kernel y del sistema: `/proc/cpuinfo`, `/proc/meminfo`, `/sys/class/drm`
//! (con los nombres de `/usr/share/hwdata/pci.ids`, o de `lspci` si ese archivo no está),
//! `/sys/class/dmi/id`, `/etc/os-release` y la base de udev (`/run/udev/data/+dmi:id`, que trae los
//! módulos de memoria sin pedir root). Lo que no se puede leer queda en `null`: nunca se inventa.
//!
//! Las rutas se pueden cambiar con `FOO_SYSTEM_ROOT` (un árbol de mentira para las pruebas).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::exec;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Machine {
    /// El modelo del procesador (`AMD Ryzen 7 9850X3D 8-Core Processor`).
    pub cpu: Option<String>,
    pub gpus: Vec<Gpu>,
    /// La memoria instalada (la suma de los módulos), o la que ve el kernel si udev no la sabe.
    pub memory_bytes: Option<u64>,
    /// `64 GB`, con el tipo y la velocidad si se saben (`64 GB DDR5 6000 MT/s`).
    pub memory_text: Option<String>,
    /// Fabricante y modelo de la placa madre.
    pub board: Option<String>,
    /// `PRETTY_NAME` de `/etc/os-release`.
    pub distro: Option<String>,
    pub kernel: Option<String>,
    /// `niri`, `hyprland`... Lo completa quien sabe del compositor (el CLI).
    pub compositor: Option<String>,
    pub hostname: Option<String>,
    pub uptime_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    /// La memoria de video (solo la informan algunos controladores, como amdgpu).
    pub vram_bytes: Option<u64>,
}

fn root() -> PathBuf {
    std::env::var_os("FOO_SYSTEM_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// `path` dentro de `root` (las rutas del sistema son absolutas).
fn at(root: &Path, path: &str) -> PathBuf {
    root.join(path.trim_start_matches('/'))
}

fn read(root: &Path, path: &str) -> Option<String> {
    fs::read_to_string(at(root, path)).ok()
}

/// El texto de un archivo de una línea, sin espacios ni valores de relleno del fabricante.
fn field(root: &Path, path: &str) -> Option<String> {
    clean(read(root, path)?.trim())
}

/// `None` para lo vacío y los textos de relleno que dejan los fabricantes en el DMI.
fn clean(text: &str) -> Option<String> {
    const FILLERS: [&str; 8] = [
        "to be filled by o.e.m.",
        "default string",
        "not applicable",
        "not specified",
        "system product name",
        "system manufacturer",
        "none",
        "unknown",
    ];
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty() && !FILLERS.contains(&text.to_ascii_lowercase().as_str())).then_some(text)
}

/// Lee todo. Nunca falla.
pub fn read_all() -> Machine {
    read_from(&root())
}

pub fn read_from(root: &Path) -> Machine {
    let installed = read(root, "/run/udev/data/+dmi:id").map(|t| memory_modules(&t)).unwrap_or_default();
    let total = read(root, "/proc/meminfo").and_then(|t| mem_total(&t));
    let memory_bytes = installed.size.or(total);
    Machine {
        cpu: read(root, "/proc/cpuinfo").and_then(|t| cpu_model(&t)),
        gpus: gpus(root),
        memory_bytes,
        memory_text: memory_bytes.map(|bytes| memory_text(bytes, &installed)),
        board: board(root),
        distro: read(root, "/etc/os-release").and_then(|t| pretty_name(&t)),
        kernel: field(root, "/proc/sys/kernel/osrelease"),
        compositor: None,
        hostname: field(root, "/proc/sys/kernel/hostname").or_else(|| field(root, "/etc/hostname")),
        uptime_seconds: read(root, "/proc/uptime")
            .and_then(|t| t.split_whitespace().next()?.parse::<f64>().ok())
            .map(|s| s as u64),
    }
}

/// `model name` (x86) o, si no está, `Hardware`/`Model` (ARM) de `/proc/cpuinfo`.
fn cpu_model(text: &str) -> Option<String> {
    ["model name", "Hardware", "Model"].iter().find_map(|key| {
        text.lines().find_map(|line| {
            let (k, v) = line.split_once(':')?;
            (k.trim() == *key).then(|| clean(v)).flatten()
        })
    })
}

/// `MemTotal` de `/proc/meminfo`, en bytes.
fn mem_total(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

/// Los módulos de memoria según udev (que lo lee del DMI al arrancar, como root).
#[derive(Debug, Default, PartialEq)]
struct Modules {
    size: Option<u64>,
    kind: Option<String>,
    /// MT/s: la velocidad configurada si está, si no la nominal.
    speed: Option<u64>,
}

fn memory_modules(text: &str) -> Modules {
    let mut size = 0u64;
    let (mut kind, mut configured, mut nominal) = (None, None, None);
    for line in text.lines() {
        let Some((key, value)) = line.strip_prefix("E:MEMORY_DEVICE_").and_then(|l| l.split_once('=')) else {
            continue;
        };
        let Some((_, name)) = key.split_once('_') else { continue };
        match name {
            "SIZE" => size += value.parse::<u64>().unwrap_or(0),
            "TYPE" if kind.is_none() => kind = clean(value).filter(|v| v != "Other"),
            "CONFIGURED_SPEED_MTS" if configured.is_none() => {
                configured = value.parse().ok().filter(|v| *v > 0)
            }
            "SPEED_MTS" if nominal.is_none() => nominal = value.parse().ok().filter(|v| *v > 0),
            _ => {}
        }
    }
    Modules { size: (size > 0).then_some(size), kind, speed: configured.or(nominal) }
}

/// `64 GB`, `64 GB DDR5`, `64 GB DDR5 6000 MT/s`. Los GB son de 1024³ (como los venden).
fn memory_text(bytes: u64, modules: &Modules) -> String {
    let gib = bytes as f64 / (1u64 << 30) as f64;
    let mut text = if gib >= 10.0 || (gib - gib.round()).abs() < 0.05 {
        format!("{} GB", gib.round() as u64)
    } else {
        format!("{gib:.1} GB")
    };
    if modules.size == Some(bytes) {
        if let Some(kind) = &modules.kind {
            text.push_str(&format!(" {kind}"));
        }
        if let Some(speed) = modules.speed {
            text.push_str(&format!(" {speed} MT/s"));
        }
    }
    text
}

fn board(root: &Path) -> Option<String> {
    let vendor = field(root, "/sys/class/dmi/id/board_vendor");
    let name = field(root, "/sys/class/dmi/id/board_name");
    match (vendor, name) {
        (Some(v), Some(n)) if n.starts_with(&v) => Some(n),
        (Some(v), Some(n)) => Some(format!("{v} {n}")),
        (None, Some(n)) => Some(n),
        _ => None,
    }
}

fn pretty_name(text: &str) -> Option<String> {
    let value = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"').to_string())
            .and_then(|v| clean(&v))
    };
    value("PRETTY_NAME").or_else(|| value("NAME"))
}

/// Las placas de video: cada `/sys/class/drm/cardN` con un dispositivo PCI.
fn gpus(root: &Path) -> Vec<Gpu> {
    let drm = at(root, "/sys/class/drm");
    let mut cards: Vec<(u32, PathBuf)> = fs::read_dir(&drm)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let n: u32 = name.strip_prefix("card")?.parse().ok()?;
            Some((n, e.path().join("device")))
        })
        .collect();
    cards.sort();
    let ids = read(root, "/usr/share/hwdata/pci.ids");
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for (_, device) in cards {
        let hex = |name: &str| {
            let text = fs::read_to_string(device.join(name)).ok()?;
            u16::from_str_radix(text.trim().trim_start_matches("0x"), 16).ok()
        };
        let (Some(vendor), Some(id)) = (hex("vendor"), hex("device")) else { continue };
        // Dos `card` del mismo dispositivo (no pasa casi nunca, pero no se cuenta dos veces).
        let slot = fs::canonicalize(&device).ok();
        if slot.is_some() && seen.contains(&slot) {
            continue;
        }
        seen.push(slot.clone());
        let name = ids
            .as_deref()
            .and_then(|ids| pci_name(ids, vendor, id))
            .or_else(|| lspci_name(slot.as_deref()?.file_name()?.to_str()?))
            .unwrap_or_else(|| format!("{} {vendor:04x}:{id:04x}", vendor_short(vendor, None)));
        let vram_bytes = fs::read_to_string(device.join("mem_info_vram_total"))
            .ok()
            .and_then(|t| t.trim().parse().ok())
            .filter(|v| *v > 0);
        out.push(Gpu { name, vram_bytes });
    }
    out
}

/// El nombre corto del fabricante: AMD, NVIDIA o Intel; si no, lo que está entre corchetes en el
/// pci.ids, o el nombre completo.
fn vendor_short(vendor: u16, full: Option<&str>) -> String {
    match vendor {
        0x1002 | 0x1022 => "AMD".into(),
        0x10de => "NVIDIA".into(),
        0x8086 => "Intel".into(),
        _ => full.map(|f| bracketed(f).unwrap_or(f).to_string()).unwrap_or_default(),
    }
}

/// Lo que está entre corchetes: `Navi 48 [Radeon AI PRO R9700]` → `Radeon AI PRO R9700`.
fn bracketed(text: &str) -> Option<&str> {
    let start = text.find('[')?;
    let end = text[start..].find(']')? + start;
    Some(text[start + 1..end].trim()).filter(|s| !s.is_empty())
}

/// `AMD Radeon AI PRO R9700`, del pci.ids.
fn pci_name(ids: &str, vendor: u16, device: u16) -> Option<String> {
    let vendor_key = format!("{vendor:04x}  ");
    let device_key = format!("\t{device:04x}  ");
    let mut vendor_name = None;
    for line in ids.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if vendor_name.is_none() {
            if let Some(name) = line.strip_prefix(&vendor_key) {
                vendor_name = Some(name.trim());
            }
            continue;
        }
        if !line.starts_with('\t') {
            break; // El fabricante que sigue: el dispositivo no está.
        }
        if let Some(name) = line.strip_prefix(&device_key) {
            return Some(join_name(&vendor_short(vendor, vendor_name), name.trim()));
        }
    }
    None
}

/// El nombre del modelo (lo de los corchetes si hay) con el fabricante delante, sin repetirlo.
fn join_name(vendor: &str, device: &str) -> String {
    let model = bracketed(device).unwrap_or(device);
    if vendor.is_empty() || model.to_ascii_lowercase().starts_with(&vendor.to_ascii_lowercase()) {
        model.to_string()
    } else {
        format!("{vendor} {model}")
    }
}

/// Con `lspci -vmm -s <ranura>`, si no hay pci.ids.
fn lspci_name(slot: &str) -> Option<String> {
    let out = exec::run("lspci", &["-vmm", "-s", slot])?;
    parse_lspci(&out)
}

fn parse_lspci(text: &str) -> Option<String> {
    let value =
        |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(":\t")).map(str::trim);
    let vendor = value("Vendor")?;
    let device = value("Device")?;
    let short = match vendor {
        v if v.starts_with("Advanced Micro Devices") => "AMD",
        v if v.starts_with("NVIDIA") => "NVIDIA",
        v if v.starts_with("Intel") => "Intel",
        v => bracketed(v).unwrap_or(v),
    };
    Some(join_name(short, device))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PCI_IDS: &str = "# comentario\n\
1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\
\t13c0  Granite Ridge [Radeon 610M]\n\
\t7551  Navi 48 [Radeon AI PRO R9700]\n\
\t\t1849 5413  Algo de ASRock\n\
10de  NVIDIA Corporation\n\
\t2684  AD102 [GeForce RTX 4090]\n\
1af4  Red Hat, Inc.\n\
\t1050  Virtio 1.0 GPU\n";

    fn tree(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-machine-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(root: &Path, path: &str, text: &str) {
        let file = at(root, path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    #[test]
    fn gpu_names_come_from_pci_ids() {
        assert_eq!(pci_name(PCI_IDS, 0x1002, 0x7551).as_deref(), Some("AMD Radeon AI PRO R9700"));
        assert_eq!(pci_name(PCI_IDS, 0x1002, 0x13c0).as_deref(), Some("AMD Radeon 610M"));
        assert_eq!(pci_name(PCI_IDS, 0x10de, 0x2684).as_deref(), Some("NVIDIA GeForce RTX 4090"));
        assert_eq!(pci_name(PCI_IDS, 0x1af4, 0x1050).as_deref(), Some("Red Hat, Inc. Virtio 1.0 GPU"));
        assert_eq!(pci_name(PCI_IDS, 0x1002, 0xffff), None, "no se busca en el fabricante siguiente");
        assert_eq!(pci_name(PCI_IDS, 0x1234, 0x1111), None);
    }

    #[test]
    fn lspci_gives_the_same_name() {
        let out = "Slot:\t03:00.0\nClass:\tVGA compatible controller\nVendor:\tAdvanced Micro Devices, Inc. [AMD/ATI]\nDevice:\tNavi 48 [Radeon AI PRO R9700]\nSVendor:\tASRock Incorporation\n";
        assert_eq!(parse_lspci(out).as_deref(), Some("AMD Radeon AI PRO R9700"));
        assert_eq!(parse_lspci("Slot:\t00:02.0\n"), None);
    }

    #[test]
    fn memory_uses_the_modules_and_falls_back_to_the_kernel() {
        let udev = "E:MEMORY_ARRAY_MAX_CAPACITY=137438953472\nE:MEMORY_DEVICE_0_SIZE=34359738368\nE:MEMORY_DEVICE_0_TYPE=DDR5\nE:MEMORY_DEVICE_0_SPEED_MTS=5200\nE:MEMORY_DEVICE_0_CONFIGURED_SPEED_MTS=6000\nE:MEMORY_DEVICE_1_SIZE=34359738368\nE:MEMORY_DEVICE_1_TYPE=DDR5\n";
        let modules = memory_modules(udev);
        assert_eq!(
            modules,
            Modules { size: Some(68_719_476_736), kind: Some("DDR5".into()), speed: Some(6000) }
        );
        assert_eq!(memory_text(68_719_476_736, &modules), "64 GB DDR5 6000 MT/s");
        // Sin udev: lo que ve el kernel, sin tipo ni velocidad y sin redondear a un tamaño que no se sabe.
        let none = Modules::default();
        assert_eq!(memory_text(63_340_560 * 1024, &none), "60 GB");
        assert_eq!(memory_text(8 << 30, &none), "8 GB");
        assert_eq!(memory_text(7_900_000_000, &none), "7.4 GB");
        assert_eq!(mem_total("MemTotal:       63340560 kB\nMemFree: 1 kB\n"), Some(63_340_560 * 1024));
        assert_eq!(
            memory_modules("E:MEMORY_DEVICE_0_SIZE=0\nE:MEMORY_DEVICE_0_TYPE=Unknown\n"),
            Modules::default()
        );
    }

    #[test]
    fn cpu_distro_and_board_are_read_and_fillers_are_null() {
        assert_eq!(
            cpu_model("processor\t: 0\nmodel name\t: AMD Ryzen 7 9850X3D 8-Core Processor\n").as_deref(),
            Some("AMD Ryzen 7 9850X3D 8-Core Processor")
        );
        assert_eq!(cpu_model("processor : 0\nHardware : BCM2835\n").as_deref(), Some("BCM2835"));
        assert_eq!(cpu_model("processor : 0\n"), None);
        assert_eq!(
            pretty_name("NAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux\"\n").as_deref(),
            Some("Arch Linux")
        );
        assert_eq!(pretty_name("NAME=CachyOS\n").as_deref(), Some("CachyOS"));
        assert_eq!(clean("  To be filled by O.E.M. "), None);
        assert_eq!(clean("Default string"), None);
        assert_eq!(clean(" B850M  Pro RS WiFi\n").as_deref(), Some("B850M Pro RS WiFi"));
    }

    #[test]
    fn a_whole_fake_machine_is_read() {
        let root = tree("full");
        put(&root, "/proc/cpuinfo", "model name\t: CPU de prueba\n");
        put(&root, "/proc/meminfo", "MemTotal:       16000000 kB\n");
        put(&root, "/proc/sys/kernel/osrelease", "7.3.5-2-cachyos\n");
        put(&root, "/proc/sys/kernel/hostname", "equipo\n");
        put(&root, "/proc/uptime", "11520.42 40000.00\n");
        put(&root, "/etc/os-release", "PRETTY_NAME=\"Arch Linux\"\n");
        put(&root, "/sys/class/dmi/id/board_vendor", "ASRock\n");
        put(&root, "/sys/class/dmi/id/board_name", "B850M Pro RS WiFi\n");
        put(&root, "/usr/share/hwdata/pci.ids", PCI_IDS);
        put(&root, "/sys/class/drm/card1/device/vendor", "0x1002\n");
        put(&root, "/sys/class/drm/card1/device/device", "0x7551\n");
        put(&root, "/sys/class/drm/card1/device/mem_info_vram_total", "34208743424\n");
        put(&root, "/sys/class/drm/card0/device/vendor", "0x1002\n");
        put(&root, "/sys/class/drm/card0/device/device", "0x13c0\n");
        // Las salidas (`card1-DP-1`) y los dispositivos sin PCI no son placas.
        put(&root, "/sys/class/drm/card1-DP-1/status", "connected\n");
        fs::create_dir_all(at(&root, "/sys/class/drm/card2/device")).unwrap();

        let m = read_from(&root);
        assert_eq!(m.cpu.as_deref(), Some("CPU de prueba"));
        assert_eq!(
            m.gpus,
            [
                Gpu { name: "AMD Radeon 610M".into(), vram_bytes: None },
                Gpu { name: "AMD Radeon AI PRO R9700".into(), vram_bytes: Some(34_208_743_424) },
            ]
        );
        assert_eq!(m.memory_bytes, Some(16_000_000 * 1024));
        assert_eq!(m.memory_text.as_deref(), Some("15 GB"));
        assert_eq!(m.board.as_deref(), Some("ASRock B850M Pro RS WiFi"));
        assert_eq!(m.distro.as_deref(), Some("Arch Linux"));
        assert_eq!(m.kernel.as_deref(), Some("7.3.5-2-cachyos"));
        assert_eq!(m.hostname.as_deref(), Some("equipo"));
        assert_eq!(m.uptime_seconds, Some(11_520));
        assert_eq!(m.compositor, None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn an_empty_machine_is_all_null() {
        let root = tree("empty");
        let m = read_from(&root);
        assert_eq!(m, Machine::default());
        let _ = fs::remove_dir_all(root);
    }
}
