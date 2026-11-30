//! Elegir el dispositivo donde escribir la ISO. Es la parte donde un error borra datos de verdad,
//! así que las reglas son estrictas:
//!
//! - **Solo discos extraíbles** (`RM=1` o conectados por USB), de escritura permitida.
//! - **Nunca un disco del sistema**: si alguna de sus particiones (o lo que hay arriba de ellas:
//!   LVM, cifrado) está montada en `/`, `/boot`, `/efi`, `/home`, `/usr`, `/var`, `/etc`, `/nix` o es
//!   swap, se descarta.
//! - **Nunca se elige solo**: con una lista, se elige uno; con `--yes`, hace falta `--device`.
//! - Un dispositivo de bucle (`/dev/loopN`) solo se acepta si se lo nombra con `--device`: sirve
//!   para probar sin un pendrive y no aparece en la lista.

use std::collections::HashMap;

use foo_i18n::Localizer;

use crate::runner::{Cmd, Runner};

/// Una fila de `lsblk -P`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dev {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub kind: String,
    pub removable: bool,
    pub transport: String,
    pub model: String,
    pub parent: String,
    pub mount: String,
    pub readonly: bool,
    /// El sistema de archivos (`ext4`, `ntfs`...), o `LVM2_member`, `crypto_LUKS`... si lo hay.
    pub fstype: String,
    pub label: String,
}

/// Un disco que se puede elegir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: String,
    pub size: u64,
    pub model: String,
    pub transport: String,
    /// Dónde está montado lo que tiene (se desmonta antes de escribir), del más adentro al más afuera.
    pub mounts: Vec<String>,
}

impl Candidate {
    /// «/dev/sdb  14.9 GiB  SanDisk Ultra (usb)».
    pub fn describe(&self) -> String {
        let model = if self.model.trim().is_empty() {
            t!("installer-disk-unnamed")
        } else {
            self.model.trim().to_string()
        };
        let via = if self.transport.is_empty() { String::new() } else { format!(" ({})", self.transport) };
        format!("{}  {}  {model}{via}", self.path, human(self.size))
    }
}

pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Los pares `CLAVE="valor"` de una línea de `lsblk -P` (los valores pueden tener espacios).
fn pairs(line: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = line.trim();
    while let Some(eq) = rest.find("=\"") {
        let key = rest[..eq].trim().to_string();
        let after = &rest[eq + 2..];
        let Some(end) = after.find('"') else { break };
        // lsblk escapa las comillas del valor como \x22: no hay comillas adentro.
        map.insert(key, after[..end].to_string());
        rest = after[end + 1..].trim_start();
    }
    map
}

/// Los `\xNN` que escapa `lsblk` (un espacio es `\x20`).
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'x') {
            let hex: String = chars.clone().skip(1).take(2).collect();
            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                out.push(byte as char);
                for _ in 0..3 {
                    chars.next();
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// La salida de `lsblk -P -b -o NAME,PATH,SIZE,TYPE,RM,TRAN,MODEL,PKNAME,MOUNTPOINT,RO`.
pub fn parse_lsblk(text: &str) -> Vec<Dev> {
    text.lines()
        .map(pairs)
        .filter(|p| p.contains_key("NAME"))
        .map(|p| {
            let get = |k: &str| p.get(k).map(|v| unescape(v)).unwrap_or_default();
            Dev {
                name: get("NAME"),
                path: get("PATH"),
                size: get("SIZE").parse().unwrap_or(0),
                kind: get("TYPE"),
                removable: get("RM") == "1",
                transport: get("TRAN"),
                model: get("MODEL"),
                parent: get("PKNAME"),
                mount: get("MOUNTPOINT"),
                readonly: get("RO") == "1",
                fstype: get("FSTYPE"),
                label: get("LABEL"),
            }
        })
        .collect()
}

/// Lo que lista `lsblk` ahora.
pub fn list(runner: &mut dyn Runner) -> Result<Vec<Dev>, String> {
    let cmd = Cmd::new(
        "lsblk",
        &["-P", "-b", "-o", "NAME,PATH,SIZE,TYPE,RM,TRAN,MODEL,PKNAME,MOUNTPOINT,RO,FSTYPE,LABEL"],
    );
    match runner.output(&cmd) {
        Ok((0, text)) => Ok(parse_lsblk(&text)),
        Ok((code, _)) => Err(t!("installer-lsblk-failed", code = code)),
        Err(e) => Err(t!("installer-lsblk-cannot-run", error = e.to_string())),
    }
}

/// ¿Es un punto de montaje del sistema (que no se puede desmontar sin dejarlo roto)? `/`, `/home`,
/// la swap y todo lo que está adentro de `/boot`, `/efi`, `/usr`, `/var`, `/etc` y `/nix`. Una carpeta
/// de tu casa (`/home/yo/pen`) o de `/media` y `/mnt` no lo es: ahí se monta un pendrive.
fn is_system_mount(mount: &str) -> bool {
    mount == "[SWAP]"
        || mount == "/"
        || mount == "/home"
        || ["/boot", "/efi", "/usr", "/var", "/etc", "/nix"]
            .iter()
            .any(|p| mount == *p || mount.starts_with(&format!("{p}/")))
}

/// Todos los dispositivos que cuelgan de `name` (particiones, LVM, cifrado...), de cualquier nivel.
fn descendants<'a>(devs: &'a [Dev], name: &str) -> Vec<&'a Dev> {
    let mut found: Vec<&Dev> = Vec::new();
    let mut frontier = vec![name.to_string()];
    while let Some(parent) = frontier.pop() {
        for d in devs.iter().filter(|d| d.parent == parent) {
            if !found.iter().any(|f| f.name == d.name) {
                found.push(d);
                frontier.push(d.name.clone());
            }
        }
    }
    found
}

