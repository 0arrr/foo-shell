//! Historial de lanzamientos: cuántas veces y cuándo se lanzó cada aplicación. La búsqueda lo
//! usa para subir lo que más se usa.
//!
//! Se guarda en `$XDG_STATE_HOME/foo/launcher.json` (o `~/.local/state/foo/launcher.json`);
//! `FOO_STATE_DIR` cambia la carpeta.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Cuántas aplicaciones se recuerdan como máximo; al pasarse se olvidan las más viejas.
const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Entry {
    pub count: u32,
    /// Último lanzamiento, en segundos desde 1970.
    pub last: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    pub launches: BTreeMap<String, Entry>,
}

/// Ruta del archivo del historial.
pub fn path() -> PathBuf {
    let dir = std::env::var_os("FOO_STATE_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_STATE_HOME").map(|d| PathBuf::from(d).join("foo")))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state/foo")))
        .unwrap_or_else(|| PathBuf::from(".local/state/foo"));
    dir.join("launcher.json")
}

/// Segundos desde 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl History {
    pub fn load() -> Self {
        Self::load_from(&path())
    }

    /// Lee el historial. Si no existe o está roto, empieza de cero: no vale la pena fallar
    /// por esto.
    pub fn load_from(file: &Path) -> Self {
        fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// Anota un lanzamiento.
    pub fn record(&mut self, id: &str, at: u64) {
        let entry = self.launches.entry(id.to_string()).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.last = at;
        while self.launches.len() > MAX_ENTRIES {
            let oldest = self.launches.iter().min_by_key(|(_, e)| e.last).map(|(k, _)| k.clone());
            match oldest {
                Some(key) => self.launches.remove(&key),
                None => break,
            };
        }
    }

    /// Guarda el historial de forma atómica (archivo temporal + rename).
    pub fn save_to(&self, file: &Path) -> io::Result<()> {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        text.push('\n');
        let tmp = file.with_extension("json.tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, file)
    }
}

/// Anota en el archivo por defecto que se lanzó `id` ahora.
pub fn record_launch(id: &str) -> io::Result<()> {
    let file = path();
    let mut history = History::load_from(&file);
    history.record(id, now());
    history.save_to(&file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-history-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("launcher.json")
    }

    #[test]
    fn records_counts_and_time() {
        let mut h = History::default();
        h.record("a.desktop", 100);
        h.record("a.desktop", 250);
        h.record("b.desktop", 300);
        assert_eq!(h.launches["a.desktop"], Entry { count: 2, last: 250 });
        assert_eq!(h.launches["b.desktop"], Entry { count: 1, last: 300 });
    }

    #[test]
    fn saves_and_loads_back() {
        let file = temp("ida-y-vuelta");
        let mut h = History::default();
        h.record("a.desktop", 100);
        h.save_to(&file).unwrap();
        assert_eq!(History::load_from(&file), h);
    }

    #[test]
    fn missing_or_broken_file_starts_empty() {
        assert_eq!(History::load_from(&temp("falta")), History::default());
        let broken = temp("roto");
        fs::create_dir_all(broken.parent().unwrap()).unwrap();
        fs::write(&broken, "{ no es json").unwrap();
        assert_eq!(History::load_from(&broken), History::default());
    }

    #[test]
    fn forgets_the_oldest_when_full() {
        let mut h = History::default();
        for i in 0..MAX_ENTRIES + 5 {
            h.record(&format!("app{i}.desktop"), i as u64);
        }
        assert_eq!(h.launches.len(), MAX_ENTRIES);
        assert!(!h.launches.contains_key("app0.desktop"));
        assert!(h.launches.contains_key(&format!("app{}.desktop", MAX_ENTRIES + 4)));
    }
}
