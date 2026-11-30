//! Índice de archivos y carpetas para buscar desde el lanzador.
//!
//! Recorre las carpetas elegidas una vez y deja los nombres en memoria; buscar después es
//! instantáneo. No se guarda nada en disco. No sigue enlaces simbólicos, no entra en carpetas
//! ocultas (las que empiezan con punto) ni en las de dependencias y compilación
//! (`node_modules`, `target`...), y tiene tope de profundidad y de cantidad.

use std::fs;
use std::path::{Path, PathBuf};

use crate::history::now;
use crate::search::{fold, text_score};

/// Carpetas que no se recorren: dependencias y resultados de compilación.
const SKIP: &[&str] = &["node_modules", "target", "__pycache__", "venv", "site-packages"];

/// Cómo se arma el índice.
#[derive(Debug, Clone)]
pub struct Options {
    pub roots: Vec<PathBuf>,
    /// Cuántos niveles se baja desde cada raíz.
    pub max_depth: usize,
    /// Tope de entradas (archivos y carpetas); al llegar se deja de recorrer.
    pub max_entries: usize,
}

impl Options {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self { roots, max_depth: 10, max_entries: 300_000 }
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    folded: String,
    depth: usize,
    /// Carpeta que lo contiene (índice en [`Index::dirs`]).
    dir: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Index {
    pub entries: Vec<Entry>,
    /// Ruta de cada carpeta recorrida, relativa a su raíz, sin mayúsculas ni acentos. Las
    /// búsquedas también miran acá, para que `adr 0008` encuentre `adr/0008-launcher.md`.
    dirs: Vec<String>,
    /// Se llegó al tope de entradas y quedó algo sin recorrer.
    pub truncated: bool,
    /// Cuándo se armó, en segundos desde 1970.
    pub built_at: u64,
}

/// Recorre las raíces y arma el índice.
pub fn build(options: &Options) -> Index {
    let mut index = Index { built_at: now(), ..Index::default() };
    // Pila de (carpeta, profundidad, ruta relativa): recorrido sin recursión, así una jerarquía
    // muy honda no desborda la pila.
    let mut pending: Vec<(PathBuf, usize, usize)> = Vec::new();
    for root in options.roots.iter().rev() {
        index.dirs.push(String::new());
        pending.push((root.clone(), 0, index.dirs.len() - 1));
    }
    while let Some((dir, depth, dir_id)) = pending.pop() {
        let Ok(read) = fs::read_dir(&dir) else { continue };
        let mut children: Vec<_> = read.flatten().collect();
        children.sort_by_key(|e| e.file_name());
        for entry in children {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            // `file_type` no sigue los enlaces simbólicos: se saltean, y con eso no hay ciclos.
            let Ok(kind) = entry.file_type() else { continue };
            let is_dir = kind.is_dir();
            if !is_dir && !kind.is_file() {
                continue;
            }
            if index.entries.len() >= options.max_entries {
                index.truncated = true;
                return index;
            }
            let path = entry.path();
            let folded = fold(&name);
            // Una carpeta que se recorre lleva su ruta para los archivos de adentro.
            let child_dir = if is_dir && depth < options.max_depth && !SKIP.contains(&name.as_str()) {
                let parent = &index.dirs[dir_id];
                let relative = if parent.is_empty() { folded.clone() } else { format!("{parent}/{folded}") };
                index.dirs.push(relative);
                Some(index.dirs.len() - 1)
            } else {
                None
            };
            index.entries.push(Entry { folded, name, is_dir, depth, path: path.clone(), dir: dir_id });
            if let Some(id) = child_dir {
                pending.push((path, depth + 1, id));
            }
        }
    }
    index
}

/// Busca `query` y devuelve hasta `limit` entradas, de mejor a peor. Cada palabra tiene que
/// coincidir con el nombre o, con menos peso, con la ruta de la carpeta que lo contiene (`adr
/// 0008` encuentra `adr/0008-launcher.md`). Entre coincidencias parecidas gana lo que está más
/// cerca de la raíz y tiene el nombre más corto. Con menos de dos letras no se busca.
pub fn search<'a>(index: &'a Index, query: &str, limit: usize) -> Vec<&'a Entry> {
    let query = fold(query);
    let tokens: Vec<&str> = query.split_whitespace().collect();
    if tokens.is_empty() || query.chars().filter(|c| !c.is_whitespace()).count() < 2 {
        return Vec::new();
    }
    let mut hits: Vec<(f64, &Entry)> = index
        .entries
        .iter()
        .filter_map(|entry| {
            let mut total = 0.0;
            for token in &tokens {
                let mut score = text_score(token, &entry.folded, false);
                if score <= 0.0 && index.dirs[entry.dir].contains(token) {
                    score = 15.0;
                }
                if score <= 0.0 {
                    return None;
                }
                total += score;
            }
            Some((total, entry))
        })
        .collect();
    hits.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.depth.cmp(&b.1.depth))
            .then(a.1.name.len().cmp(&b.1.name.len()))
            .then_with(|| a.1.path.cmp(&b.1.path))
    });
    hits.into_iter().take(limit).map(|(_, e)| e).collect()
}

