//! Uso por proceso (los que más CPU y memoria usan), de `/proc/<pid>/stat` y `statm`.
//!
//! Recorrer `/proc` entero cuesta (cientos de archivos), así que no se hace en cada medición de
//! [`crate::stats`]: solo cuando alguien lo pide (el panel de recursos abierto, o `foo stats
//! --processes`). La CPU de un proceso, como la total, se mide **entre dos lecturas**: el
//! porcentaje es de un núcleo (como `top`: un proceso con varios hilos puede pasar de 100).
//! Decisiones: `docs/adr/0032-mas-recursos.md`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Dos pedidos más juntos que esto comparten la medición.
const MIN_WINDOW: Duration = Duration::from_millis(500);

/// Cuántos procesos se informan de cada lista, como máximo.
pub const TOP: usize = 5;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Process {
    pub pid: u32,
    /// El nombre del programa (hasta 15 caracteres, como lo da el kernel).
    pub name: String,
    /// Uso de CPU en porcentaje de **un** núcleo (puede pasar de 100 con varios hilos).
    pub cpu_percent: f64,
    /// Memoria residente, en KiB.
    pub memory_kb: u64,
}

/// Los procesos que más CPU y los que más memoria usan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Top {
    pub cpu: Vec<Process>,
    pub memory: Vec<Process>,
}

/// El nombre y los ticks de CPU (`utime + stime`) de una línea de `/proc/<pid>/stat`. El nombre va
/// entre paréntesis y puede tener espacios y hasta paréntesis: se corta en el **último** `)`.
fn parse_stat(line: &str) -> Option<(String, u64)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    if close <= open {
        return None;
    }
    let name = line[open + 1..close].to_string();
    // Después del nombre: estado (campo 3), ppid (4)... utime es el campo 14 y stime el 15.
    let rest: Vec<&str> = line[close + 1..].split_whitespace().collect();
    let utime: u64 = rest.get(11)?.parse().ok()?;
    let stime: u64 = rest.get(12)?.parse().ok()?;
    Some((name, utime + stime))
}

/// Páginas residentes de `/proc/<pid>/statm` (el segundo campo).
fn parse_statm(text: &str) -> Option<u64> {
    text.split_whitespace().nth(1)?.parse().ok()
}

/// El tamaño de página en KiB (4 en casi todo; 16 o 64 en algunos ARM). Se pregunta una vez.
fn page_kb() -> u64 {
    static PAGE: OnceLock<u64> = OnceLock::new();
    *PAGE.get_or_init(|| {
        Command::new("getconf")
            .arg("PAGESIZE")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|t| t.trim().parse::<u64>().ok())
            .filter(|b| *b >= 1024)
            .map_or(4, |b| b / 1024)
    })
}

/// La suma de los ticks de todos los núcleos (la fila `cpu` de `/proc/stat`) y cuántos núcleos hay.
fn total_ticks(stat: &str) -> (u64, usize) {
    let mut total = 0;
    let mut cores = 0;
    for line in stat.lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("cpu") => total = fields.map_while(|f| f.parse::<u64>().ok()).take(8).sum(),
            Some(name) if name.starts_with("cpu") => cores += 1,
            _ => {}
        }
    }
    (total, cores.max(1))
}

/// Mide los procesos entre una lectura y la siguiente.
#[derive(Debug, Default)]
pub struct Sampler {
    previous: HashMap<u32, u64>,
    previous_total: u64,
    previous_at: Option<Instant>,
    last: Option<Top>,
}

impl Sampler {
    pub fn new() -> Sampler {
        Sampler::default()
    }

    /// Lee `/proc` y devuelve los que más usan. La primera vez no hay con qué comparar y la CPU
    /// da 0 (la memoria sí).
    pub fn sample(&mut self) -> Top {
        self.sample_in(Path::new("/proc"), page_kb(), Instant::now(), TOP)
    }

