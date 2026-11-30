//! Conectar los agentes de código con los foodies sin que la persona tenga que hacer nada: los hooks de
//! Claude Code (`foo agent install-hooks`) y el plugin de OpenCode (`agents/opencode/foo-agent.js`,
//! en el paquete `/usr/share/foo/opencode`). `food` lo hace al arrancar, solo en los agentes que ya
//! se usan (los que tienen carpeta de configuración), y se apaga con `foodies.connect_agents`.
//!
//! Nunca pisa lo del usuario: un `foo-agent.js` propio (que no es un enlace) se deja como está.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use foo_i18n::t;

use crate::install;
use crate::skills::Env;

/// Qué pasó.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Lo que se conectó en esta corrida.
    pub connected: Vec<String>,
    /// Lo que no se tocó porque ya había algo del usuario.
    pub skipped: Vec<String>,
    pub errors: Vec<String>,
}

/// El plugin de OpenCode: está junto a las skills (`/usr/share/foo/opencode`, `agents/opencode`).
pub fn plugin_source(skills_source: &Path) -> PathBuf {
    skills_source.with_file_name("opencode").join("foo-agent.js")
}

/// Conecta los agentes que ya se usan.
pub fn connect(env: &Env) -> Report {
    let mut report = Report::default();

    if env.agent_home("claude-code").is_some_and(|d| d.is_dir()) {
        let settings = env.home.join(".claude/settings.json");
        match install::install_file(&settings, false) {
            Ok(done) if !done.added.is_empty() => {
                report.connected.push(t!("agent-connect-hooks", path = settings.display().to_string()))
            }
            Ok(_) => {}
            Err(e) => report.errors.push(format!("{}: {e}", settings.display())),
        }
    }

    if env.agent_home("opencode").is_some_and(|d| d.is_dir()) {
        let source = plugin_source(&env.source);
        let dir = env.config_home.join("opencode/plugins");
        let link = dir.join("foo-agent.js");
        if source.is_file() {
            link_plugin(&source, &dir, &link, &mut report);
        }
    }
    report
}

fn link_plugin(source: &Path, dir: &Path, link: &Path, report: &mut Report) {
    match fs::symlink_metadata(link) {
        Ok(meta) if meta.file_type().is_symlink() => {
            if fs::read_link(link).ok().as_deref() == Some(source) {
                return;
            }
            // Un enlace que apunta a otro lado: o es de una versión anterior de foo (`/usr/share/foo/…`)
            // o es del usuario. Solo se reemplaza el que es nuestro.
            let ours = fs::read_link(link).ok().is_some_and(|t| t.ends_with("opencode/foo-agent.js"));
            if !ours {
                report.skipped.push(t!("agent-connect-link-not-ours", path = link.display().to_string()));
                return;
            }
            if let Err(e) = fs::remove_file(link) {
                report.errors.push(format!("{}: {e}", link.display()));
                return;
            }
        }
        Ok(_) => {
            report.skipped.push(t!("agent-connect-file-not-a-link", path = link.display().to_string()));
            return;
        }
        Err(_) => {}
    }
    if let Err(e) = fs::create_dir_all(dir).and_then(|_| symlink(source, link)) {
        report.errors.push(format!("{}: {e}", link.display()));
        return;
    }
    report.connected.push(t!("agent-connect-plugin", path = link.display().to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("foo-connect-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let source = root.join("share/skills");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(root.join("share/opencode")).unwrap();
        fs::write(root.join("share/opencode/foo-agent.js"), "// plugin").unwrap();
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        (Env { home: home.clone(), config_home: home.join(".config"), source }, root)
    }

    #[test]
    fn it_connects_only_the_agents_already_in_use_and_twice_changes_nothing() {
        let (env, _) = env("use");
        assert_eq!(connect(&env), Report::default(), "ningún agente: no se crea nada");
        assert!(!env.home.join(".claude").exists() && !env.config_home.join("opencode").exists());

        fs::create_dir_all(env.home.join(".claude")).unwrap();
        fs::create_dir_all(env.config_home.join("opencode")).unwrap();
        let first = connect(&env);
        assert_eq!(first.connected.len(), 2, "{first:?}");
        assert!(fs::read_to_string(env.home.join(".claude/settings.json"))
            .unwrap()
            .contains("foo agent hook claude"));
        let link = env.config_home.join("opencode/plugins/foo-agent.js");
        assert_eq!(fs::read_link(&link).unwrap(), plugin_source(&env.source));
        assert_eq!(connect(&env), Report::default());
    }

    #[test]
    fn a_plugin_of_the_user_is_left_alone() {
        let (env, _) = env("own");
        let dir = env.config_home.join("opencode/plugins");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("foo-agent.js"), "// mío").unwrap();
        let report = connect(&env);
        assert_eq!(report.skipped.len(), 1, "{report:?}");
        assert_eq!(fs::read_to_string(dir.join("foo-agent.js")).unwrap(), "// mío");
    }
}
