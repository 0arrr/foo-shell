use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};

use super::*;

static FIXTURES: &[(&str, &[(&str, &str)])] = &[
    ("ar", &[("test.ftl", include_str!("../fixtures/ar/test.ftl"))]),
    ("en", &[("test.ftl", include_str!("../fixtures/en/test.ftl"))]),
    ("es", &[("test.ftl", include_str!("../fixtures/es/test.ftl"))]),
    ("pl", &[("test.ftl", include_str!("../fixtures/pl/test.ftl"))]),
    ("ru", &[("test.ftl", include_str!("../fixtures/ru/test.ftl"))]),
];

/// Un caso de la prueba de paridad: idioma, id y argumentos.
type Case = (String, String, Vec<(String, Arg)>);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn s(v: &str) -> Arg {
    Arg::from(v)
}

/// Los ids de mensajes (sin términos) de un idioma, con si están marcados `@dynamic`.
fn messages(cats: Catalogs, locale: &str) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    for (l, files) in cats {
        if *l != locale {
            continue;
        }
        for (_, source) in *files {
            let resource = fluent_syntax::parser::parse(*source).unwrap_or_else(|(r, _)| r);
            for entry in resource.body {
                if let Entry::Message(m) = entry {
                    let dynamic =
                        m.comment.as_ref().is_some_and(|c| c.content.iter().any(|l| l.contains("@dynamic")));
                    out.insert(m.id.name.to_string(), dynamic);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- catálogos de verdad

#[test]
fn catalogs_parse_without_errors_and_have_no_repeated_ids() {
    for (locale, files) in catalogs() {
        let mut seen = BTreeMap::new();
        for (file, source) in *files {
            if let Err((_, errors)) = fluent_syntax::parser::parse(*source) {
                panic!("i18n/{locale}/{file}: {errors:?}");
            }
            let resource = fluent_syntax::parser::parse(*source).unwrap();
            for entry in resource.body {
                let id = match entry {
                    Entry::Message(m) => m.id.name.to_string(),
                    Entry::Term(t) => format!("-{}", t.id.name),
                    _ => continue,
                };
                if let Some(other) = seen.insert(id.clone(), *file) {
                    panic!("i18n/{locale}: `{id}` está en {other} y en {file}");
                }
            }
        }
    }
}

#[test]
fn es_and_en_have_exactly_the_same_messages() {
    let es: BTreeSet<_> = messages(catalogs(), "es").into_keys().collect();
    let en: BTreeSet<_> = messages(catalogs(), "en").into_keys().collect();
    let only_es: Vec<_> = es.difference(&en).collect();
    let only_en: Vec<_> = en.difference(&es).collect();
    assert!(only_es.is_empty() && only_en.is_empty(), "solo en es: {only_es:?}\nsolo en en: {only_en:?}");
}

#[test]
fn ids_are_english_lowercase_with_dashes() {
    for id in messages(catalogs(), "en").keys() {
        let ok = !id.is_empty()
            && id
                .split('-')
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
        assert!(ok, "id inválido: {id}");
    }
}

#[test]
fn the_shipped_languages_are_spanish_english_and_the_pseudo_locale() {
    assert_eq!(available(), ["en", "es", "en-XA"]);
    let names: Vec<_> = languages().into_iter().map(|l| (l.code, l.name)).collect();
    assert_eq!(names[0], ("en".to_string(), "English".to_string()));
    assert_eq!(names[1], ("es".to_string(), "Español".to_string()));
    assert!(names[2].1.starts_with('⟦'), "{names:?}");
}

// ---------------------------------------------------------------- elegir el idioma

#[test]
fn the_setting_wins_and_auto_follows_the_system() {
    let env = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(resolve("es", &env(&["en_US.UTF-8"])), "es");
    assert_eq!(resolve("en", &env(&["es_AR.UTF-8"])), "en");
    assert_eq!(resolve("auto", &env(&["es_AR.UTF-8"])), "es", "una variante regional cae a su base");
    assert_eq!(resolve("", &env(&["fr_FR", "es"])), "es", "el primero que exista");
    assert_eq!(resolve("auto", &env(&["C", "POSIX"])), "en");
    assert_eq!(resolve("auto", &[]), "en");
    assert_eq!(resolve("fr", &env(&["es"])), "en", "un idioma que no hay cae a inglés, no al sistema");
    assert_eq!(resolve("en-XA", &[]), "en-XA");
    assert_eq!(resolve("es-ar", &[]), "es");
}

#[test]
fn system_codes_are_normalized() {
    assert_eq!(normalize("es_AR.UTF-8@euro").as_deref(), Some("es-AR"));
    assert_eq!(normalize("pt_br").as_deref(), Some("pt-BR"));
    assert_eq!(normalize("zh-Hant-TW").as_deref(), Some("zh-Hant-TW"));
    assert_eq!(normalize("C.UTF-8"), None);
    assert_eq!(normalize(""), None);
}

#[test]
fn right_to_left_languages_are_known() {
    assert!(is_rtl("ar"));
    assert!(is_rtl("he-IL"));
    assert!(!is_rtl("es"));
}

// ---------------------------------------------------------------- formatear (con los de prueba)

#[test]
fn messages_use_their_arguments_terms_and_references() {
    let en = Localizer::with_catalogs("en", FIXTURES);
    assert_eq!(en.format("hello", &[("name", s("Ana"))]), "Hello, Ana!");
    assert_eq!(en.format("brand-ref", &[]), "Welcome to foo");
    assert_eq!(en.format("term-args", &[]), "A THING and a thing");
    assert_eq!(en.format("msg-ref", &[("name", s("Ana"))]), "Hello, Ana! Again.");
    assert_eq!(en.format("literals", &[]), "quoted A and 42 and 1.50");
    assert_eq!(en.format("nested", &[]), "Outer inner");
    assert_eq!(en.format("multiline", &[]), "First line\nsecond line\n  indented");
    assert_eq!(en.format("missing-var", &[]), "Hi {$nobody}");
    assert_eq!(en.format("state", &[("state", s("thinking"))]), "Thinking");
    assert_eq!(en.format("state", &[("state", s("zzz"))]), "Idle (zzz)");
}

#[test]
fn what_is_missing_falls_back_to_english_and_then_to_the_id() {
    let es = Localizer::with_catalogs("es-AR", FIXTURES);
    assert_eq!(es.locale(), "es-AR");
    assert_eq!(es.format("hello", &[("name", s("Ana"))]), "¡Hola, Ana!");
    assert_eq!(es.format("only-en", &[]), "Only in English");
    assert_eq!(es.format("does-not-exist", &[]), "does-not-exist");
    assert!(es.has("only-en") && !es.has("does-not-exist"));
}

#[test]
fn plurals_follow_each_language() {
    let f = |locale: &str, n: f64| {
        Localizer::with_catalogs(locale, FIXTURES).format("files", &[("count", Arg::Num(n))])
    };
    assert_eq!(f("en", 0.0), "no files", "un número exacto gana");
    assert_eq!(f("en", 1.0), "one file");
    assert_eq!(f("en", 7.0), "7 files");
    assert_eq!(f("es", 1.0), "un archivo");
    assert_eq!(f("es", 3.0), "3 archivos");
    assert_eq!(f("ru", 1.0), "1 файл");
    assert_eq!(f("ru", 3.0), "3 файла");
    assert_eq!(f("ru", 5.0), "5 файлов");
    assert_eq!(f("ru", 11.0), "11 файлов");
    assert_eq!(f("ru", 21.0), "21 файл");
    assert_eq!(f("ru", 1.5), "1.5 файла");
    assert_eq!(f("pl", 1.0), "1 plik");
    assert_eq!(f("pl", 22.0), "22 pliki");
    assert_eq!(f("pl", 12.0), "12 plików");
    assert_eq!(f("pl", 25.0), "25 plików");
    assert_eq!(f("ar", 0.0), "لا ملفات");
    assert_eq!(f("ar", 2.0), "ملفان");
    assert_eq!(f("ar", 3.0), "3 ملفات");
    assert_eq!(f("ar", 11.0), "11 ملفًا");
    assert_eq!(f("ar", 100.0), "100 ملف");
}

#[test]
fn the_pseudo_locale_is_longer_and_marked() {
    let xa = Localizer::with_catalogs(PSEUDO, FIXTURES);
    let out = xa.format("hello", &[("name", s("Ana"))]);
    assert!(out.starts_with('⟦') && out.ends_with('⟧'), "{out}");
    assert!(out.contains("Ana"), "los argumentos no se tocan: {out}");
    let plain = Localizer::with_catalogs("en", FIXTURES).format("hello", &[("name", s("Ana"))]);
    assert!(out.chars().count() as f64 >= plain.chars().count() as f64 * 1.3, "{out}");
}

#[test]
fn the_program_language_can_change_at_runtime() {
    // Es la única prueba que toca el idioma global.
    assert_eq!(set_language("es"), "es");
    assert_eq!(t!("common-cancel"), "Cancelar");
    assert_eq!(set_language("en"), "en");
    assert_eq!(t!("common-cancel"), "Cancel");
    assert_eq!(t!("does-not-exist"), "does-not-exist");
    set_language("es");
}

// ---------------------------------------------------------------- la UI en QML

#[test]
fn every_locale_has_a_js_plural_rule() {
    for (locale, _) in catalogs().iter().chain(FIXTURES.iter()) {
        assert!(plural::rule(locale).is_some(), "{locale}: falta en plural.rs");
    }
}

#[test]
fn the_qml_module_is_up_to_date() {
    let path = root().join("shell/i18n/catalogs.js");
    let want = qml::export().unwrap();
    let have = fs::read_to_string(&path).unwrap_or_default();
    // Si está viejo, dice dónde: la primera línea que no coincide.
    let first = want.lines().zip(have.lines()).enumerate().find(|(_, (w, h))| w != h);
    let (nh, nw) = (have.lines().count(), want.lines().count());
    let hint = match first {
        Some((n, (w, h))) => format!("línea {}:\n  esperado: {w}\n  en el archivo: {h}", n + 1),
        None => format!("{nh} líneas en el archivo y {nw} esperadas"),
    };
    assert!(have == want, "{} está viejo: corré tools/i18n-export.sh\n{hint}", path.display());
}

fn vars_in_pattern(p: &Pattern<&str>, out: &mut BTreeSet<String>) {
    for el in &p.elements {
        if let PatternElement::Placeable { expression } = el {
            vars_in_expr(expression, out);
        }
    }
}

fn vars_in_expr(e: &Expression<&str>, out: &mut BTreeSet<String>) {
    match e {
        Expression::Inline(i) => vars_in_inline(i, out),
        Expression::Select { selector, variants } => {
            vars_in_inline(selector, out);
            for v in variants {
                vars_in_pattern(&v.value, out);
            }
        }
    }
}

fn vars_in_inline(e: &InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match e {
        InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_string());
        }
        InlineExpression::FunctionReference { arguments, .. } => {
            for a in &arguments.positional {
                vars_in_inline(a, out);
            }
        }
        InlineExpression::Placeable { expression } => vars_in_expr(expression, out),
        InlineExpression::MessageReference { .. } => {
            // Las variables del mensaje referido: se cubren con las mismas listas de valores.
            out.insert("name".into());
        }
        _ => {}
    }
}

/// Cada mensaje de cada idioma, con varios juegos de argumentos.
fn parity_cases(cats: Catalogs) -> Vec<Case> {
    let numbers = [
        0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 7.0, 11.0, 12.0, 14.0, 21.0, 22.0, 25.0, 100.0, 101.0, 111.0, 1.5, 0.5,
    ];
    let strings = ["thinking", "error", "x"];
    let mut cases = vec![];
    let mut locales: Vec<String> = cats.iter().map(|(l, _)| l.to_string()).collect();
    if cats.iter().any(|(l, _)| *l == FALLBACK) {
        locales.push(PSEUDO.into());
    }
    for locale in locales {
        let source_locale = if locale == PSEUDO { FALLBACK } else { locale.as_str() };
        for (l, files) in cats {
            if *l != source_locale {
                continue;
            }
            for (_, source) in *files {
                let resource = fluent_syntax::parser::parse(*source).unwrap_or_else(|(r, _)| r);
                for entry in resource.body {
                    let Entry::Message(m) = entry else { continue };
                    let Some(value) = &m.value else { continue };
                    let mut vars = BTreeSet::new();
                    vars_in_pattern(value, &mut vars);
                    let id = m.id.name.to_string();
                    cases.push((locale.clone(), id.clone(), vec![]));
                    if vars.is_empty() {
                        continue;
                    }
                    for n in numbers {
                        cases.push((
                            locale.clone(),
                            id.clone(),
                            vars.iter().map(|v| (v.clone(), Arg::Num(n))).collect(),
                        ));
                    }
                    for st in strings {
                        cases.push((
                            locale.clone(),
                            id.clone(),
                            vars.iter().map(|v| (v.clone(), s(st))).collect(),
                        ));
                    }
                }
            }
        }
    }
    cases
}

fn run_qml(js: &str, cases: &[Case]) -> Option<Vec<String>> {
    let qml = ["qml6", "/usr/lib/qt6/bin/qml"]
        .into_iter()
        .find(|b| Command::new(b).arg("--version").output().is_ok())?;
    let dir = std::env::temp_dir().join(format!("foo-i18n-parity-{}-{}", std::process::id(), cases.len()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("catalogs.js"), js).unwrap();
    let json_cases: Vec<serde_json::Value> = cases
        .iter()
        .map(|(locale, id, args)| {
            let mut obj = serde_json::Map::new();
            for (k, v) in args {
                obj.insert(
                    k.clone(),
                    match v {
                        Arg::Num(n) => serde_json::json!(n),
                        Arg::Str(st) => serde_json::json!(st),
                    },
                );
            }
            serde_json::json!([locale, id, obj])
        })
        .collect();
    fs::write(dir.join("cases.json"), serde_json::to_string(&json_cases).unwrap()).unwrap();
    fs::write(
        dir.join("run.qml"),
        r#"import QtQuick
import "catalogs.js" as C
Item {
    Component.onCompleted: {
        var xhr = new XMLHttpRequest();
        xhr.open("GET", Qt.resolvedUrl("cases.json"), false);
        xhr.send();
        var cases = JSON.parse(xhr.responseText);
        var out = cases.map(function (c) { return C.format(c[0], c[1], c[2]); });
        console.log("RESULT " + JSON.stringify(out));
        Qt.quit();
    }
}
"#,
    )
    .unwrap();
    let output = Command::new(qml)
        .arg(dir.join("run.qml"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_FORCE_STDERR_LOGGING", "1")
        .env("QML_XHR_ALLOW_FILE_READ", "1")
        .output()
        .ok()?;
    let text =
        format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let _ = fs::remove_dir_all(&dir);
    let line = text.lines().find_map(|l| l.split_once("RESULT ").map(|(_, r)| r.to_string()));
    let line = line.unwrap_or_else(|| panic!("qml no devolvió resultados:\n{text}"));
    Some(serde_json::from_str(&line).unwrap())
}

fn check_parity(cats: Catalogs) {
    let js = qml::export_from(cats).unwrap();
    let cases = parity_cases(cats);
    let Some(js_out) = run_qml(&js, &cases) else {
        eprintln!("sin qml6: no se comprobó la paridad con la UI");
        return;
    };
    let mut wrong = vec![];
    for ((locale, id, args), got) in cases.iter().zip(js_out) {
        if arabic_above_99(locale, args) {
            continue; // ver arabic_plurals_above_99_are_wrong_in_intl_pluralrules
        }
        let borrowed: Vec<(&str, Arg)> = args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        let want = Localizer::with_catalogs(locale, cats).format(id, &borrowed);
        if want != got {
            wrong.push(format!("{locale} {id} {args:?}\n  rust: {want:?}\n  qml:  {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} diferencias:\n{}", wrong.len(), wrong.join("\n"));
}

fn arabic_above_99(locale: &str, args: &[(String, Arg)]) -> bool {
    locale == "ar" && args.iter().any(|(_, v)| matches!(v, Arg::Num(n) if *n >= 100.0))
}

/// `intl_pluralrules` 7 (la que usa `fluent-bundle`) mira la parte entera en vez de `n % 100` para
/// las categorías `few` y `many` del árabe: 103 da `other` en vez de `few`. El JS de la UI sigue a
/// CLDR. Si esta prueba falla, el error se arregló arriba: sacá `arabic_above_99` de la paridad.
#[test]
fn arabic_plurals_above_99_are_wrong_in_intl_pluralrules() {
    let ar = Localizer::with_catalogs("ar", FIXTURES);
    assert_eq!(ar.format("files", &[("count", Arg::Num(103.0))]), "103 ملف", "CLDR diría «103 ملفات»");
}

#[test]
fn qml_formats_like_rust_with_hard_plurals() {
    check_parity(FIXTURES);
}

#[test]
fn qml_formats_like_rust_with_the_shipped_catalogs() {
    check_parity(catalogs());
}

// ---------------------------------------------------------------- el código usa solo ids

/// Los textos que el código le pasa a `t!`/`tr`/`Tr.t`: `(archivo, línea, texto, es_prefijo)`.
fn used_ids() -> Vec<(PathBuf, usize, String, bool)> {
    let root = root();
    let mut out = vec![];
    let mut files = vec![];
    collect(&root.join("crates"), &mut files);
    collect(&root.join("install"), &mut files);
    collect(&root.join("shell"), &mut files);
    // El tema de SDDM (sddm/foo) usa los mismos catálogos con `tr("…")` (ADR 0019).
    collect(&root.join("sddm"), &mut files);
    for file in files {
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "rs" | "qml" | "js")
            || file.ends_with("i18n/catalogs.js")
            || file.starts_with(root.join("crates/foo-i18n"))
        {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        // `t!(`, `tr(` y `Tr.t(` como palabra entera (no el final de `format!(` ni `assert!(`), con el
        // id en la misma línea o en la siguiente (rustfmt parte las llamadas largas).
        // En el JS de la UI, las funciones que reciben `Tr.t` la llaman `tr` (FoodieModel.js).
        let markers: &[&str] = if ext == "rs" { &["t!(", "tr("] } else { &["Tr.t(", "tr("] };
        for marker in markers {
            let mut from = 0;
            while let Some(found) = text[from..].find(marker) {
                let at = from + found;
                from = at + marker.len();
                let before = text[..at].chars().next_back();
                if marker != &"Tr.t("
                    && before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == ':')
                {
                    continue;
                }
                let rest = text[from..].trim_start();
                let Some(after) = rest.strip_prefix('"') else { continue };
                let Some(end) = after.find('"') else { continue };
                let literal = &after[..end];
                let next = after[end + 1..].trim_start().chars().next();
                let line = text[..at].matches('\n').count() + 1;
                out.push((file.clone(), line, literal.to_string(), next == Some('+')));
            }
        }
    }
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target" || n == "fixtures") {
                continue;
            }
            collect(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.split('-')
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

#[test]
fn the_code_only_passes_ids_that_exist_in_spanish_and_english() {
    let es = messages(catalogs(), "es");
    let en = messages(catalogs(), "en");
    let mut bad = vec![];
    for (file, line, text, prefix) in used_ids() {
        let ok = if prefix {
            is_id(text.trim_end_matches('-')) && en.keys().any(|k| k.starts_with(&text))
        } else {
            is_id(&text) && es.contains_key(&text) && en.contains_key(&text)
        };
        if !ok {
            bad.push(format!("{}:{line}: {text:?}", file.display()));
        }
    }
    assert!(bad.is_empty(), "ids que no son ids o que faltan en los catálogos:\n{}", bad.join("\n"));
}

#[test]
fn every_message_is_used_somewhere() {
    let used = used_ids();
    let unused: Vec<_> = messages(catalogs(), "en")
        .into_iter()
        .filter(|(id, dynamic)| {
            !dynamic
                && id != "language-name"
                && !used
                    .iter()
                    .any(|(_, _, text, prefix)| if *prefix { id.starts_with(text) } else { text == id })
        })
        .map(|(id, _)| id)
        .collect();
    assert!(unused.is_empty(), "mensajes sin uso (borralos o marcá `# @dynamic`): {unused:?}");
}

#[test]
fn the_qml_has_no_loose_text() {
    let root = root();
    let mut files = vec![];
    collect(&root.join("shell"), &mut files);
    collect(&root.join("sddm"), &mut files);
    let props = ["text", "title", "label", "placeholderText", "hint", "subtitle", "tooltip", "description"];
    let mut bad = vec![];
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "qml")) {
        for (n, line) in fs::read_to_string(file).unwrap().lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") || line.contains("i18n: no") {
                continue;
            }
            for p in props {
                if let Some(rest) = t.strip_prefix(p).and_then(|r| r.trim_start().strip_prefix(':')) {
                    let rest = rest.trim_start();
                    if let Some(lit) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
                        if lit.chars().filter(|c| c.is_alphabetic()).count() >= 2 {
                            bad.push(format!("{}:{}: {}", file.display(), n + 1, t));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "textos sueltos en el QML (pasalos a Tr.t(\"id\")):\n{}", bad.join("\n"));
}

#[test]
fn the_rust_has_no_spanish_text_outside_the_catalogs() {
    // Heurística: un literal con letras propias del español (á, ñ, ¿, «…) en el código que no es de
    // pruebas. Un texto en inglés suelto no se detecta: eso se revisa a mano.
    let root = root();
    let mut files = vec![];
    collect(&root.join("crates"), &mut files);
    collect(&root.join("install"), &mut files);
    let spanish = |c: char| "áéíóúñÁÉÍÓÚÑ¿¡«»".contains(c);
    let mut bad = vec![];
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "rs")) {
        if file.starts_with(root.join("crates/foo-i18n"))
            || file.components().any(|c| c.as_os_str() == "tests")
        {
            continue;
        }
        let text = fs::read_to_string(file).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        for (n, line) in code.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") || line.contains("i18n: no") {
                continue;
            }
            let code_part = match line.find("//") {
                Some(at) if !line[..at].contains('"') => &line[..at],
                _ => line,
            };
            let mut inside = false;
            let mut hit = false;
            for c in code_part.chars() {
                if c == '"' {
                    inside = !inside;
                } else if inside && spanish(c) {
                    hit = true;
                }
            }
            if hit {
                bad.push(format!("{}:{}: {}", file.display(), n + 1, t));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} textos en español en el Rust (pasalos a t!(\"id\")):\n{}",
        bad.len(),
        bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}
