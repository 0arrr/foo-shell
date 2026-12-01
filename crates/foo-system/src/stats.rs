//! Uso de CPU y memoria, de `/proc` (`stat`, `meminfo`, `loadavg` y `uptime`), y del disco de `/`
//! (con `statvfs`).
//!
//! La CPU se mide entre dos lecturas: el porcentaje es cuánto del tiempo estuvieron ocupados los
//! núcleos **desde la lectura anterior**. Por eso hay un [`Sampler`], que se queda con la anterior;
//! `food` tiene uno y la CLI mide dos veces con una pausa. No se sondea en segundo plano: se mide
//! cuando alguien lo pide. Decisiones: `docs/adr/0028-calendario-cpu-y-memoria.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Dos pedidos más juntos que esto comparten la misma medición: con menos tiempo el porcentaje
/// sería puro ruido.
const MIN_WINDOW: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cpu {
    /// Uso total, de 0 a 100.
    pub percent: u32,
    /// Uso de cada núcleo, de 0 a 100.
    pub cores: Vec<u32>,
    /// Carga promedio de 1, 5 y 15 minutos.
    pub load: [f64; 3],
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    /// En KiB, como lo da el kernel.
    pub total_kb: u64,
    /// Lo que está en uso: el total menos lo disponible (la caché y los búferes cuentan como libres).
    pub used_kb: u64,
    /// Uso, de 0 a 100.
    pub percent: u32,
    pub swap_total_kb: u64,
    pub swap_used_kb: u64,
    /// Uso del swap, de 0 a 100 (0 si no hay).
    pub swap_percent: u32,
}

/// El uso del disco donde está `path` (por ahora siempre `/`), como lo cuenta `df`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disk {
    /// Se pudo leer.
    pub available: bool,
    /// El punto que se midió.
    pub path: String,
    /// Uso, de 0 a 100: lo usado sobre lo que puede usar una persona común (lo reservado para root
    /// no cuenta), igual que la columna `Use%` de `df`.
    pub percent: u32,
    pub used_bytes: u64,
    pub total_bytes: u64,
    /// Lo libre para una persona común (sin lo reservado para root).
    pub free_bytes: u64,
}

/// Un sensor de temperatura (de `/sys/class/hwmon`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    /// El chip que lo tiene (`coretemp`, `k10temp`, `nvme`, `amdgpu`...).
    pub chip: String,
    /// Qué mide (`Package id 0`, `Tctl`, `Composite`...); vacío si el chip no lo dice.
    pub label: String,
    /// Grados Celsius.
    pub celsius: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    /// Se pudo leer `/proc`.
    pub available: bool,
    pub cpu: Cpu,
    pub memory: Memory,
    /// La temperatura del procesador, si el equipo la informa.
    #[serde(default)]
    pub temperature: Option<f64>,
    /// La temperatura de la placa de video, si el equipo la informa por `hwmon` (`amdgpu`,
    /// `radeon` o `nouveau`; la propietaria de NVIDIA no pasa por ahí).
    #[serde(default)]
    pub gpu_temperature: Option<f64>,
    /// Todos los sensores de temperatura que informa el equipo.
    #[serde(default)]
    pub temperatures: Vec<Sensor>,
    /// El disco de `/`.
    #[serde(default)]
    pub disk: Disk,
    /// Segundos desde que arrancó el equipo (de `/proc/uptime`); 0 si no se pudo leer.
    #[serde(default)]
    pub uptime_seconds: u64,
}

/// La parte de `statvfs` que hace falta, en bloques de `fragment_size` bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FsCounts {
    pub fragment_size: u64,
    pub blocks: u64,
    /// Libres en total (lo reservado para root incluido).
    pub free: u64,
    /// Libres para una persona común.
    pub available: u64,
}