/// `~/Documentos/x` en vez de `/home/usuario/Documentos/x`.
pub fn tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("foo-files-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in [
            "Documentos/Facturas",
            "Documentos/Viejo/Archivo",
            "Proyectos/app/node_modules/paquete",
            "Proyectos/app/src",
            ".config/secreto",
            "Musica",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        for file in [
            "Documentos/informe anual.pdf",
            "Documentos/Facturas/factura-2024.pdf",
            "Documentos/Viejo/Archivo/informe viejo.txt",
            "Proyectos/app/src/main.rs",
            "Proyectos/app/node_modules/paquete/index.js",
            ".config/secreto/informe.txt",
            "Musica/Canción número 1.mp3",
            "informe.txt",
        ] {
            fs::write(root.join(file), "x").unwrap();
        }
        root
    }

    fn names(index: &Index, query: &str) -> Vec<String> {
        search(index, query, 20)
            .into_iter()
            .map(|e| e.path.file_name().unwrap().to_string_lossy().to_string())
            .collect()
    }

    #[test]
    fn skips_hidden_and_dependency_folders() {
        let root = tree("omite");
        let index = build(&Options::new(vec![root.clone()]));
        let all: Vec<String> =
            index.entries.iter().map(|e| e.path.strip_prefix(&root).unwrap().display().to_string()).collect();
        assert!(all.contains(&"Documentos/informe anual.pdf".to_string()));
        assert!(
            all.contains(&"Proyectos/app/node_modules".to_string()),
            "la carpeta aparece, pero no se entra"
        );
        assert!(!all.iter().any(|p| p.contains(".config")), "ocultos: {all:?}");
        assert!(!all.iter().any(|p| p.contains("paquete")), "dentro de node_modules: {all:?}");
        assert!(!index.truncated);
    }

    #[test]
    fn finds_by_name_ignoring_case_and_accents() {
        let index = build(&Options::new(vec![tree("busca")]));
        assert_eq!(names(&index, "cancion"), ["Canción número 1.mp3"]);
        // Carpetas y archivos: la carpeta (nombre más corto, más cerca) va primero.
        assert_eq!(names(&index, "FACTURA"), ["Facturas", "factura-2024.pdf"]);
        // Cada palabra tiene que coincidir.
        assert_eq!(names(&index, "informe viejo"), ["informe viejo.txt"]);
        assert!(names(&index, "informe inexistente").is_empty());
        assert!(names(&index, "secreto").is_empty());
    }

    #[test]
    fn a_word_can_match_the_folder_path() {
        let index = build(&Options::new(vec![tree("ruta")]));
        // `facturas` es la carpeta y `2024` está en el nombre.
        assert_eq!(names(&index, "facturas 2024"), ["factura-2024.pdf"]);
        assert_eq!(names(&index, "viejo archivo informe"), ["informe viejo.txt"]);
        // Lo que coincide por el nombre va antes que lo que coincide solo por la carpeta.
        let found = names(&index, "documentos");
        assert_eq!(found[0], "Documentos", "{found:?}");
        // La ruta se mide desde la raíz: el nombre de la carpeta raíz no cuenta.
        assert!(names(&index, "foo-files-test").is_empty());
        assert!(names(&index, "secreto").is_empty());
    }

    #[test]
    fn closer_and_shorter_come_first() {
        let index = build(&Options::new(vec![tree("orden")]));
        // `informe.txt` (en la raíz) antes que los de carpetas más hondas.
        let found = names(&index, "informe");
        assert_eq!(found[0], "informe.txt");
        assert_eq!(found.len(), 3, "{found:?}");
    }

    #[test]
    fn a_single_letter_does_not_search() {
        let index = build(&Options::new(vec![tree("una-letra")]));
        assert!(names(&index, "i").is_empty());
        assert!(names(&index, "  ").is_empty());
        assert!(!names(&index, "in").is_empty());
    }

    #[test]
    fn respects_depth_and_entry_limits() {
        let root = tree("topes");
        let shallow = build(&Options { max_depth: 1, ..Options::new(vec![root.clone()]) });
        assert!(names(&shallow, "informe viejo").is_empty(), "está a 3 niveles");
        assert!(!names(&shallow, "factura").is_empty(), "está a 2 niveles");
        let small = build(&Options { max_entries: 5, ..Options::new(vec![root]) });
        assert_eq!(small.entries.len(), 5);
        assert!(small.truncated);
    }

    #[test]
    fn does_not_follow_symlinks() {
        let root = tree("enlaces");
        std::os::unix::fs::symlink(&root, root.join("Documentos/ciclo")).unwrap();
        std::os::unix::fs::symlink(root.join("informe.txt"), root.join("enlace.txt")).unwrap();
        let index = build(&Options::new(vec![root]));
        assert!(names(&index, "ciclo").is_empty());
        assert!(names(&index, "enlace").is_empty());
    }

    #[test]
    fn shortens_the_home_directory() {
        let home = Path::new("/home/yo");
        assert_eq!(tilde(Path::new("/home/yo/Docs/a.txt"), Some(home)), "~/Docs/a.txt");
        assert_eq!(tilde(Path::new("/home/yo"), Some(home)), "~");
        assert_eq!(tilde(Path::new("/etc/hosts"), Some(home)), "/etc/hosts");
        assert_eq!(tilde(Path::new("/etc/hosts"), None), "/etc/hosts");
    }
}