/// Mira un disco: sus puntos de montaje, o por qué no se puede usar.
fn inspect(devs: &[Dev], disk: &Dev) -> Result<Candidate, String> {
    let below = descendants(devs, &disk.name);
    let mut mounts: Vec<String> = std::iter::once(disk.mount.as_str())
        .chain(below.iter().map(|d| d.mount.as_str()))
        .filter(|m| !m.is_empty())
        .map(String::from)
        .collect();
    if let Some(system) = mounts.iter().find(|m| is_system_mount(m)) {
        return Err(t!("installer-disk-system", disk = disk.path.as_str(), mount = system.as_str()));
    }
    // Los más profundos primero: así se desmontan en orden.
    mounts.sort_by_key(|m| std::cmp::Reverse(m.matches('/').count()));
    mounts.dedup();
    Ok(Candidate {
        path: disk.path.clone(),
        size: disk.size,
        model: disk.model.clone(),
        transport: disk.transport.clone(),
        mounts,
    })
}

/// Los discos que se pueden elegir de una lista: extraíbles, de escritura, que no sean del sistema.
pub fn candidates(devs: &[Dev]) -> Vec<Candidate> {
    devs.iter()
        .filter(|d| d.kind == "disk" && !d.readonly && d.size > 0 && (d.removable || d.transport == "usb"))
        .filter_map(|d| inspect(devs, d).ok())
        .collect()
}

/// El dispositivo que la persona nombró: tiene que cumplir las mismas reglas (y puede ser uno de
/// bucle, que no aparece en la lista) y alcanzar para la ISO.
pub fn check_explicit(devs: &[Dev], path: &str, needed: u64) -> Result<Candidate, String> {
    let disk = devs
        .iter()
        .find(|d| d.path == path && (d.kind == "disk" || d.kind == "loop"))
        .ok_or_else(|| t!("installer-usb-not-a-disk", path = path))?;
    if disk.readonly {
        return Err(t!("installer-disk-read-only", path = path));
    }
    if disk.kind == "disk" && !(disk.removable || disk.transport == "usb") {
        return Err(t!("installer-usb-not-removable", path = path));
    }
    let candidate = inspect(devs, disk)?;
    if candidate.size < needed {
        let (size, needed) = (human(candidate.size), human(needed));
        return Err(t!("installer-usb-too-small", path = path, size = size, needed = needed));
    }
    Ok(candidate)
}

// ---- instalar el sistema (`fooos install`) ----
//
// Acá el disco **es** el que se borra, y suele ser uno fijo: las reglas son otras. Se puede elegir
// cualquier disco entero (no una partición ni uno de bucle), pero **nunca uno que esté en uso**.

/// Un disco donde instalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub path: String,
    pub size: u64,
    pub model: String,
    pub transport: String,
    pub removable: bool,
    /// Qué tiene hoy: «ntfs, ext4», o vacío. Lo que se va a perder.
    pub contents: Vec<String>,
}

