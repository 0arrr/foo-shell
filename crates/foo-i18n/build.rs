// Mete los catálogos de `i18n/<locale>/*.ftl` (en la raíz del repositorio) dentro del binario, así
// `foo`, `food` y `fooos` andan en cualquier idioma sin archivos aparte.
use std::{env, fs, path::Path};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut locales: Vec<_> = fs::read_dir(&root)
        .expect("falta la carpeta i18n/ en la raíz del repositorio")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();
    locales.sort_by_key(|e| e.file_name());
    let mut out = String::from("pub static CATALOGS: &[(&str, &[(&str, &str)])] = &[\n");
    for locale in locales {
        let name = locale.file_name().to_string_lossy().into_owned();
        println!("cargo:rerun-if-changed={}", locale.path().display());
        let mut files: Vec<_> = fs::read_dir(locale.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "ftl"))
            .collect();
        files.sort_by_key(|e| e.file_name());
        out.push_str(&format!("    ({name:?}, &[\n"));
        for file in files {
            let path = fs::canonicalize(file.path()).unwrap();
            println!("cargo:rerun-if-changed={}", path.display());
            let file_name = file.file_name().to_string_lossy().into_owned();
            out.push_str(&format!(
                "        ({file_name:?}, include_str!({:?})),\n",
                path.display().to_string()
            ));
        }
        out.push_str("    ]),\n");
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("catalogs.rs"), out).unwrap();
}
