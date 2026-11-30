//! Ejecuta herramientas externas (`wpctl`, `nmcli`, `busctl`) con límite de tiempo.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;

use crate::Error;

/// Límite de las lecturas.
const TIMEOUT: Duration = Duration::from_secs(3);

/// Por qué falló una herramienta externa.
#[derive(Debug)]
pub(crate) enum ExecError {
    /// El programa no existe.
    Missing,
    /// Falló, se colgó o terminó con error; trae lo que escribió en stderr.
    Failed(String),
}

impl ExecError {
    /// Convierte el fallo en un [`Error`] con un mensaje útil. `tool` es el programa
    /// (`wpctl`...) y `what` lo que hace falta (`PipeWire`...).
    pub(crate) fn into_error(self, tool: &str, what: &str) -> Error {
        match self {
            ExecError::Missing => Error::Unavailable(t!("system-tool-missing", tool = tool, what = what)),
            ExecError::Failed(msg) if msg.is_empty() => Error::Failed(t!("system-tool-failed", tool = tool)),
            ExecError::Failed(msg) => Error::Failed(msg),
        }
    }
}

/// Corre `program` y devuelve su salida estándar si terminó bien dentro del límite de tiempo.
/// Devuelve `None` si no existe, falla o se cuelga (en ese caso se lo mata).
pub(crate) fn run(program: &str, args: &[&str]) -> Option<String> {
    run_checked(program, args, TIMEOUT).ok()
}

/// Como [`run`], pero con límite de tiempo a medida y el motivo del fallo.
pub(crate) fn run_checked(program: &str, args: &[&str], timeout: Duration) -> Result<String, ExecError> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => ExecError::Missing,
            _ => ExecError::Failed(e.to_string()),
        })?;

    // Las salidas se leen en otros hilos para que un proceso que escribe mucho no se bloquee.
    let reader = |mut pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut text = String::new();
            let _ = pipe.read_to_string(&mut text);
            text
        })
    };
    let out = reader(Box::new(child.stdout.take().expect("stdout con pipe")));
    let err = reader(Box::new(child.stderr.take().expect("stderr con pipe")));

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();

    match status {
        Some(status) if status.success() => Ok(stdout),
        Some(_) => Err(ExecError::Failed(first_line(&stderr))),
        None => Err(ExecError::Failed(t!("system-tool-timeout", program = program))),
    }
}

/// Primera línea útil del mensaje de error: sin los avisos (`Warning:`, que nmcli suele mandar
/// por stderr) y sin los prefijos `Error: ` (nmcli) ni `Call failed: ` (busctl).
fn first_line(text: &str) -> String {
    let line =
        text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("Warning:")).unwrap_or("");
    let line = line.strip_prefix("Error: ").unwrap_or(line);
    line.strip_prefix("Call failed: ").unwrap_or(line).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_output() {
        assert_eq!(run("echo", &["hola"]).as_deref(), Some("hola\n"));
    }

    #[test]
    fn missing_program_or_failure_is_none() {
        assert!(run("foo-no-existe-este-programa", &[]).is_none());
        assert!(run("false", &[]).is_none());
    }

    #[test]
    fn reports_why_it_failed() {
        let t = Duration::from_secs(3);
        assert!(matches!(run_checked("foo-no-existe-este-programa", &[], t), Err(ExecError::Missing)));
        let Err(ExecError::Failed(msg)) =
            run_checked("sh", &["-c", "echo 'Error: ya conectado' >&2; exit 1"], t)
        else {
            panic!("debería fallar");
        };
        assert_eq!(msg, "ya conectado");
        let Err(ExecError::Failed(msg)) =
            run_checked("sh", &["-c", "echo 'Call failed: Not Connected' >&2; exit 1"], t)
        else {
            panic!("debería fallar");
        };
        assert_eq!(msg, "Not Connected");
        // Los avisos de nmcli no tapan el error de verdad.
        let Err(ExecError::Failed(msg)) = run_checked(
            "sh",
            &["-c", "echo 'Warning: versiones distintas' >&2; echo 'Error: sin secretos' >&2; exit 1"],
            t,
        ) else {
            panic!("debería fallar");
        };
        assert_eq!(msg, "sin secretos");
    }

    #[test]
    fn kills_what_hangs() {
        let start = Instant::now();
        let result = run_checked("sleep", &["10"], Duration::from_millis(200));
        assert!(matches!(result, Err(ExecError::Failed(_))));
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