    /// Como [`Sampler::sample`], sobre el árbol de `proc`, con el tamaño de página, la hora y la
    /// cantidad de cada lista pasados de afuera (para probar).
    pub fn sample_in(&mut self, proc: &Path, page_kb: u64, now: Instant, top: usize) -> Top {
        if let (Some(at), Some(last)) = (self.previous_at, &self.last) {
            if now.saturating_duration_since(at) < MIN_WINDOW {
                return last.clone();
            }
        }
        let (total, cores) = total_ticks(&fs::read_to_string(proc.join("stat")).unwrap_or_default());
        // Cuántos ticks de un solo núcleo pasaron: la base del porcentaje.
        let per_core = total.saturating_sub(self.previous_total) as f64 / cores as f64;
        let measuring = self.previous_at.is_some() && per_core > 0.0;

        let mut current: HashMap<u32, u64> = HashMap::new();
        let mut all: Vec<Process> = Vec::new();
        if let Ok(entries) = fs::read_dir(proc) {
            for entry in entries.flatten() {
                let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else {
                    continue;
                };
                let dir = entry.path();
                // Un proceso que terminó entre medio simplemente no está.
                let Some((name, ticks)) =
                    fs::read_to_string(dir.join("stat")).ok().as_deref().and_then(parse_stat)
                else {
                    continue;
                };
                let rss_pages =
                    fs::read_to_string(dir.join("statm")).ok().as_deref().and_then(parse_statm).unwrap_or(0);
                let cpu_percent = match (measuring, self.previous.get(&pid)) {
                    (true, Some(before)) => {
                        (ticks.saturating_sub(*before) as f64 / per_core * 100.0).min(cores as f64 * 100.0)
                    }
                    _ => 0.0,
                };
                current.insert(pid, ticks);
                all.push(Process { pid, name, cpu_percent, memory_kb: rss_pages * page_kb });
            }
        }

        let mut by_cpu: Vec<Process> = all.iter().filter(|p| p.cpu_percent > 0.0).cloned().collect();
        by_cpu.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent).then(a.pid.cmp(&b.pid)));
        by_cpu.truncate(top);
        for p in &mut by_cpu {
            p.cpu_percent = (p.cpu_percent * 10.0).round() / 10.0;
        }
        let mut by_memory: Vec<Process> = all.into_iter().filter(|p| p.memory_kb > 0).collect();
        by_memory.sort_by(|a, b| b.memory_kb.cmp(&a.memory_kb).then(a.pid.cmp(&b.pid)));
        by_memory.truncate(top);
        for p in &mut by_memory {
            p.cpu_percent = (p.cpu_percent * 10.0).round() / 10.0;
        }

        let result = Top { cpu: by_cpu, memory: by_memory };
        self.previous = current;
        self.previous_total = total;
        self.previous_at = Some(now);
        self.last = Some(result.clone());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_lines_with_odd_names_are_parsed() {
        // El nombre puede tener espacios y paréntesis: se corta en el último «)».
        let line =
            "1234 (Web Content (x)) S 1 1234 1234 0 -1 4194304 100 0 0 0 150 50 0 0 20 0 5 0 100 1000 200";
        assert_eq!(parse_stat(line), Some(("Web Content (x)".to_string(), 200)));
        assert_eq!(
            parse_stat("1 (init) S 0 1 1 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0 1 1 1"),
            Some(("init".into(), 10))
        );
        for bad in ["", "no es una línea", "1 (x", "1 x) S", "1 (x) S 1 2"] {
            assert_eq!(parse_stat(bad), None, "{bad:?}");
        }
        assert_eq!(parse_statm("1000 250 100 10 0 50 0"), Some(250));
        assert_eq!(parse_statm("1000"), None);
        assert_eq!(parse_statm(""), None);
    }

    #[test]
    fn total_ticks_sum_the_cpu_row_and_count_cores() {
        let stat = "cpu  100 0 50 800 50 0 0 0 0 0\ncpu0 50 0 25 400 25 0 0 0 0 0\ncpu1 50 0 25 400 25 0 0 0 0 0\nintr 1 2\n";
        assert_eq!(total_ticks(stat), (1000, 2));
        assert_eq!(total_ticks(""), (0, 1), "sin núcleos informados se cuenta uno");
        assert!(page_kb() >= 1);
    }

    /// Un `/proc` de mentira: cada proceso con su `stat` y su `statm`.
    fn fake_proc(name: &str, procs: &[(u32, &str, u64, u64)], total: u64) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-proc-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_proc(&dir, procs, total);
        dir
    }

    fn write_proc(dir: &Path, procs: &[(u32, &str, u64, u64)], total: u64) {
        // 2 núcleos: el total es la suma, repartido en partes iguales.
        fs::write(
            dir.join("stat"),
            format!(
                "cpu  {total} 0 0 0 0 0 0 0 0 0\ncpu0 {} 0 0 0 0 0 0 0 0 0\ncpu1 {} 0 0 0 0 0 0 0 0 0\n",
                total / 2,
                total / 2
            ),
        )
        .unwrap();
        for (pid, comm, ticks, rss) in procs {
            let p = dir.join(pid.to_string());
            fs::create_dir_all(&p).unwrap();
            fs::write(
                p.join("stat"),
                format!("{pid} ({comm}) S 1 1 1 0 -1 0 0 0 0 0 {ticks} 0 0 0 20 0 1 0 1 1 1"),
            )
            .unwrap();
            fs::write(p.join("statm"), format!("1000 {rss} 100 10 0 50 0")).unwrap();
        }
        // Cosas de /proc que no son procesos.
        fs::write(dir.join("meminfo"), "x").unwrap();
        fs::create_dir_all(dir.join("self")).unwrap();
    }

    #[test]
    fn the_busiest_and_the_biggest_are_found_between_two_readings() {
        let proc = fake_proc(
            "top",
            &[(10, "navegador", 100, 5000), (20, "compilador", 100, 2000), (30, "ocioso", 50, 100)],
            1000,
        );
        let mut sampler = Sampler::new();
        let t0 = Instant::now();
        // La primera lectura no tiene con qué comparar: sin CPU, pero con memoria.
        let first = sampler.sample_in(&proc, 4, t0, 5);
        assert!(first.cpu.is_empty());
        assert_eq!(
            first.memory.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["navegador", "compilador", "ocioso"]
        );
        assert_eq!(first.memory[0].memory_kb, 5000 * 4);
        // Pasa el tiempo: en la ventana, el total creció 400 ticks (2 núcleos: 200 por núcleo).
        // El compilador usó 150 ticks (75 % de un núcleo) y el navegador 50 (25 %).
        write_proc(
            &proc,
            &[(10, "navegador", 150, 5000), (20, "compilador", 250, 2500), (30, "ocioso", 50, 100)],
            1400,
        );
        let second = sampler.sample_in(&proc, 4, t0 + Duration::from_secs(1), 5);
        let cpu: Vec<(&str, f64)> = second.cpu.iter().map(|p| (p.name.as_str(), p.cpu_percent)).collect();
        assert_eq!(cpu, [("compilador", 75.0), ("navegador", 25.0)], "el ocioso no aparece");
        assert_eq!(second.memory[0].name, "navegador");
        assert_eq!(second.memory[1].memory_kb, 2500 * 4);
    }

    #[test]
    fn lists_are_cut_a_close_reading_is_shared_and_vanished_processes_do_not_break() {
        let many: Vec<(u32, String, u64, u64)> =
            (1..=9).map(|i| (i, format!("p{i}"), 10, 100 * i as u64)).collect();
        let refs: Vec<(u32, &str, u64, u64)> =
            many.iter().map(|(p, n, t, r)| (*p, n.as_str(), *t, *r)).collect();
        let proc = fake_proc("cut", &refs, 100);
        let mut sampler = Sampler::new();
        let t0 = Instant::now();
        let first = sampler.sample_in(&proc, 4, t0, 3);
        assert_eq!(first.memory.iter().map(|p| p.pid).collect::<Vec<_>>(), [9, 8, 7], "solo los 3 mayores");
        // Una lectura a menos de 0,5 s devuelve lo mismo.
        fs::remove_dir_all(proc.join("9")).unwrap();
        assert_eq!(sampler.sample_in(&proc, 4, t0 + Duration::from_millis(100), 3), first);
        // Después, el proceso que se fue ya no está, y uno con la carpeta a medias se saltea.
        fs::write(proc.join("8").join("stat"), "basura").unwrap();
        let later = sampler.sample_in(&proc, 4, t0 + Duration::from_secs(2), 3);
        assert_eq!(later.memory.iter().map(|p| p.pid).collect::<Vec<_>>(), [7, 6, 5]);
        // Sin /proc legible: listas vacías, sin pánico.
        let empty = Sampler::new().sample_in(&proc.join("no-existe"), 4, t0, 3);
        assert_eq!(empty, Top::default());
    }

    #[test]
    fn the_real_proc_has_at_least_this_process() {
        let mut sampler = Sampler::new();
        let top = sampler.sample();
        if top.memory.is_empty() {
            return; // sin /proc (otra plataforma)
        }
        assert!(top.memory.len() <= TOP && top.memory.windows(2).all(|w| w[0].memory_kb >= w[1].memory_kb));
        assert!(top.memory.iter().all(|p| p.pid > 0 && !p.name.is_empty()));
    }
}
