//! Correr programas. Todo lo que `fooos` hace en el sistema pasa por acá, así las pruebas lo
//! reemplazan por uno de mentira y nunca tocan la máquina.

use std::fmt;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Un programa con sus argumentos.
#[derive(Clone, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
    /// Lo que se le escribe en la entrada (por ejemplo `usuario:contraseña` para `chpasswd`). Nunca
    /// se muestra: ni en `display` ni en `Debug`.
    pub stdin: Option<String>,
}

impl fmt::Debug for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cmd")
            .field("program", &self.program)
            .field("args", &self.args)
            .field("stdin", &self.stdin.as_ref().map(|_| "<oculto>"))
            .finish()
    }
}

impl Cmd {
    pub fn new<S: AsRef<str>>(program: &str, args: &[S]) -> Cmd {
        Cmd {
            program: program.into(),
            args: args.iter().map(|a| a.as_ref().to_string()).collect(),
            env: Vec::new(),
            cwd: None,
            stdin: None,
        }
    }

    /// Le escribe `text` en la entrada (una contraseña, por ejemplo): no se muestra en ningún lado.
    pub fn stdin(mut self, text: impl Into<String>) -> Cmd {
        self.stdin = Some(text.into());
        self
    }

    pub fn env(mut self, key: &str, value: impl Into<String>) -> Cmd {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Cmd {
        self.cwd = Some(dir.into());
        self
    }

    /// Cómo se escribiría en una terminal (para mostrarlo; con comillas si hace falta).
    pub fn display(&self) -> String {
        let quote = |s: &str| {
            if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./=:+@%,".contains(c)) {
                s.to_string()
            } else {
                format!("'{}'", s.replace('\'', "'\\''"))
            }
        };
        let env: String = self.env.iter().map(|(k, v)| format!("{k}={} ", quote(v))).collect();
        let args: String = self.args.iter().map(|a| format!(" {}", quote(a))).collect();
        format!("{env}{}{args}", self.program)
    }
}

pub trait Runner {
    /// Corre el programa con la terminal de `fooos` (las preguntas de `sudo` y `pacman` se ven y se
    /// contestan) y devuelve el código de salida.
    fn status(&mut self, cmd: &Cmd) -> io::Result<i32>;
    /// Corre el programa en silencio y devuelve el código de salida y lo que escribió.
    fn output(&mut self, cmd: &Cmd) -> io::Result<(i32, String)>;
}

/// El de verdad.
pub struct System;

fn build(cmd: &Cmd) -> Command {
    let mut command = Command::new(&cmd.program);
    command.args(&cmd.args).envs(cmd.env.iter().map(|(k, v)| (k, v)));
    if let Some(dir) = &cmd.cwd {
        command.current_dir(dir);
    }
    command
}

/// Corre `command` escribiéndole `text` en la entrada y devuelve lo que salió.
fn with_stdin(mut command: Command, text: &str) -> io::Result<std::process::Output> {
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    if let Some(mut pipe) = child.stdin.take() {
        // Si el programa termina sin leer, escribir da «tubería rota»: no es un error nuestro.
        let _ = pipe.write_all(text.as_bytes());
    }
    child.wait_with_output()
}

impl Runner for System {
    fn status(&mut self, cmd: &Cmd) -> io::Result<i32> {
        // Una señal (Ctrl+C) no da código: se cuenta como fallo.
        match &cmd.stdin {
            Some(text) => {
                let mut command = build(cmd);
                command.stdout(Stdio::inherit()).stderr(Stdio::inherit());
                Ok(with_stdin(command, text)?.status.code().unwrap_or(-1))
            }
            None => Ok(build(cmd).status()?.code().unwrap_or(-1)),
        }
    }

    fn output(&mut self, cmd: &Cmd) -> io::Result<(i32, String)> {
        let mut command = build(cmd);
        // `spawn` (a diferencia de `output`) no captura la salida sola.
        command.stdout(Stdio::piped()).stderr(Stdio::null());
        let out = match &cmd.stdin {
            Some(text) => with_stdin(command, text)?,
            None => command.stdin(Stdio::null()).output()?,
        };
        Ok((out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_shown_the_way_a_terminal_would_take_them() {
        let cmd = Cmd::new("sudo", &["pacman", "-S", "--needed", "base-devel"]);
        assert_eq!(cmd.display(), "sudo pacman -S --needed base-devel");
        let cmd = Cmd::new("makepkg", &["-sf"]).env("BUILDDIR", "/tmp/a b").cwd("/x");
        assert_eq!(cmd.display(), "BUILDDIR='/tmp/a b' makepkg -sf");
        assert_eq!(Cmd::new("echo", &["it's", ""]).display(), "echo 'it'\\''s' ''");
    }

    #[test]
    fn a_secret_given_on_stdin_reaches_the_program_and_is_never_shown() {
        let cmd = Cmd::new("cat", &[] as &[&str]).stdin("usuario:clave-secreta\n");
        assert!(!cmd.display().contains("secreta") && !format!("{cmd:?}").contains("secreta"));
        assert!(format!("{cmd:?}").contains("<oculto>"));
        let (code, out) = System.output(&cmd).unwrap();
        assert_eq!((code, out.as_str()), (0, "usuario:clave-secreta\n"));
        // Un programa que no lee su entrada no rompe a quien escribe.
        let quiet = Cmd::new("sh", &["-c", "exit 4"]).stdin("x".repeat(1_000_000));
        assert_eq!(System.status(&quiet).unwrap(), 4);
    }

    #[test]
    fn the_real_runner_reports_exit_codes_and_output() {
        let mut system = System;
        assert_eq!(system.status(&Cmd::new("sh", &["-c", "exit 3"])).unwrap(), 3);
        let (code, out) = system.output(&Cmd::new("sh", &["-c", "echo hola; exit 1"])).unwrap();
        assert_eq!((code, out.trim()), (1, "hola"));
        let (_, out) =
            system.output(&Cmd::new("sh", &["-c", "echo $FUOS_T; pwd"]).env("FUOS_T", "x").cwd("/")).unwrap();
        assert_eq!(out.lines().collect::<Vec<_>>(), ["x", "/"]);
        assert!(system.status(&Cmd::new("/no/existe/fooos-prueba", &[] as &[&str])).is_err());
    }
}