/// El uso del disco a partir de lo que da `statvfs`, con la cuenta de `df`.
pub fn disk_from_counts(path: &str, c: FsCounts) -> Disk {
    let total_bytes = c.blocks.saturating_mul(c.fragment_size);
    let used = c.blocks.saturating_sub(c.free.min(c.blocks));
    let used_bytes = used.saturating_mul(c.fragment_size);
    let free_bytes = c.available.saturating_mul(c.fragment_size);
    // `df` redondea para arriba: un disco con un byte usado no figura al 0 %.
    let usable = used.saturating_add(c.available);
    let percent = if usable == 0 { 0 } else { (used.saturating_mul(100).div_ceil(usable)).min(100) as u32 };
    Disk { available: c.blocks > 0, path: path.to_string(), percent, used_bytes, total_bytes, free_bytes }
}

/// Lee con `statvfs` el disco donde está `path`. No disponible si falla.
pub fn read_disk(path: &str) -> Disk {
    let unavailable = || Disk { path: path.to_string(), ..Disk::default() };
    let Ok(c_path) = std::ffi::CString::new(path) else { return unavailable() };
    let mut raw = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `c_path` es una cadena C válida y `raw` tiene lugar para un `statvfs`, que la llamada
    // llena entero cuando devuelve 0 (solo entonces se lee).
    let raw = unsafe {
        if libc::statvfs(c_path.as_ptr(), raw.as_mut_ptr()) != 0 {
            return unavailable();
        }
        raw.assume_init()
    };
    #[allow(clippy::unnecessary_cast)] // los tipos de `statvfs` cambian según la plataforma
    let counts = FsCounts {
        fragment_size: if raw.f_frsize > 0 { raw.f_frsize as u64 } else { raw.f_bsize as u64 },
        blocks: raw.f_blocks as u64,
        free: raw.f_bfree as u64,
        available: raw.f_bavail as u64,
    };
    disk_from_counts(path, counts)
}

/// Los segundos de `/proc/uptime` (`"12345.67 54321.00"`), redondeados para abajo.
pub fn parse_uptime(text: &str) -> u64 {
    text.split_whitespace()
        .next()
        .and_then(|w| w.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map_or(0, |v| v as u64)
}

/// Dónde están los sensores: `/sys/class/hwmon`, o `FOO_HWMON_DIR` para probar con un árbol simulado.
fn hwmon_root() -> PathBuf {
    std::env::var_os("FOO_HWMON_DIR").map_or_else(|| PathBuf::from("/sys/class/hwmon"), PathBuf::from)
}

fn read_text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|t| t.trim().to_string())
}

