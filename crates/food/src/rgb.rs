//! Las luces RGB: si OpenRGB está instalado, `food` deja corriendo su servidor (`openrgb --server`) y,
//! al arrancar, vuelve a aplicar lo que se eligió (`foo rgb set`, Ajustes › RGB).
//!
//! Sin el servidor, cada `openrgb` del CLI revisa todo el hardware (25 s en la máquina de desarrollo,
//! con la RAM por I2C); con él, contesta enseguida. Si ya hay un servidor (la app de OpenRGB abierta),
//! se usa ese. Si OpenRGB se instala con `food` andando, el servidor arranca en la próxima vuelta. El
//! proceso muere con `food` (`PR_SET_PDEATHSIG`). Decisiones: docs/adr/0040-rgb-lighting.md.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;
use foo_system::rgb::{self, Env};

/// Cada cuánto se mira si el servidor sigue andando (y si se instaló OpenRGB).
const CHECK_EVERY: Duration = Duration::from_secs(10);
/// Un servidor que dura menos que esto «se cerró enseguida»: se espera antes de reintentar.
const QUICK_EXIT: Duration = Duration::from_secs(10);
const RETRY_AFTER: Duration = Duration::from_secs(120);
/// Cuánto se espera a que el servidor recién arrancado abra su puerto.
const PORT_WAIT: Duration = Duration::from_secs(10);
/// Cuánto se espera a que el servidor detecte lo guardado antes de aplicar lo que haya.
const DETECT_WAIT: Duration = Duration::from_secs(90);

pub fn start() {
    thread::spawn(|| {
        let env = Env::system();
        let path = foo_config::path().with_file_name(rgb::SAVED_FILE);
        let mut server: Option<(Child, Instant)> = None;
        let mut retry_at: Option<Instant> = None;
        let mut restored = false;
        loop {
            let now = Instant::now();
            if let Some((child, started)) = &mut server {
                if !matches!(child.try_wait(), Ok(None)) {
                    eprintln!("food: {}", t!("food-rgb-server-exited"));
                    if now.saturating_duration_since(*started) < QUICK_EXIT {
                        retry_at = Some(now + RETRY_AFTER);
                    }
                    server = None;
                }
            }
            let may_start = retry_at.map_or(true, |at| now >= at);
            if server.is_none() && may_start && env.openrgb_installed() && !rgb::server_listening() {
                match spawn(&env.program) {
                    Ok(child) => {
                        server = Some((child, now));
                        // Hasta que abre el puerto, un `openrgb` del CLI detectaría por su cuenta, a la
                        // vez que el servidor (dos procesos en el bus I2C): se espera.
                        let deadline = Instant::now() + PORT_WAIT;
                        while !rgb::server_listening() && Instant::now() < deadline {
                            thread::sleep(Duration::from_millis(250));
                        }
                    }
                    Err(e) => {
                        eprintln!("food: {}", t!("food-rgb-server-failed", reason = e.to_string()));
                        retry_at = Some(now + RETRY_AFTER);
                    }
                }
            }
            if !restored {
                restored = true;
                // Con un servidor, se espera a que detecte lo guardado; sin OpenRGB (solo LEDs del
                // kernel) o sin servidor, se aplica una vez lo que haya.
                let wait = if rgb::server_listening() { DETECT_WAIT } else { Duration::ZERO };
                if let Err(e) = rgb::restore_in(&env, &path, wait) {
                    eprintln!("food: {}", t!("food-rgb-restore-failed", error = e.to_string()));
                }
            }
            thread::sleep(CHECK_EVERY);
        }
    });
}

fn spawn(program: &str) -> std::io::Result<Child> {
    let mut cmd = Command::new(program);
    cmd.args(rgb::SERVER_ARGS).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: en el hijo, antes del exec, solo se llama a `prctl` (seguro después de fork). La señal
    // llega cuando termina el hilo que lo creó, que vive lo que `food`.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    cmd.spawn()
}
