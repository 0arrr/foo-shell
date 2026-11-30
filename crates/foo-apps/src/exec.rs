//! La línea `Exec=` de un `.desktop`: separación en argumentos y códigos de campo.

use crate::desktop::App;

/// Convierte `Exec=` en el comando (programa y argumentos) para lanzar `app` sin archivos
/// ni direcciones. Devuelve `None` si queda vacío.
///
/// - Los argumentos se separan por espacios; las comillas dobles agrupan, y dentro de ellas
///   `\"`, `` \` ``, `\$` y `\\` escapan el carácter.
/// - Los códigos de campo que llevan archivos o direcciones (`%f %F %u %U %d %D %n %N %v %m`)
///   se quitan, porque se lanza sin nada que abrir. `%i` pasa a `--icon <ícono>`, `%c` es el
///   nombre, `%k` la ruta del archivo `.desktop` y `%%` un porcentaje.
pub fn command(app: &App) -> Option<Vec<String>> {
    let mut argv = Vec::new();
    for raw in tokenize(&app.exec) {
        // `%i` es un argumento aparte que se expande a dos.
        if raw == "%i" {
            if let Some(icon) = &app.icon {
                argv.push("--icon".to_string());
                argv.push(icon.clone());
            }
            continue;
        }
        let arg = expand(&raw, app);
        // Un argumento que era solo un código de campo y quedó vacío se descarta.
        if arg.is_empty() && raw.starts_with('%') {
            continue;
        }
        argv.push(arg);
    }
    (!argv.is_empty()).then_some(argv)
}

fn tokenize(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut started = false;
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            '\\' if quoted && chars.peek().is_some_and(|n| matches!(n, '"' | '`' | '$' | '\\')) => {
                current.push(chars.next().expect("hay un siguiente"));
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    args.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            c => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        args.push(current);
    }
    args
}

fn expand(arg: &str, app: &App) -> String {
    let mut out = String::with_capacity(arg.len());
    let mut chars = arg.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('c') => out.push_str(&app.name),
            Some('k') => {
                out.push_str(&app.file.as_ref().map(|f| f.display().to_string()).unwrap_or_default())
            }
            Some('f' | 'F' | 'u' | 'U' | 'd' | 'D' | 'n' | 'N' | 'v' | 'm' | 'i') => {}
            Some(other) => {
                out.push('%');
                out.push(other);
            }
            None => out.push('%'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(exec: &str) -> App {
        App {
            name: "Editor".into(),
            exec: exec.into(),
            icon: Some("editor".into()),
            file: Some("/usr/share/applications/editor.desktop".into()),
            ..App::default()
        }
    }

    fn argv(exec: &str) -> Vec<String> {
        command(&app(exec)).unwrap()
    }

    #[test]
    fn splits_plain_arguments() {
        assert_eq!(argv("firefox --new-window"), ["firefox", "--new-window"]);
        assert_eq!(argv("  env   FOO=1  prog  "), ["env", "FOO=1", "prog"]);
    }

    #[test]
    fn quotes_group_and_escape() {
        assert_eq!(argv(r#"sh -c "echo hola mundo""#), ["sh", "-c", "echo hola mundo"]);
        assert_eq!(argv(r#"prog "a \"b\" c" "\$HOME" "x\\y""#), ["prog", r#"a "b" c"#, "$HOME", r"x\y"]);
        assert_eq!(argv(r#"prog """#), ["prog", ""]);
    }

    #[test]
    fn drops_file_and_url_codes() {
        assert_eq!(argv("firefox %u"), ["firefox"]);
        assert_eq!(argv("gimp %U"), ["gimp"]);
        assert_eq!(argv("viewer --file=%f --flag"), ["viewer", "--file=", "--flag"]);
        assert_eq!(argv("prog %f %F %d %D %n %N %v %m"), ["prog"]);
    }

    #[test]
    fn expands_icon_name_and_path() {
        assert_eq!(argv("prog %i"), ["prog", "--icon", "editor"]);
        assert_eq!(argv("prog --title=%c"), ["prog", "--title=Editor"]);
        assert_eq!(argv("prog %k"), ["prog", "/usr/share/applications/editor.desktop"]);
        assert_eq!(argv("prog 100%%"), ["prog", "100%"]);
        // Sin ícono, `%i` desaparece.
        let mut no_icon = app("prog %i");
        no_icon.icon = None;
        assert_eq!(command(&no_icon).unwrap(), ["prog"]);
    }

    #[test]
    fn empty_command_is_none() {
        assert!(command(&app("")).is_none());
        assert!(command(&app("%u")).is_none());
    }
}