impl Target {
    pub fn describe(&self) -> String {
        self.describe_in(&foo_i18n::current())
    }

    /// Lo mismo en el idioma de `loc` (el asistente tiene el suyo).
    pub fn describe_in(&self, loc: &Localizer) -> String {
        let model = if self.model.trim().is_empty() {
            t!("installer-disk-unnamed" in loc)
        } else {
            self.model.trim().to_string()
        };
        let via = match (self.transport.is_empty(), self.removable) {
            (true, _) => String::new(),
            (false, true) => {
                format!(" {}", t!("installer-disk-via-removable" in loc, transport = &self.transport))
            }
            (false, false) => format!(" ({})", self.transport),
        };
        format!("{}  {}  {model}{via}", self.path, human(self.size))
    }

    /// «tiene ntfs, ext4» o «sin particiones».
    pub fn describe_contents(&self) -> String {
        self.describe_contents_in(&foo_i18n::current())
    }

    pub fn describe_contents_in(&self, loc: &Localizer) -> String {
        if self.contents.is_empty() {
            t!("installer-disk-empty" in loc)
        } else {
            t!("installer-disk-contents" in loc, list = self.contents.join(", "))
        }
    }
}

/// El nombre de la partición `n` de un disco: `/dev/sda` → `/dev/sda1`, pero `/dev/nvme0n1` →
/// `/dev/nvme0n1p1` (si el nombre del disco termina en un número se intercala una `p`).
pub fn partition_path(disk: &str, n: u32) -> String {
    if disk.chars().last().is_some_and(|c| c.is_ascii_digit()) {
        format!("{disk}p{n}")
    } else {
        format!("{disk}{n}")
    }
}

/// ¿Está en uso `disk`? Montado (él o lo que cuelga de él), swap activa, o volúmenes de LVM o cifrado
/// abiertos encima. Devuelve por qué.
fn in_use(devs: &[Dev], disk: &Dev) -> Option<String> {
    let below = descendants(devs, &disk.name);
    for d in std::iter::once(disk).chain(below.iter().copied()) {
        if !d.mount.is_empty() {
            return Some(t!("installer-disk-mounted", device = d.path.as_str(), mount = d.mount.as_str()));
        }
    }
    let volume = below
        .iter()
        .find(|d| matches!(d.kind.as_str(), "lvm" | "crypt" | "dm" | "md" | "raid0" | "raid1"))?;
    let (path, kind, name) = (disk.path.as_str(), volume.kind.as_str(), volume.name.as_str());
    Some(t!("installer-disk-active-volume", disk = path, kind = kind, name = name))
}

fn target_of(devs: &[Dev], disk: &Dev) -> Target {
    let mut contents: Vec<String> = descendants(devs, &disk.name)
        .iter()
        .filter(|d| d.kind == "part" && !d.fstype.is_empty())
        .map(|d| {
            if d.label.is_empty() {
                d.fstype.clone()
            } else {
                t!("installer-disk-fs-label", fstype = d.fstype.as_str(), label = d.label.as_str())
            }
        })
        .collect();
    if contents.is_empty() && !disk.fstype.is_empty() {
        contents.push(disk.fstype.clone());
    }
    Target {
        path: disk.path.clone(),
        size: disk.size,
        model: disk.model.clone(),
        transport: disk.transport.clone(),
        removable: disk.removable || disk.transport == "usb",
        contents,
    }
}

/// Los discos donde se puede instalar: enteros, de escritura, del tamaño mínimo y sin nada en uso.
pub fn install_targets(devs: &[Dev], min_size: u64) -> Vec<Target> {
    devs.iter()
        .filter(|d| d.kind == "disk" && !d.readonly && d.size >= min_size && in_use(devs, d).is_none())
        .map(|d| target_of(devs, d))
        .collect()
}

