//! Las skills de foo en los agentes de código: cada carpeta con un `SKILL.md` de `agents/skills/` (en el
//! paquete, `/usr/share/foo/skills`) se enlaza en la carpeta de skills de cada agente (`foo skills sync`).
//! Un enlace y no una copia: al actualizar foo las skills se actualizan solas. Decisiones:
//! `docs/adr/0048-agentes-engram-y-skills.md`.
//!
//! Los **subagentes** de foo (`agents/subagents/*.md`; en el paquete, `/usr/share/foo/subagents`, al lado de las
//! skills) se enlazan igual, pero solo en Claude Code (`~/.claude/agents/`): el formato es el suyo, y los demás
//! agentes no tienen un equivalente que lea el mismo archivo.
//!
//! Nunca pisa lo del usuario: una skill con ese nombre que no es un enlace nuestro se deja como está y se avisa.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use foo_i18n::t;

/// Los agentes que leen skills de una carpeta: el nombre (el mismo que usa `engram setup`), su carpeta
/// de configuración y dónde guardan las skills (relativas a la carpeta de configuración).
pub const AGENTS: [&str; 4] = ["claude-code", "opencode", "codex", "gemini-cli"];

#[derive(Debug, Clone)]
pub struct Env {
    pub home: PathBuf,
    /// `$XDG_CONFIG_HOME` (o `~/.config`).
    pub config_home: PathBuf,
    /// De dónde salen las skills (la carpeta que tiene una carpeta por skill).
    pub source: PathBuf,
}

impl Env {
    /// El entorno del usuario, con la carpeta de skills de foo: `FOO_SKILLS_DIR`, o la del paquete, o la
    /// del repositorio (subiendo desde donde se corre).
    pub fn system() -> Env {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        Env { home, config_home, source: default_source() }
    }

    /// La carpeta de configuración del agente (si existe, el agente se usó o se instaló).
    pub fn agent_home(&self, agent: &str) -> Option<PathBuf> {
        Some(match agent {
            "claude-code" => self.home.join(".claude"),
            "opencode" => self.config_home.join("opencode"),
            "codex" => std::env::var_os("CODEX_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| self.home.join(".codex")),
            "gemini-cli" => self.home.join(".gemini"),
            _ => return None,
        })
    }

    /// La carpeta donde el agente busca sus skills.
    pub fn skills_dir(&self, agent: &str) -> Option<PathBuf> {
        self.agent_home(agent).map(|dir| dir.join("skills"))
    }
}

fn default_source() -> PathBuf {
    if let Some(dir) = std::env::var_os("FOO_SKILLS_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return dir;
    }
    let packaged = PathBuf::from("/usr/share/foo/skills");
    if packaged.is_dir() {
        return packaged;
    }
    std::env::current_dir()
        .ok()
        .and_then(|cwd| cwd.ancestors().map(|d| d.join("agents/skills")).find(|d| d.is_dir()))
        .unwrap_or(packaged)
}

/// ¿Es un nombre de skill razonable (el de su carpeta)? Minúsculas, números, `-` y `_`, sin puntos.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Las skills que hay en `source`: las carpetas con un `SKILL.md`, ordenadas.
pub fn discover(source: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(source)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("SKILL.md").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| valid_name(n))
        .collect();
    found.sort();
    found
}

/// La carpeta de los subagentes de foo: la hermana de la de skills (`agents/subagents`, `/usr/share/foo/subagents`).
pub fn subagents_source(skills_source: &Path) -> PathBuf {
    skills_source.with_file_name("subagents")
}

/// Los subagentes que hay: los `.md` con un nombre razonable (el archivo, sin la extensión), ordenados.
pub fn discover_subagents(source: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(source)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".md").map(String::from))
        .filter(|n| valid_name(n))
        .collect();
    found.sort();
    found
}

