//! `foo skills`: las skills de foo en los agentes de código (Claude Code, OpenCode, Codex, Gemini CLI).
//! Decisiones: docs/adr/0048-agentes-engram-y-skills.md.

use foo_agent::skills::{self, Env};
use foo_config::Error as ConfigError;
use foo_i18n::t;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo skills ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["skills", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn usage() -> CliError {
    CliError::Usage(t!("cli-skills-usage"))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    let env = Env::system();
    match args {
        [] | ["list"] => {
            let found = skills::discover(&env.source);
            if json {
                let agents: Vec<_> = skills::AGENTS
                    .iter()
                    .map(|a| json!({ "agent": a, "dir": env.skills_dir(a), "in_use": env.agent_home(a).is_some_and(|d| d.is_dir()) }))
                    .collect();
                return print_json(&json!({ "source": env.source, "skills": found, "agents": agents }));
            }
            println!("{}", t!("cli-skills-source", path = env.source.display().to_string()));
            if found.is_empty() {
                println!("  {}", t!("cli-skills-none"));
            }
            for name in &found {
                println!("  {name}");
            }
            for agent in skills::AGENTS {
                let used = env.agent_home(agent).is_some_and(|d| d.is_dir());
                let unused =
                    if used { String::new() } else { format!("  {}", t!("cli-skills-agent-unused")) };
                println!(
                    "{agent:<12} {}{unused}",
                    env.skills_dir(agent).map(|d| d.display().to_string()).unwrap_or_default()
                );
            }
            Ok(())
        }
        ["sync"] => sync(&env, &[], json),
        ["sync", "--agent", list] => {
            let names: Vec<String> =
                list.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if names.is_empty() {
                return Err(usage());
            }
            sync(&env, &names, json)
        }
        _ => Err(usage()),
    }
}

fn sync(env: &Env, agents: &[String], json: bool) -> Result<(), CliError> {
    let report = skills::sync(env, agents);
    if json {
        print_json(&report)?;
    } else {
        for l in &report.linked {
            println!("{}", t!("cli-skills-linked", name = l.to_string()));
        }
        for s in &report.skipped {
            println!("{}", t!("cli-skills-skipped", name = s.to_string()));
        }
        for p in &report.pruned {
            println!("{}", t!("cli-skills-pruned", name = p.to_string()));
        }
        for e in &report.errors {
            eprintln!("foo: {e}");
        }
        if report.linked.is_empty()
            && report.unchanged.is_empty()
            && report.errors.is_empty()
            && report.skipped.is_empty()
        {
            println!("{}", t!("cli-skills-no-changes", path = env.source.display().to_string()));
        }
    }
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(CliError::Config(ConfigError::Io(std::io::Error::other(t!("cli-skills-some-failed")))))
    }
}
