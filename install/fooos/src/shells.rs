//! La shell del usuario nuevo (bash, zsh o fish), su framework de fondo (oh-my-bash, oh-my-zsh,
//! oh-my-fish), el prompt (el de foo, como el de Taurus, o Starship) y los agentes de IA que se pueden
//! instalar. Decisiones: `docs/adr/0048-agentes-engram-y-skills.md`.
//!
//! Lo que se escribe en los archivos de arranque de la persona va en inglés: no depende del idioma
//! en que se corrió `fooos` y se lee igual con cualquier idioma del sistema.

use foo_i18n::Localizer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
}

impl Shell {
    pub fn parse(text: &str) -> Option<Shell> {
        match text.to_lowercase().as_str() {
            "bash" => Some(Shell::Bash),
            "zsh" => Some(Shell::Zsh),
            "fish" => Some(Shell::Fish),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
        }
    }

    /// El paquete (bash ya viene con `base`).
    pub fn package(self) -> Option<&'static str> {
        match self {
            Shell::Bash => None,
            Shell::Zsh => Some("zsh"),
            Shell::Fish => Some("fish"),
        }
    }

    pub fn path(self) -> String {
        format!("/bin/{}", self.name())
    }

    /// El framework que se instala de fondo: dónde se baja y adónde (en `/opt`, de solo lectura para el usuario).
    pub fn framework(self) -> (&'static str, &'static str) {
        match self {
            Shell::Bash => ("https://github.com/ohmybash/oh-my-bash", "/opt/oh-my-bash"),
            Shell::Zsh => ("https://github.com/ohmyzsh/ohmyzsh", "/opt/oh-my-zsh"),
            Shell::Fish => ("https://github.com/oh-my-fish/oh-my-fish", "/opt/oh-my-fish"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    /// El prompt de foo: estilo «ys» (como el de Taurus) con los colores de foo.
    Foo,
    Starship,
}

impl Prompt {
    pub fn parse(text: &str) -> Option<Prompt> {
        match text.to_lowercase().as_str() {
            "foo" => Some(Prompt::Foo),
            "starship" => Some(Prompt::Starship),
            _ => None,
        }
    }
}

const EXPORT: &str = "$HOME/.config/foo/export";

/// El `.bashrc` del usuario nuevo: lo básico, oh-my-bash sin tema y el prompt.
pub fn bashrc(prompt: Prompt) -> String {
    let prompt_part = match prompt {
        Prompt::Foo => format!("[ -f \"{EXPORT}/prompt.bash\" ] && . \"{EXPORT}/prompt.bash\"\n"),
        Prompt::Starship => format!(
            "export STARSHIP_CONFIG=\"{EXPORT}/starship.toml\"\ncommand -v starship >/dev/null && eval \"$(starship init bash)\"\n"
        ),
    };
    format!(
        "# ~/.bashrc: written by `fooos install`.\n\n\
         # If not running interactively, don't do anything.\n[[ $- != *i* ]] && return\n\n\
         alias ls='ls --color=auto'\nalias grep='grep --color=auto'\nPS1='[\\u@\\h \\W]\\$ '\n\n\
         # oh-my-bash (installed in /opt). No theme: the prompt comes from foo or Starship.\n\
         export OSH='/opt/oh-my-bash'\nOSH_THEME=\"\"\nOSH_CACHE_DIR=\"$HOME/.cache/oh-my-bash\"\n\
         DISABLE_AUTO_UPDATE=true\ncompletions=(git ssh)\naliases=(general)\nplugins=(git)\n\
         [[ -f $OSH/oh-my-bash.sh ]] && source \"$OSH/oh-my-bash.sh\"\n\n\
         # The prompt\n{prompt_part}"
    )
}

/// El `.zshrc`: oh-my-zsh sin tema y el prompt.
pub fn zshrc(prompt: Prompt) -> String {
    let prompt_part = match prompt {
        Prompt::Foo => format!("[[ -f \"{EXPORT}/prompt.zsh\" ]] && source \"{EXPORT}/prompt.zsh\"\n"),
        Prompt::Starship => format!(
            "export STARSHIP_CONFIG=\"{EXPORT}/starship.toml\"\n(( $+commands[starship] )) && eval \"$(starship init zsh)\"\n"
        ),
    };
    format!(
        "# ~/.zshrc: written by `fooos install`.\n\n\
         # oh-my-zsh (installed in /opt, which is read-only: what it writes goes to ~/.cache). No theme.\n\
         export ZSH=/opt/oh-my-zsh\nZSH_THEME=\"\"\nZSH_CACHE_DIR=\"$HOME/.cache/oh-my-zsh\"\n\
         ZSH_COMPDUMP=\"$HOME/.cache/oh-my-zsh/zcompdump\"\nmkdir -p \"$ZSH_CACHE_DIR\"\n\
         zstyle ':omz:update' mode disabled\nplugins=(git)\n\
         [[ -f $ZSH/oh-my-zsh.sh ]] && source \"$ZSH/oh-my-zsh.sh\"\n\n\
         HISTFILE=\"$HOME/.zsh_history\"\nHISTSIZE=5000\nSAVEHIST=5000\n\n\
         # The prompt\n{prompt_part}"
    )
}

/// El `config.fish`: oh-my-fish (si se instaló) y el prompt.
pub fn fish_config(prompt: Prompt) -> String {
    let prompt_part = match prompt {
        Prompt::Foo => "if test -f $HOME/.config/foo/export/prompt.fish\n    source $HOME/.config/foo/export/prompt.fish\nend\n".to_string(),
        Prompt::Starship => "set -gx STARSHIP_CONFIG $HOME/.config/foo/export/starship.toml\nif command -q starship\n    starship init fish | source\nend\n".to_string(),
    };
    format!(
        "# ~/.config/fish/config.fish: written by `fooos install`.\n\n\
         status is-interactive; or exit\n\n\
         # oh-my-fish (installed by fooos in ~/.local/share/omf), no theme.\n\
         if test -f $HOME/.local/share/omf/init.fish\n    source $HOME/.local/share/omf/init.fish\nend\n\n\
         # The prompt\n{prompt_part}"
    )
}

/// Dónde y qué se agrega para que niri arranque al entrar por la consola 1 (cada shell lee otro archivo
/// de login): `(ruta relativa a la casa, texto, marca)`. El `FUOS_NIRI` evita un bucle: `niri-session` se
/// ejecuta de nuevo como shell de login.
pub fn niri_login(shell: Shell) -> (&'static str, &'static str) {
    const SH: &str = "\n# foo: on login at console 1, start niri.\n# FUOS_NIRI prevents a loop: niri-session runs again as a login shell, which reads this file.\nif [ -z \"${WAYLAND_DISPLAY:-}\" ] && [ \"${XDG_VTNR:-}\" = \"1\" ] && [ -z \"${FUOS_NIRI:-}\" ]; then\n  export FUOS_NIRI=1\n  exec niri-session\nfi\n";
    const FISH: &str = "# foo: on login at console 1, start niri.\n# FUOS_NIRI prevents a loop: niri-session runs again as a login shell.\nif status is-login; and test -z \"$WAYLAND_DISPLAY\"; and test \"$XDG_VTNR\" = 1; and test -z \"$FUOS_NIRI\"\n    set -gx FUOS_NIRI 1\n    exec niri-session\nend\n";
    match shell {
        Shell::Bash => (".bash_profile", SH),
        Shell::Zsh => (".zprofile", SH),
        Shell::Fish => (".config/fish/conf.d/foo-niri.fish", FISH),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Terminal,
    Desktop,
}

/// Un agente de IA que se puede instalar.
#[derive(Debug, Clone, Copy)]
pub struct AgentDef {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    /// Cómo se instala (como una app de `--with`): un paquete de pacman, `any:nombre` (pacman si está, y si no
    /// el AUR) o `aur:nombre`.
    pub install: &'static str,
    /// El nombre que usa `engram setup` (solo los de terminal).
    pub engram: Option<&'static str>,
    /// El nombre que usa `foo skills sync`.
    pub skills: Option<&'static str>,
}

impl AgentDef {
    /// La aclaración que se muestra al lado del nombre, en el idioma de `loc`.
    pub fn note(&self, loc: &Localizer) -> String {
        match self.id {
            "claude-code" => "Anthropic".into(),
            "codex" => "OpenAI (AUR)".into(),
            "gemini-cli" => "Google".into(),
            "opencode" => t!("installer-agent-opencode-note" in loc),
            "claude-desktop" => t!("installer-agent-desktop-app-note" in loc),
            "codex-app" => t!("installer-agent-unofficial-note" in loc),
            _ => String::new(),
        }
    }
}

/// Los agentes (los paquetes salen de los repositorios de Arch/CachyOS y del AUR, mirados uno por uno).
pub const AGENTS: [AgentDef; 6] = [
    AgentDef {
        id: "claude-code",
        label: "Claude Code",
        kind: Kind::Terminal,
        install: "any:claude-code",
        engram: Some("claude-code"),
        skills: Some("claude-code"),
    },
    AgentDef {
        id: "codex",
        label: "Codex CLI",
        kind: Kind::Terminal,
        install: "any:openai-codex-bin",
        engram: Some("codex"),
        skills: Some("codex"),
    },
    AgentDef {
        id: "gemini-cli",
        label: "Gemini CLI",
        kind: Kind::Terminal,
        install: "gemini-cli",
        engram: Some("gemini-cli"),
        skills: Some("gemini-cli"),
    },
    AgentDef {
        id: "opencode",
        label: "OpenCode",
        kind: Kind::Terminal,
        install: "opencode",
        engram: Some("opencode"),
        skills: Some("opencode"),
    },
    AgentDef {
        id: "claude-desktop",
        label: "Claude Desktop",
        kind: Kind::Desktop,
        install: "any:claude-desktop",
        engram: None,
        skills: None,
    },
    AgentDef {
        id: "codex-app",
        label: "Codex (app)",
        kind: Kind::Desktop,
        install: "aur:codex-app-unofficial",
        engram: None,
        skills: None,
    },
];

pub fn agent(id: &str) -> Option<&'static AgentDef> {
    AGENTS.iter().find(|a| a.id == id)
}

pub fn valid_agent(id: &str) -> bool {
    agent(id).is_some()
}

/// Engram: la memoria de los agentes. Se instala solo si hay algún agente de terminal que lo use.
pub const ENGRAM_PACKAGE: &str = "aur:engram-bin";

/// Las apps (las entradas de `--with`) que hay que instalar para estos agentes, con Engram si alguno lo usa.
pub fn apps_for(agents: &[String]) -> Vec<String> {
    let mut apps: Vec<String> =
        agents.iter().filter_map(|id| agent(id)).map(|a| a.install.to_string()).collect();
    if !engram_slugs(agents).is_empty() {
        apps.push(ENGRAM_PACKAGE.to_string());
    }
    apps
}

/// Los agentes elegidos a los que Engram se configura (`engram setup <nombre>`).
pub fn engram_slugs(agents: &[String]) -> Vec<&'static str> {
    agents.iter().filter_map(|id| agent(id)).filter_map(|a| a.engram).collect()
}

/// Los agentes elegidos que leen skills (`foo skills sync --agent …`).
pub fn skills_agents(agents: &[String]) -> Vec<&'static str> {
    agents.iter().filter_map(|id| agent(id)).filter_map(|a| a.skills).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shells_prompts_and_agents_are_parsed_and_have_their_packages() {
        assert_eq!(Shell::parse("ZSH"), Some(Shell::Zsh));
        assert_eq!(Shell::parse("tcsh"), None);
        assert_eq!(
            (Shell::Bash.package(), Shell::Zsh.package(), Shell::Fish.package()),
            (None, Some("zsh"), Some("fish"))
        );
        assert_eq!(Shell::Fish.path(), "/bin/fish");
        assert_eq!(Prompt::parse("Starship"), Some(Prompt::Starship));
        assert!(Prompt::parse("p10k").is_none());
        assert!(valid_agent("codex") && !valid_agent("claude; rm -rf /"));
    }

    #[test]
    fn each_shell_gets_its_framework_without_a_theme_and_the_chosen_prompt() {
        let bash = bashrc(Prompt::Foo);
        assert!(bash.contains("OSH_THEME=\"\"") && bash.contains("export OSH='/opt/oh-my-bash'"), "{bash}");
        assert!(
            bash.contains(". \"$HOME/.config/foo/export/prompt.bash\"") && !bash.contains("starship init"),
            "{bash}"
        );
        assert!(
            bashrc(Prompt::Starship).contains("starship init bash")
                && bashrc(Prompt::Starship).contains("STARSHIP_CONFIG")
        );
        let zsh = zshrc(Prompt::Foo);
        assert!(
            zsh.contains("ZSH_THEME=\"\"") && zsh.contains("/opt/oh-my-zsh") && zsh.contains("prompt.zsh"),
            "{zsh}"
        );
        // /opt no se puede escribir: la caché y el volcado de completado van a la casa.
        assert!(zsh.contains("ZSH_CACHE_DIR=\"$HOME/.cache/oh-my-zsh\"") && zsh.contains("ZSH_COMPDUMP"));
        assert!(zshrc(Prompt::Starship).contains("starship init zsh"));
        let fish = fish_config(Prompt::Foo);
        assert!(fish.contains("omf/init.fish") && fish.contains("prompt.fish"), "{fish}");
        assert!(fish_config(Prompt::Starship).contains("starship init fish | source"));
        for (shell, url) in [(Shell::Bash, "ohmybash"), (Shell::Zsh, "ohmyzsh"), (Shell::Fish, "oh-my-fish")]
        {
            assert!(shell.framework().0.contains(url) && shell.framework().1.starts_with("/opt/"));
        }
    }

    /// Con `FUOS_RC_OUT=<carpeta>` deja los archivos de arranque escritos, para probarlos con las shells de verdad.
    #[test]
    fn rc_files_can_be_dumped_for_manual_checks() {
        let Some(dir) = std::env::var_os("FUOS_RC_OUT").map(std::path::PathBuf::from) else { return };
        std::fs::create_dir_all(&dir).unwrap();
        for (prompt, tag) in [(Prompt::Foo, "foo"), (Prompt::Starship, "starship")] {
            std::fs::write(dir.join(format!("bashrc-{tag}")), bashrc(prompt)).unwrap();
            std::fs::write(dir.join(format!("zshrc-{tag}")), zshrc(prompt)).unwrap();
            std::fs::write(dir.join(format!("config-{tag}.fish")), fish_config(prompt)).unwrap();
        }
    }

    #[test]
    fn niri_starts_from_the_login_file_of_each_shell_with_the_loop_guard() {
        for (shell, file) in [
            (Shell::Bash, ".bash_profile"),
            (Shell::Zsh, ".zprofile"),
            (Shell::Fish, ".config/fish/conf.d/foo-niri.fish"),
        ] {
            let (path, text) = niri_login(shell);
            assert_eq!(path, file);
            assert!(
                text.contains("# foo: on login at console 1")
                    && text.contains("FUOS_NIRI")
                    && text.contains("niri-session"),
                "{text}"
            );
            // La guardia se marca antes de ejecutar (si no, bucle infinito).
            assert!(
                text.find("FUOS_NIRI 1").or(text.find("FUOS_NIRI=1")).unwrap()
                    < text.find("exec niri-session").unwrap()
            );
        }
    }

    #[test]
    fn agents_map_to_packages_engram_and_skills_and_desktop_ones_do_not_get_engram() {
        let chosen: Vec<String> =
            ["claude-code", "gemini-cli", "claude-desktop"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            apps_for(&chosen),
            ["any:claude-code", "gemini-cli", "any:claude-desktop", ENGRAM_PACKAGE]
        );
        assert_eq!(engram_slugs(&chosen), ["claude-code", "gemini-cli"]);
        assert_eq!(skills_agents(&chosen), ["claude-code", "gemini-cli"]);
        // Solo de escritorio: no hay Engram ni skills.
        let only_desktop = vec!["codex-app".to_string()];
        assert_eq!(apps_for(&only_desktop), ["aur:codex-app-unofficial"]);
        assert!(engram_slugs(&only_desktop).is_empty() && skills_agents(&only_desktop).is_empty());
        assert!(apps_for(&[]).is_empty());
        assert_eq!(AGENTS.iter().filter(|a| a.kind == Kind::Terminal).count(), 4);
    }
}