/// Qué pasó.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Report {
    /// Las skills que se enlazaron: `agente/skill`.
    pub linked: Vec<String>,
    /// Las que ya estaban enlazadas.
    pub unchanged: Vec<String>,
    /// Las que no se tocaron porque ya existía algo del usuario con ese nombre.
    pub skipped: Vec<String>,
    /// Enlaces nuestros que apuntaban a una skill que ya no está: se borraron.
    pub pruned: Vec<String>,
    pub errors: Vec<String>,
}

/// Enlaza las skills en los agentes. Con `agents` vacío, en los que tienen carpeta de configuración
/// (los que ya se usan); con nombres, en esos (y se crea la carpeta, por si todavía no se abrieron).
pub fn sync(env: &Env, agents: &[String]) -> Report {
    let mut report = Report::default();
    let skills = discover(&env.source);
    let explicit = !agents.is_empty();
    let chosen: Vec<&str> = if explicit {
        agents.iter().map(String::as_str).collect()
    } else {
        AGENTS.iter().copied().filter(|a| env.agent_home(a).is_some_and(|d| d.is_dir())).collect()
    };
    for agent in chosen {
        let Some(dir) = env.skills_dir(agent) else {
            report.errors.push(t!("agent-unknown", agent = agent));
            continue;
        };
        if let Err(e) = fs::create_dir_all(&dir) {
            report.errors.push(format!("{}: {e}", dir.display()));
            continue;
        }
        prune(&dir, &env.source, agent, &mut report);
        link_all(&env.source, &skills, &dir, agent, &mut report);
        // Los subagentes, solo en Claude Code (`~/.claude/agents/<nombre>.md`).
        if agent == "claude-code" {
            let source = subagents_source(&env.source);
            let names: Vec<String> =
                discover_subagents(&source).into_iter().map(|n| format!("{n}.md")).collect();
            let dir = env.home.join(".claude/agents");
            if names.is_empty() && !dir.is_dir() {
                continue;
            }
            if let Err(e) = fs::create_dir_all(&dir) {
                report.errors.push(format!("{}: {e}", dir.display()));
                continue;
            }
            prune(&dir, &source, "claude-code/agents", &mut report);
            link_all(&source, &names, &dir, "claude-code/agents", &mut report);
        }
    }
    report
}

/// Enlaza cada `name` de `source` en `dir` (una carpeta de skill o un archivo de subagente, da igual).
fn link_all(source: &Path, names: &[String], dir: &Path, agent: &str, report: &mut Report) {
    for name in names {
        let (from, link) = (source.join(name), dir.join(name));
        let label = format!("{agent}/{name}");
        match fs::read_link(&link) {
            Ok(current) if current == from => report.unchanged.push(label),
            // Un enlace nuestro que apuntaba a otro lado (la carpeta de foo se movió): se rehace.
            Ok(current) if current.starts_with(source) || !current.exists() => {
                let redo = fs::remove_file(&link).and_then(|()| symlink(&from, &link));
                note(redo, label, &mut report.linked, &mut report.errors);
            }
            Ok(_) => report.skipped.push(label),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                note(symlink(&from, &link), label, &mut report.linked, &mut report.errors);
            }
            Err(_) => report.skipped.push(label),
        }
    }
}

fn note(result: io::Result<()>, label: String, ok: &mut Vec<String>, errors: &mut Vec<String>) {
    match result {
        Ok(()) => ok.push(label),
        Err(e) => errors.push(format!("{label}: {e}")),
    }
}