/// El disco que la persona nombró: tiene que ser un disco entero, de escritura, sin uso y del
/// tamaño mínimo.
pub fn check_install_disk(devs: &[Dev], path: &str, min_size: u64) -> Result<Target, String> {
    let disk = devs
        .iter()
        .find(|d| d.path == path && d.kind == "disk")
        .ok_or_else(|| t!("installer-install-not-a-disk", path = path))?;
    if disk.readonly {
        return Err(t!("installer-disk-read-only", path = path));
    }
    if let Some(why) = in_use(devs, disk) {
        return Err(t!("installer-disk-in-use", reason = why));
    }
    if disk.size < min_size {
        let (size, needed) = (human(disk.size), human(min_size));
        return Err(t!("installer-disk-too-small", path = path, size = size, needed = needed));
    }
    Ok(target_of(devs, disk))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(name: &str, kind: &str, rm: bool, tran: &str, parent: &str, mount: &str) -> Dev {
        // Las pruebas miran los textos en español.
        foo_i18n::set_language("es");
        Dev {
            name: name.into(),
            path: format!("/dev/{name}"),
            size: 16_000_000_000,
            kind: kind.into(),
            removable: rm,
            transport: tran.into(),
            model: "Modelo X".into(),
            parent: parent.into(),
            mount: mount.into(),
            readonly: false,
            fstype: String::new(),
            label: String::new(),
        }
    }

    /// Una máquina típica: un NVMe con el sistema y un pendrive con una partición montada.
    fn machine() -> Vec<Dev> {
        vec![
            dev("nvme0n1", "disk", false, "nvme", "", ""),
            dev("nvme0n1p1", "part", false, "", "nvme0n1", "/boot"),
            dev("nvme0n1p2", "part", false, "", "nvme0n1", "/"),
            dev("sda", "disk", true, "usb", "", ""),
            dev("sda1", "part", true, "", "sda", "/run/media/yo/PEN"),
            dev("sdb", "disk", false, "sata", "", ""),
            dev("sdb1", "part", false, "", "sdb", "/mnt/datos"),
            dev("loop0", "loop", false, "", "", ""),
        ]
    }

    #[test]
    fn lsblk_output_is_parsed_including_names_with_spaces_and_escapes() {
        let text = concat!(
            "NAME=\"sda\" PATH=\"/dev/sda\" SIZE=\"15931539456\" TYPE=\"disk\" RM=\"1\" TRAN=\"usb\" MODEL=\"SanDisk\\x20Ultra\" PKNAME=\"\" MOUNTPOINT=\"\" RO=\"0\"\n",
            "NAME=\"sda1\" PATH=\"/dev/sda1\" SIZE=\"15930490880\" TYPE=\"part\" RM=\"1\" TRAN=\"\" MODEL=\"\" PKNAME=\"sda\" MOUNTPOINT=\"/run/media/yo/mi pen\" RO=\"0\"\n",
            "basura sin formato\n",
        );
        let devs = parse_lsblk(text);
        assert_eq!(devs.len(), 2);
        assert_eq!(
            (devs[0].path.as_str(), devs[0].size, devs[0].model.as_str()),
            ("/dev/sda", 15931539456, "SanDisk Ultra")
        );
        assert!(devs[0].removable && devs[0].transport == "usb" && !devs[0].readonly);
        assert_eq!((devs[1].parent.as_str(), devs[1].mount.as_str()), ("sda", "/run/media/yo/mi pen"));
        assert!(parse_lsblk("").is_empty());
    }

    #[test]
    fn only_removable_non_system_disks_are_offered() {
        let c = candidates(&machine());
        assert_eq!(c.len(), 1, "{c:?}");
        assert_eq!(c[0].path, "/dev/sda");
        assert_eq!(c[0].mounts, ["/run/media/yo/PEN"], "se desmonta lo que tenga montado");
        assert!(
            c[0].describe().contains("/dev/sda")
                && c[0].describe().contains("usb")
                && c[0].describe().contains("Modelo X")
        );
        // Ni el NVMe del sistema, ni un disco SATA fijo, ni el de bucle.
        assert!(candidates(&machine()).iter().all(|c| c.path == "/dev/sda"));
    }

    #[test]
    fn a_usb_disk_holding_the_system_is_never_offered_or_accepted() {
        // Se arrancó desde un pendrive o un disco USB: ahí está `/`.
        let mut devs = vec![
            dev("sdc", "disk", true, "usb", "", ""),
            dev("sdc1", "part", true, "", "sdc", "/"),
            dev("sdc2", "part", true, "", "sdc", "/boot/efi"),
        ];
        assert!(candidates(&devs).is_empty());
        assert!(check_explicit(&devs, "/dev/sdc", 1).unwrap_err().contains("disco del sistema"));
        // Aunque `/` esté en LVM o cifrado sobre la partición del pendrive.
        devs = vec![
            dev("sdc", "disk", true, "usb", "", ""),
            dev("sdc1", "part", true, "", "sdc", ""),
            dev("cryptroot", "crypt", true, "", "sdc1", ""),
            dev("vg-root", "lvm", true, "", "cryptroot", "/"),
        ];
        assert!(candidates(&devs).is_empty(), "lo que está encima también cuenta");
        // Swap, /home, /var, /usr, /etc y /nix.
        for mount in ["[SWAP]", "/home", "/var", "/usr", "/etc", "/nix", "/boot", "/efi", "/var/lib"] {
            let devs =
                vec![dev("sdd", "disk", true, "usb", "", ""), dev("sdd1", "part", true, "", "sdd", mount)];
            assert!(candidates(&devs).is_empty(), "{mount}");
        }
        // Un pendrive montado en una carpeta de tu casa o en /media no es del sistema.
        for mount in ["/home/yo/pen", "/media/yo/PEN", "/mnt/x", "/run/media/yo/PEN"] {
            let devs =
                vec![dev("sdd", "disk", true, "usb", "", ""), dev("sdd1", "part", true, "", "sdd", mount)];
            assert_eq!(candidates(&devs).len(), 1, "{mount}");
        }
    }

    #[test]
    fn mounts_are_unmounted_deepest_first_and_read_only_or_empty_disks_are_skipped() {
        let devs = vec![
            dev("sde", "disk", true, "usb", "", ""),
            dev("sde1", "part", true, "", "sde", "/mnt/a"),
            dev("sde2", "part", true, "", "sde", "/mnt/a/b/c"),
        ];
        assert_eq!(candidates(&devs)[0].mounts, ["/mnt/a/b/c", "/mnt/a"]);
        let mut ro = dev("sdf", "disk", true, "usb", "", "");
        ro.readonly = true;
        let mut empty = dev("sdg", "disk", true, "usb", "", "");
        empty.size = 0; // un lector de tarjetas sin tarjeta
        assert!(candidates(&[ro, empty]).is_empty());
    }

    #[test]
    fn a_named_device_follows_the_same_rules_and_must_fit_the_iso() {
        let devs = machine();
        assert_eq!(check_explicit(&devs, "/dev/sda", 1_300_000_000).unwrap().path, "/dev/sda");
        // Una partición, uno que no existe, un disco fijo.
        assert!(check_explicit(&devs, "/dev/sda1", 1).unwrap_err().contains("no es un disco"));
        assert!(check_explicit(&devs, "/dev/sdz", 1).is_err());
        assert!(check_explicit(&devs, "/dev/sdb", 1).unwrap_err().contains("solo escribe en pendrives"));
        assert!(check_explicit(&devs, "/dev/nvme0n1", 1).is_err());
        // Muy chico.
        let small = check_explicit(&devs, "/dev/sda", 32_000_000_000).unwrap_err();
        assert!(small.contains("mide") && small.contains("necesita"), "{small}");
        // El de bucle, solo si se lo nombra: sirve para probar sin un pendrive.
        assert_eq!(check_explicit(&devs, "/dev/loop0", 1).unwrap().path, "/dev/loop0");
        // De solo lectura.
        let mut ro = machine();
        ro[3].readonly = true;
        assert!(check_explicit(&ro, "/dev/sda", 1).unwrap_err().contains("solo lectura"));
    }

    #[test]
    fn sizes_are_shown_in_binary_units() {
        assert_eq!(human(0), "0 B");
        assert_eq!(human(1023), "1023 B");
        assert_eq!(human(1024), "1.0 KiB");
        assert_eq!(human(1_317_568_512), "1.2 GiB");
        assert_eq!(human(16_000_000_000), "14.9 GiB");
    }

    fn with_fs(mut d: Dev, fstype: &str, label: &str) -> Dev {
        d.fstype = fstype.into();
        d.label = label.into();
        d
    }

    #[test]
    fn partition_names_follow_the_kernel_rules() {
        assert_eq!(partition_path("/dev/sda", 1), "/dev/sda1");
        assert_eq!(partition_path("/dev/vdb", 2), "/dev/vdb2");
        assert_eq!(partition_path("/dev/nvme0n1", 1), "/dev/nvme0n1p1");
        assert_eq!(partition_path("/dev/mmcblk0", 2), "/dev/mmcblk0p2");
        assert_eq!(partition_path("/dev/loop0", 1), "/dev/loop0p1");
    }

    #[test]
    fn only_idle_whole_disks_of_enough_size_can_be_installed_on_and_their_contents_are_shown() {
        const GIB: u64 = 1 << 30;
        let mut big = dev("vdb", "disk", false, "", "", "");
        big.size = 40 * GIB;
        let mut part = with_fs(dev("vdb1", "part", false, "", "vdb", ""), "ntfs", "Windows");
        part.size = 30 * GIB;
        let part2 = with_fs(dev("vdb2", "part", false, "", "vdb", ""), "ext4", "");
        let mut small = dev("vdc", "disk", false, "", "", "");
        small.size = 8 * GIB;
        let mut live = dev("sr0", "rom", true, "sata", "", "/run/archiso/bootmnt");
        live.size = 1 << 30;
        let mut system = dev("vda", "disk", false, "", "", "");
        system.size = 100 * GIB;
        let system_part = dev("vda1", "part", false, "", "vda", "/");
        let devs =
            vec![big, part, part2, small, live, system, system_part, dev("loop0", "loop", false, "", "", "")];
        let found = install_targets(&devs, 20 * GIB);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].path, "/dev/vdb");
        assert_eq!(found[0].contents, ["ntfs «Windows»", "ext4"]);
        assert_eq!(found[0].describe_contents(), "tiene: ntfs «Windows», ext4");
        assert!(found[0].describe().contains("/dev/vdb"));
        // Nombrado: vale el libre; no el que tiene el sistema, ni una partición, ni uno chico, ni el de bucle.
        assert!(check_install_disk(&devs, "/dev/vdb", 20 * GIB).is_ok());
        assert!(check_install_disk(&devs, "/dev/vda", 20 * GIB).unwrap_err().contains("montado en /"));
        assert!(check_install_disk(&devs, "/dev/vdb1", 20 * GIB).unwrap_err().contains("disco entero"));
        assert!(check_install_disk(&devs, "/dev/vdc", 20 * GIB)
            .unwrap_err()
            .contains("hacen falta al menos"));
        assert!(check_install_disk(&devs, "/dev/loop0", 1).is_err());
        assert!(check_install_disk(&devs, "/dev/nada", 1).is_err());
        // Un disco vacío lo dice.
        let empty = vec![{
            let mut d = dev("vdz", "disk", false, "", "", "");
            d.size = 30 * GIB;
            d
        }];
        assert!(install_targets(&empty, GIB)[0].describe_contents().contains("no se ven particiones"));
    }

    #[test]
    fn a_disk_with_active_swap_or_volumes_or_a_mounted_child_is_refused() {
        const GIB: u64 = 1 << 30;
        let disk = |name: &str| {
            let mut d = dev(name, "disk", false, "", "", "");
            d.size = 40 * GIB;
            d
        };
        // Swap activa en una partición.
        let devs = vec![disk("vdb"), dev("vdb1", "part", false, "", "vdb", "[SWAP]")];
        assert!(check_install_disk(&devs, "/dev/vdb", GIB).unwrap_err().contains("[SWAP]"));
        // LVM abierto encima de una partición (sin montar todavía).
        let devs = vec![
            disk("vdb"),
            dev("vdb1", "part", false, "", "vdb", ""),
            dev("vg-root", "lvm", false, "", "vdb1", ""),
        ];
        assert!(check_install_disk(&devs, "/dev/vdb", GIB).unwrap_err().contains("volumen activo"));
        // Cifrado abierto.
        let devs = vec![
            disk("vdb"),
            dev("vdb1", "part", false, "", "vdb", ""),
            dev("luks", "crypt", false, "", "vdb1", ""),
        ];
        assert!(check_install_disk(&devs, "/dev/vdb", GIB).is_err());
        // Una partición montada en cualquier lado (un pendrive de datos, por ejemplo).
        let devs = vec![disk("vdb"), dev("vdb1", "part", false, "", "vdb", "/mnt/datos")];
        assert!(check_install_disk(&devs, "/dev/vdb", GIB).unwrap_err().contains("/mnt/datos"));
        assert!(install_targets(&devs, GIB).is_empty());
    }
}
