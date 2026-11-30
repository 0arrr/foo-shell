//! Herramienta de desarrollo de los idiomas de foo (no se instala).
//!
//!   foo-i18n export-qml <archivo>   escribe el módulo JS de la UI (shell/i18n/catalogs.js)
//!   foo-i18n missing                lista los mensajes que le faltan a cada idioma respecto de `en`
//!   foo-i18n show <locale> <id> [nombre=valor…]   muestra un mensaje

use std::process::ExitCode;

use foo_i18n::{catalogs, Arg, Localizer, FALLBACK};

fn ids(locale: &str) -> Vec<String> {
    let mut out = vec![];
    for (l, files) in catalogs() {
        if *l != locale {
            continue;
        }
        for (_, source) in *files {
            let resource = fluent_syntax::parser::parse(*source).unwrap_or_else(|(r, _)| r);
            for entry in resource.body {
                if let fluent_syntax::ast::Entry::Message(m) = entry {
                    out.push(m.id.name.to_string());
                }
            }
        }
    }
    out
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("export-qml") => {
            let Some(path) = args.get(1) else {
                eprintln!("uso: foo-i18n export-qml <archivo>");
                return ExitCode::from(2);
            };
            match foo_i18n::qml::export() {
                Ok(js) => {
                    if let Err(e) = std::fs::write(path, js) {
                        eprintln!("foo-i18n: {path}: {e}");
                        return ExitCode::FAILURE;
                    }
                    println!("escrito {path}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("foo-i18n: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("missing") => {
            let reference = ids(FALLBACK);
            let mut missing = 0;
            for (locale, _) in catalogs() {
                let have = ids(locale);
                for id in reference.iter().filter(|id| !have.contains(id)) {
                    println!("{locale}\t{id}");
                    missing += 1;
                }
            }
            if missing == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("show") if args.len() >= 3 => {
            let localizer = Localizer::new(&args[1]);
            let pairs: Vec<(String, Arg)> = args[3..]
                .iter()
                .filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| {
                    let value = v.parse::<f64>().map(Arg::Num).unwrap_or_else(|_| Arg::Str(v.to_string()));
                    (k.to_string(), value)
                })
                .collect();
            let borrowed: Vec<(&str, Arg)> = pairs.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            println!("{}", localizer.format(&args[2], &borrowed));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("uso: foo-i18n export-qml <archivo> | missing | show <locale> <id> [nombre=valor…]");
            ExitCode::from(2)
        }
    }
}