/// Los sensores de temperatura bajo `root` (un árbol `hwmon`): cada `tempN_input` está en milésimas
/// de grado. Se descartan los valores que no pueden ser (menos de 0 o más de 150 °C: un sensor que
/// no está conectado suele dar eso).
pub fn read_temperatures(root: &Path) -> Vec<Sensor> {
    let mut sensors = Vec::new();
    let mut chips: Vec<PathBuf> =
        fs::read_dir(root).map(|e| e.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    chips.sort();
    for chip in chips {
        let name = read_text(&chip.join("name")).unwrap_or_default();
        let mut inputs: Vec<(u32, PathBuf)> = fs::read_dir(&chip)
            .map(|e| {
                e.flatten()
                    .filter_map(|e| {
                        let file = e.file_name().into_string().ok()?;
                        let n = file.strip_prefix("temp")?.strip_suffix("_input")?.parse::<u32>().ok()?;
                        Some((n, e.path()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        inputs.sort();
        for (n, path) in inputs {
            let Some(milli) = read_text(&path).and_then(|t| t.parse::<f64>().ok()) else { continue };
            let celsius = (milli / 100.0).round() / 10.0;
            if !(0.0..=150.0).contains(&celsius) {
                continue;
            }
            let label = read_text(&chip.join(format!("temp{n}_label"))).unwrap_or_default();
            sensors.push(Sensor { chip: name.clone(), label, celsius });
        }
    }
    sensors
}

/// La temperatura del procesador entre los sensores: el que el fabricante marca como el del
/// paquete (`coretemp` «Package», `k10temp` «Tctl»/«Tdie») y, si no, el más caliente del chip del
/// procesador que haya.
pub fn cpu_temperature(sensors: &[Sensor]) -> Option<f64> {
    for (chip, labels) in
        [("coretemp", &["Package"][..]), ("k10temp", &["Tctl", "Tdie"]), ("zenpower", &["Tdie", "Tctl"])]
    {
        let of_chip: Vec<&Sensor> = sensors.iter().filter(|s| s.chip == chip).collect();
        if let Some(found) = of_chip.iter().find(|s| labels.iter().any(|l| s.label.starts_with(l))) {
            return Some(found.celsius);
        }
        if let Some(hottest) = of_chip.iter().map(|s| s.celsius).max_by(f64::total_cmp) {
            return Some(hottest);
        }
    }
    ["cpu_thermal", "cpu-thermal", "acpitz", "soc_thermal"]
        .iter()
        .find_map(|chip| sensors.iter().find(|s| s.chip == *chip).map(|s| s.celsius))
}

/// La temperatura de la placa de video: `edge` (o el primer sensor) del chip `amdgpu`, `radeon` o
/// `nouveau`.
pub fn gpu_temperature(sensors: &[Sensor]) -> Option<f64> {
    ["amdgpu", "radeon", "nouveau"].iter().find_map(|chip| {
        let of_chip: Vec<&Sensor> = sensors.iter().filter(|s| s.chip == *chip).collect();
        of_chip.iter().find(|s| s.label == "edge").or(of_chip.first()).map(|s| s.celsius)
    })
}

/// Los contadores de un núcleo: `(ocioso, total)`, en ticks.
type Ticks = (u64, u64);

/// Las filas `cpu` y `cpuN` de `/proc/stat`: la primera es el total y las demás, cada núcleo.
fn parse_stat(text: &str) -> Vec<Ticks> {
    text.lines()
        .filter(|l| l.starts_with("cpu"))
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            fields.next()?;
            let values: Vec<u64> = fields.map_while(|f| f.parse().ok()).collect();
            // user nice system idle iowait irq softirq steal: guest ya está dentro de user.
            let used = values.get(..8.min(values.len()))?;
            (used.len() >= 5).then(|| (used[3] + used[4], used.iter().sum()))
        })
        .collect()
}

fn percent_between(before: Ticks, after: Ticks) -> u32 {
    let total = after.1.saturating_sub(before.1);
    if total == 0 {
        return 0;
    }
    let idle = after.0.saturating_sub(before.0).min(total);
    (((total - idle) * 100 + total / 2) / total).min(100) as u32
}

fn parse_loadavg(text: &str) -> [f64; 3] {
    let mut load = [0.0; 3];
    for (slot, word) in load.iter_mut().zip(text.split_whitespace()) {
        *slot = word.parse().ok().filter(|v: &f64| v.is_finite()).unwrap_or(0.0);
    }
    load
}

fn percent_of(part: u64, total: u64) -> u32 {
    (part * 100 + total / 2).checked_div(total).map_or(0, |p| p.min(100) as u32)
}

fn parse_meminfo(text: &str) -> Option<Memory> {
    let field = |name: &str| -> Option<u64> {
        text.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    let total = field("MemTotal")?;
    // `MemAvailable` (kernel 3.14+) es lo que se puede usar sin usar swap; sin él, lo libre.
    let available =
        field("MemAvailable").or_else(|| Some(field("MemFree")? + field("Cached").unwrap_or(0)))?;
    let used = total.saturating_sub(available.min(total));
    let swap_total = field("SwapTotal").unwrap_or(0);
    let swap_used = swap_total.saturating_sub(field("SwapFree").unwrap_or(0).min(swap_total));
    Some(Memory {
        total_kb: total,
        used_kb: used,
        percent: percent_of(used, total),
        swap_total_kb: swap_total,
        swap_used_kb: swap_used,
        swap_percent: percent_of(swap_used, swap_total),
    })
}

/// Mide la CPU entre una lectura y la siguiente.
#[derive(Debug, Default)]
pub struct Sampler {
    previous: Option<(Instant, Vec<Ticks>)>,
    last: Option<Stats>,
}

impl Sampler {
    pub fn new() -> Sampler {
        Sampler::default()
    }

    /// Lee `/proc` y devuelve el estado. La primera vez no hay con qué comparar y la CPU da 0.
    pub fn sample(&mut self) -> Stats {
        let mut stats = self.sample_real();
        if stats.available {
            stats.temperatures = read_temperatures(&hwmon_root());
            stats.temperature = cpu_temperature(&stats.temperatures);
            stats.gpu_temperature = gpu_temperature(&stats.temperatures);
            stats.disk = read_disk("/");
            stats.uptime_seconds = parse_uptime(&fs::read_to_string("/proc/uptime").unwrap_or_default());
        }
        stats
    }

    fn sample_real(&mut self) -> Stats {
        self.sample_from(
            &fs::read_to_string("/proc/stat").unwrap_or_default(),
            &fs::read_to_string("/proc/meminfo").unwrap_or_default(),
            &fs::read_to_string("/proc/loadavg").unwrap_or_default(),
            Instant::now(),
        )
    }

    /// Como [`Sampler::sample`], con lo leído y la hora pasados de afuera (para probar).
    pub fn sample_from(&mut self, stat: &str, meminfo: &str, loadavg: &str, now: Instant) -> Stats {
        let Some(memory) = parse_meminfo(meminfo) else { return Stats::default() };
        let ticks = parse_stat(stat);
        if ticks.is_empty() {
            return Stats::default();
        }
        // Una medición muy reciente se reutiliza (solo se refresca la memoria): varios clientes
        // preguntando a la vez no tienen que achicar la ventana de medición.
        if let (Some((at, _)), Some(last)) = (&self.previous, &self.last) {
            if now.saturating_duration_since(*at) < MIN_WINDOW {
                return Stats {
                    memory,
                    cpu: Cpu { load: parse_loadavg(loadavg), ..last.cpu.clone() },
                    ..last.clone()
                };
            }
        }
        let (percent, cores) = match &self.previous {
            Some((_, before)) if before.len() == ticks.len() => (
                percent_between(before[0], ticks[0]),
                before[1..].iter().zip(&ticks[1..]).map(|(b, a)| percent_between(*b, *a)).collect(),
            ),
            // La primera lectura, o cambió la cantidad de núcleos (se prendió o apagó uno).
            _ => (0, vec![0; ticks.len() - 1]),
        };
        let stats = Stats {
            available: true,
            cpu: Cpu { percent, cores, load: parse_loadavg(loadavg) },
            memory,
            ..Stats::default()
        };
        self.previous = Some((now, ticks));
        self.last = Some(stats.clone());
        stats
    }
}

/// Mide una vez: lee, espera un poco y vuelve a leer (lo usa la CLI).
pub fn read() -> Stats {
    let mut sampler = Sampler::new();
    sampler.sample();
    std::thread::sleep(MIN_WINDOW);
    sampler.sample()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stat(rows: &[(u64, u64)]) -> String {
        // user=busy, idle=idle; el total es la suma de todas las filas de núcleo.
        let total_busy: u64 = rows.iter().map(|r| r.0).sum();
        let total_idle: u64 = rows.iter().map(|r| r.1).sum();
        let mut text = format!("cpu  {total_busy} 0 0 {total_idle} 0 0 0 0 0 0\n");
        for (i, (busy, idle)) in rows.iter().enumerate() {
            text += &format!("cpu{i} {busy} 0 0 {idle} 0 0 0 0 0 0\n");
        }
        text + "intr 1 2 3\nctxt 4\n"
    }

    const MEMINFO: &str = "MemTotal:       16000000 kB
MemFree:         2000000 kB
MemAvailable:    8000000 kB
Buffers:          100000 kB
Cached:          5000000 kB
SwapTotal:       4000000 kB
SwapFree:        3000000 kB
";

    /// Un árbol `hwmon` de mentira: `(chip, [(número, etiqueta, milésimas de grado)])`.
    type FakeSensor<'a> = (u32, Option<&'a str>, &'a str);

    fn fake_hwmon(name: &str, chips: &[(&str, &[FakeSensor])]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-hwmon-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (i, (chip, temps)) in chips.iter().enumerate() {
            let d = dir.join(format!("hwmon{i}"));
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("name"), format!("{chip}\n")).unwrap();
            for (n, label, value) in *temps {
                fs::write(d.join(format!("temp{n}_input")), format!("{value}\n")).unwrap();
                if let Some(l) = label {
                    fs::write(d.join(format!("temp{n}_label")), format!("{l}\n")).unwrap();
                }
            }
        }
        dir
    }

    #[test]
    fn temperatures_are_read_in_celsius_and_odd_sensors_are_dropped() {
        let root = fake_hwmon(
            "read",
            &[
                ("coretemp", &[(1, Some("Package id 0"), "61000"), (2, Some("Core 0"), "58500")]),
                ("nvme", &[(1, Some("Composite"), "41850"), (2, None, "-5000"), (3, None, "200000")]),
                ("raro", &[(1, None, "no es un número")]),
            ],
        );
        let sensors = read_temperatures(&root);
        let shown: Vec<(&str, &str, f64)> =
            sensors.iter().map(|s| (s.chip.as_str(), s.label.as_str(), s.celsius)).collect();
        assert_eq!(
            shown,
            [("coretemp", "Package id 0", 61.0), ("coretemp", "Core 0", 58.5), ("nvme", "Composite", 41.9)]
        );
        assert!(read_temperatures(&root.join("no-existe")).is_empty());
    }

    #[test]
    fn the_gpu_temperature_is_the_edge_sensor_of_the_known_chips() {
        let s = |chip: &str, label: &str, celsius: f64| Sensor {
            chip: chip.into(),
            label: label.into(),
            celsius,
        };
        let amd = [s("amdgpu", "junction", 80.0), s("amdgpu", "edge", 62.0), s("nvme", "Composite", 40.0)];
        assert_eq!(gpu_temperature(&amd), Some(62.0), "edge, no el más caliente");
        assert_eq!(gpu_temperature(&[s("nouveau", "", 55.0)]), Some(55.0), "sin etiqueta: el primero");
        assert_eq!(
            gpu_temperature(&[s("coretemp", "Package id 0", 60.0), s("nvme", "Composite", 40.0)]),
            None
        );
        assert_eq!(gpu_temperature(&[]), None);
    }

    #[test]
    fn the_cpu_temperature_prefers_the_package_sensor() {
        let s = |chip: &str, label: &str, celsius: f64| Sensor {
            chip: chip.into(),
            label: label.into(),
            celsius,
        };
        // Intel: el del paquete, no el más caliente de los núcleos.
        let intel = [
            s("nvme", "Composite", 70.0),
            s("coretemp", "Core 0", 80.0),
            s("coretemp", "Package id 0", 65.0),
        ];
        assert_eq!(cpu_temperature(&intel), Some(65.0));
        // AMD: Tctl; sin etiqueta conocida, el más caliente del chip.
        assert_eq!(cpu_temperature(&[s("k10temp", "Tctl", 55.0), s("k10temp", "Tccd1", 60.0)]), Some(55.0));
        assert_eq!(cpu_temperature(&[s("k10temp", "", 52.0), s("k10temp", "", 57.0)]), Some(57.0));
        // ARM o laptops sin chip de procesador: el de la zona térmica.
        assert_eq!(cpu_temperature(&[s("cpu_thermal", "", 48.0)]), Some(48.0));
        assert_eq!(cpu_temperature(&[s("acpitz", "", 44.0)]), Some(44.0));
        // Solo discos o placas de video: no hay temperatura del procesador.
        assert_eq!(cpu_temperature(&[s("nvme", "Composite", 40.0), s("amdgpu", "edge", 50.0)]), None);
        assert_eq!(cpu_temperature(&[]), None);
    }

    #[test]
    fn stat_lines_become_idle_and_total_ticks() {
        let ticks = parse_stat(&stat(&[(30, 70), (10, 90)]));
        assert_eq!(ticks, vec![(160, 200), (70, 100), (90, 100)]);
        // `iowait` cuenta como ocioso y `steal` como ocupado.
        assert_eq!(parse_stat("cpu 10 0 10 70 10 0 0 0 0 0\n"), [(80, 100)]);
        assert_eq!(parse_stat("cpu 10 0 10 70 0 0 0 10\n"), [(70, 100)]);
        assert!(parse_stat("").is_empty());
        assert!(parse_stat("cpu x y z\n").is_empty());
        assert!(parse_stat("intr 1 2 3\n").is_empty());
    }

    #[test]
    fn percent_is_the_busy_share_between_two_readings() {
        assert_eq!(percent_between((0, 0), (50, 100)), 50);
        assert_eq!(percent_between((100, 200), (100, 300)), 100, "nada ocioso en la ventana");
        assert_eq!(percent_between((100, 200), (200, 300)), 0, "todo ocioso");
        assert_eq!(percent_between((10, 10), (10, 10)), 0, "sin tiempo transcurrido");
        assert_eq!(percent_between((100, 100), (50, 90)), 0, "un contador que retrocede no rompe");
        assert_eq!(percent_between((0, 0), (1, 3)), 67);
    }

    #[test]
    fn memory_uses_available_and_handles_missing_fields() {
        let m = parse_meminfo(MEMINFO).unwrap();
        assert_eq!((m.total_kb, m.used_kb, m.percent), (16_000_000, 8_000_000, 50));
        assert_eq!((m.swap_total_kb, m.swap_used_kb, m.swap_percent), (4_000_000, 1_000_000, 25));
        // Sin MemAvailable: libre más caché. Sin swap: 0 %.
        let old = parse_meminfo("MemTotal: 1000 kB\nMemFree: 100 kB\nCached: 300 kB\n").unwrap();
        assert_eq!((old.used_kb, old.percent, old.swap_total_kb, old.swap_percent), (600, 60, 0, 0));
        // Valores raros: no pasan de 100 ni dan números negativos.
        let odd =
            parse_meminfo("MemTotal: 100 kB\nMemAvailable: 500 kB\nSwapTotal: 10 kB\nSwapFree: 99 kB\n")
                .unwrap();
        assert_eq!((odd.used_kb, odd.percent, odd.swap_used_kb), (0, 0, 0));
        assert!(parse_meminfo("").is_none());
        assert!(parse_meminfo("MemFree: 1 kB\n").is_none());
    }

    #[test]
    fn load_average_is_read_and_a_broken_one_is_zero() {
        assert_eq!(parse_loadavg("0.52 0.40 0.31 1/500 12345\n"), [0.52, 0.40, 0.31]);
        assert_eq!(parse_loadavg(""), [0.0; 3]);
        assert_eq!(parse_loadavg("a b c"), [0.0; 3]);
        assert_eq!(parse_loadavg("nan 1 2"), [0.0, 1.0, 2.0]);
    }

    #[test]
    fn the_sampler_measures_between_readings_and_shares_close_ones() {
        let t0 = Instant::now();
        let mut sampler = Sampler::new();
        // La primera vez no hay con qué comparar.
        let first = sampler.sample_from(&stat(&[(0, 0), (0, 0)]), MEMINFO, "1 2 3", t0);
        assert!(first.available);
        assert_eq!((first.cpu.percent, first.cpu.cores.clone()), (0, vec![0, 0]));
        // Un segundo después: el núcleo 0 ocupado 50 %, el 1 ocupado 100 %.
        let t1 = t0 + Duration::from_secs(1);
        let second = sampler.sample_from(&stat(&[(50, 50), (100, 0)]), MEMINFO, "1 2 3", t1);
        assert_eq!(second.cpu.cores, [50, 100]);
        assert_eq!(second.cpu.percent, 75);
        assert_eq!(second.memory.percent, 50);
        // Una consulta pegada a la anterior devuelve la misma medición (con la memoria al día).
        let closer = t1 + Duration::from_millis(100);
        let more_memory = MEMINFO.replace("MemAvailable:    8000000", "MemAvailable:    4000000");
        let again = sampler.sample_from(&stat(&[(51, 51), (101, 1)]), &more_memory, "9 9 9", closer);
        assert_eq!(again.cpu.cores, [50, 100], "misma ventana");
        assert_eq!(again.memory.percent, 75, "la memoria sí se actualiza");
        assert_eq!(again.cpu.load, [9.0, 9.0, 9.0]);
        // Cambia la cantidad de núcleos: se empieza de nuevo sin romperse.
        let t2 = t1 + Duration::from_secs(2);
        let three = sampler.sample_from(&stat(&[(0, 0), (0, 0), (0, 0)]), MEMINFO, "1 2 3", t2);
        assert_eq!((three.cpu.percent, three.cpu.cores.len()), (0, 3));
        // Sin /proc legible: no disponible, sin pánico.
        assert!(!sampler.sample_from("", "", "", t2 + Duration::from_secs(5)).available);
        assert!(!Sampler::new().sample_from(&stat(&[(1, 1)]), "", "", t0).available);
    }

    #[test]
    fn disk_usage_counts_like_df() {
        // 100 bloques de 4 KiB: 40 libres, de los que 10 son de root.
        let c = FsCounts { fragment_size: 4096, blocks: 100, free: 40, available: 30 };
        let d = disk_from_counts("/", c);
        assert!(d.available);
        assert_eq!(d.path, "/");
        assert_eq!((d.total_bytes, d.used_bytes, d.free_bytes), (409_600, 245_760, 122_880));
        // 60 usados sobre 60 + 30 que puede usar una persona: 66,7 % → 67 (para arriba, como df).
        assert_eq!(d.percent, 67);
        // Lleno hasta lo reservado: 100 %, no más.
        let full = disk_from_counts("/", FsCounts { fragment_size: 512, blocks: 100, free: 5, available: 0 });
        assert_eq!(full.percent, 100);
        // Vacío o raro: sin dividir por cero ni pasar de 100.
        let empty = disk_from_counts("/", FsCounts { fragment_size: 4096, blocks: 0, free: 0, available: 0 });
        assert_eq!((empty.available, empty.percent, empty.total_bytes), (false, 0, 0));
        let odd = disk_from_counts("/", FsCounts { fragment_size: 1, blocks: 10, free: 50, available: 50 });
        assert_eq!((odd.used_bytes, odd.percent), (0, 0));
    }

    #[test]
    fn the_real_root_disk_is_read() {
        let d = read_disk("/");
        assert!(d.available, "statvfs(\"/\") debería andar en cualquier Linux");
        assert!(d.total_bytes > 0 && d.used_bytes <= d.total_bytes && d.percent <= 100);
        assert!(!read_disk("/no/existe/esta/carpeta").available);
        assert!(!read_disk("con\0nulo").available);
    }

    #[test]
    fn uptime_is_read_in_whole_seconds() {
        assert_eq!(parse_uptime("12345.67 54321.00\n"), 12345);
        assert_eq!(parse_uptime("0.99 1.00"), 0);
        assert_eq!(parse_uptime(""), 0);
        assert_eq!(parse_uptime("-5 1"), 0);
        assert_eq!(parse_uptime("nan 1"), 0);
    }

    #[test]
    fn json_shape_adds_disk_and_uptime() {
        let stats = Stats {
            disk: disk_from_counts("/", FsCounts { fragment_size: 1, blocks: 100, free: 50, available: 50 }),
            uptime_seconds: 42,
            ..Stats::default()
        };
        let value = serde_json::to_value(&stats).unwrap();
        assert_eq!(
            value["disk"],
            serde_json::json!({
                "available": true, "path": "/", "percent": 50,
                "used_bytes": 50, "total_bytes": 100, "free_bytes": 50
            })
        );
        assert_eq!(value["uptime_seconds"], 42);
        // Lo que manda un `food` viejo, sin disco ni tiempo encendido.
        let old: Stats = serde_json::from_str(
            r#"{"available":true,"cpu":{"percent":1,"cores":[],"load":[0,0,0]},"memory":{"total_kb":1,"used_kb":0,"percent":0,"swap_total_kb":0,"swap_used_kb":0,"swap_percent":0}}"#,
        )
        .unwrap();
        assert_eq!((old.disk, old.uptime_seconds), (Disk::default(), 0));
    }

    #[test]
    fn the_real_proc_gives_sane_numbers() {
        let mut sampler = Sampler::new();
        let stats = sampler.sample();
        if !stats.available {
            return; // sin /proc (otra plataforma)
        }
        assert!(stats.memory.total_kb > 0 && stats.memory.percent <= 100);
        assert!(!stats.cpu.cores.is_empty() && stats.cpu.percent <= 100);
        assert!(stats.uptime_seconds > 0);
        assert!(stats.disk.available && stats.disk.path == "/");
    }
}