/// Borra los enlaces de `dir` que apuntan adentro de `source` y ya no existen (una skill que se sacó de foo).
fn prune(dir: &Path, source: &Path, agent: &str, report: &mut Report) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(target) = fs::read_link(&path) else { continue };
        if target.starts_with(source) && !target.exists() && fs::remove_file(&path).is_ok() {
            report.pruned.push(format!("{agent}/{}", entry.file_name().to_string_lossy()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(name: &str) -> Env {
        let root = std::env::temp_dir().join(format!("foo-skills-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let source = root.join("foo-skills");
        fs::create_dir_all(&source).unwrap();
        Env { home: root.clone(), config_home: root.join(".config"), source }
    }

    fn skill(env: &Env, name: &str) {
        fs::create_dir_all(env.source.join(name)).unwrap();
        fs::write(env.source.join(name).join("SKILL.md"), format!("---\nname: {name}\n---\n")).unwrap();
    }

    #[test]
    fn only_folders_with_a_skill_file_and_a_plain_name_are_skills() {
        let env = env("discover");
        skill(&env, "foo");
        skill(&env, "otra_skill-2");
        fs::create_dir_all(env.source.join("sin-archivo")).unwrap();
        fs::write(env.source.join("README.md"), "x").unwrap();
        fs::create_dir_all(env.source.join("Mayus")).unwrap();
        fs::write(env.source.join("Mayus/SKILL.md"), "x").unwrap();
        assert_eq!(discover(&env.source), ["foo", "otra_skill-2"]);
    }

    #[test]
    fn skills_are_linked_into_the_named_agents_creating_their_folders() {
        let env = env("link");
        skill(&env, "foo");
        let report =
            sync(&env, &["claude-code".into(), "codex".into(), "gemini-cli".into(), "opencode".into()]);
        assert!(report.errors.is_empty(), "{report:?}");
        assert_eq!(report.linked.len(), 4);
        for agent in AGENTS {
            let link = env.skills_dir(agent).unwrap().join("foo");
            assert_eq!(fs::read_link(&link).unwrap(), env.source.join("foo"), "{agent}");
        }
        assert!(env.home.join(".claude/skills/foo/SKILL.md").is_file(), "se lee a través del enlace");
        assert!(env.config_home.join("opencode/skills/foo").exists());
        // Una segunda vez no cambia nada.
        let again = sync(&env, &["claude-code".into()]);
        assert_eq!((again.linked.len(), again.unchanged.len()), (0, 1));
    }

    #[test]
    fn without_names_only_the_agents_already_in_use_get_the_skills() {
        let env = env("detect");
        skill(&env, "foo");
        fs::create_dir_all(env.home.join(".claude")).unwrap();
        let report = sync(&env, &[]);
        assert_eq!(report.linked, ["claude-code/foo"]);
        assert!(!env.home.join(".codex").exists() && !env.home.join(".gemini").exists());
    }

    #[test]
    fn what_the_user_already_has_is_never_touched_and_unknown_agents_are_reported() {
        let env = env("mine");
        skill(&env, "foo");
        let mine = env.home.join(".claude/skills/foo");
        fs::create_dir_all(&mine).unwrap();
        fs::write(mine.join("SKILL.md"), "mía").unwrap();
        // Un enlace del usuario a otra cosa tampoco.
        let other = env.home.join("otra");
        fs::create_dir_all(&other).unwrap();
        fs::create_dir_all(env.home.join(".codex/skills")).unwrap();
        symlink(&other, env.home.join(".codex/skills/foo")).unwrap();
        let report = sync(&env, &["claude-code".into(), "codex".into(), "nope".into()]);
        assert_eq!(report.skipped, ["claude-code/foo", "codex/foo"]);
        assert_eq!(fs::read_to_string(mine.join("SKILL.md")).unwrap(), "mía");
        assert_eq!(fs::read_link(env.home.join(".codex/skills/foo")).unwrap(), other);
        assert!(report.errors.iter().any(|e| e.contains("nope")), "{report:?}");
    }

    #[test]
    fn subagents_are_linked_only_into_claude_code_and_follow_the_same_rules() {
        let env = env("subagents");
        skill(&env, "foo");
        let subs = subagents_source(&env.source);
        fs::create_dir_all(&subs).unwrap();
        fs::write(subs.join("foo-verificador.md"), "---\nname: foo-verificador\n---\n").unwrap();
        fs::write(subs.join("viejo.md"), "x").unwrap();
        fs::write(subs.join("NoValido.md"), "x").unwrap();
        fs::write(subs.join("notas.txt"), "x").unwrap();
        assert_eq!(discover_subagents(&subs), ["foo-verificador", "viejo"]);
        let report = sync(&env, &["claude-code".into(), "opencode".into()]);
        assert!(report.errors.is_empty(), "{report:?}");
        let link = env.home.join(".claude/agents/foo-verificador.md");
        assert_eq!(fs::read_link(&link).unwrap(), subs.join("foo-verificador.md"));
        assert!(!env.config_home.join("opencode/agents").exists(), "solo Claude Code");
        // Uno que se saca de foo pierde su enlace; uno del usuario con el mismo nombre no se toca.
        fs::remove_file(subs.join("viejo.md")).unwrap();
        fs::remove_file(env.home.join(".claude/agents/foo-verificador.md")).unwrap();
        fs::write(env.home.join(".claude/agents/foo-verificador.md"), "mío").unwrap();
        let report = sync(&env, &["claude-code".into()]);
        assert!(report.pruned.contains(&"claude-code/agents/viejo.md".to_string()), "{report:?}");
        assert!(report.skipped.contains(&"claude-code/agents/foo-verificador.md".to_string()));
        assert_eq!(fs::read_to_string(env.home.join(".claude/agents/foo-verificador.md")).unwrap(), "mío");
    }

    /// Las skills y los subagentes que trae el repositorio: `name` igual a la carpeta o al archivo, una
    /// `description` y nada más en el encabezado (así los leen todos los agentes).
    #[test]
    fn the_skills_and_subagents_in_the_repository_are_well_formed() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../agents");
        let field = |text: &str, key: &str| {
            let head =
                text.strip_prefix("---\n").and_then(|t| t.split_once("\n---\n")).map(|(h, _)| h.to_string());
            head.and_then(|h| {
                h.lines().find_map(|l| l.strip_prefix(&format!("{key}: ")).map(|v| v.trim().to_string()))
            })
        };
        let skills = discover(&root.join("skills"));
        assert!(skills.contains(&"foo-orchestrator".to_string()), "{skills:?}");
        for name in &skills {
            let text = fs::read_to_string(root.join("skills").join(name).join("SKILL.md")).unwrap();
            assert_eq!(field(&text, "name").as_deref(), Some(name.as_str()), "{name}");
            assert!(
                field(&text, "description").is_some_and(|d| d.len() > 40),
                "{name}: falta la descripción"
            );
            assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
        }
        for name in discover_subagents(&root.join("subagents")) {
            let text = fs::read_to_string(root.join("subagents").join(format!("{name}.md"))).unwrap();
            assert_eq!(field(&text, "name").as_deref(), Some(name.as_str()), "{name}");
            assert!(field(&text, "description").is_some_and(|d| d.len() > 40), "{name}");
        }
    }

    #[test]
    fn a_skill_taken_out_of_foo_loses_its_link_and_a_moved_folder_is_relinked() {
        let env = env("prune");
        skill(&env, "foo");
        skill(&env, "vieja");
        sync(&env, &["claude-code".into()]);
        fs::remove_dir_all(env.source.join("vieja")).unwrap();
        let report = sync(&env, &["claude-code".into()]);
        assert_eq!(report.pruned, ["claude-code/vieja"]);
        assert!(fs::symlink_metadata(env.home.join(".claude/skills/vieja")).is_err());
        assert!(env.home.join(".claude/skills/foo").exists(), "las otras quedan");
        // La carpeta de foo cambió de lugar: los enlaces viejos apuntan afuera y se rehacen.
        let moved = Env { source: env.home.join("foo-skills-2"), ..env.clone() };
        fs::rename(&env.source, &moved.source).unwrap();
        let report = sync(&moved, &["claude-code".into()]);
        assert_eq!(report.linked, ["claude-code/foo"], "{report:?}");
        assert_eq!(fs::read_link(env.home.join(".claude/skills/foo")).unwrap(), moved.source.join("foo"));
    }
}
