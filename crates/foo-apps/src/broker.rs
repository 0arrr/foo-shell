//! Ayudante privilegiado para instalar paquetes del AUR con **menos contraseñas**
//! (ver `docs/adr/0015-ayudante-privilegiado-del-aur.md`).
//!
//! Un paquete del AUR hace que `yay` llame a `pkexec` una vez por cada paso de pacman, y cada
//! llamada pide la contraseña. Para pedirla una sola vez para los pasos livianos, un único
//! `pkexec` arranca este ayudante (`foo package broker`), que corre como root y escucha en un
//! socket que solo puede abrir quien lo autorizó. `yay` o `paru` se lanzan con `--sudo foo`: cada paso
//! `foo pacman ...` pasa por [`classify`] y, si es uno de los dos permitidos, se manda al ayudante.
//!
//! **Qué hace el ayudante, y qué no.** Solo dos cosas, con los flags armados por él mismo
//! (nada de lo que llega se usa como opción de pacman):
//!
//! - `pacman -S --needed --noconfirm`: instalar dependencias **de los repositorios**.
//! - `pacman -D --asdeps|--asexplicit`: cambiar el motivo de instalación.
//!
//! **El `pacman -U`, que instala el archivo compilado, nunca pasa por acá**: siempre va con su
//! propio `pkexec`, y el diálogo muestra los archivos exactos. Es a propósito: mientras `yay`
//! compila, corre código de terceros (el `build()` del `PKGBUILD`) con el usuario, y ese código
//! también podría hablarle al socket. Con solo `-S` de repositorio y `-D` lo máximo que logra es
//! instalar un paquete de los repositorios oficiales o cambiar su motivo de instalación, pero no
//! instalar un archivo propio como root.

use std::fmt;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;

use crate::packages::valid_name;

/// El archivo de configuración de pacman que se usa siempre. `yay` lo pasa con `--config`; si trae
/// otro, el paso no se acepta.
pub const PACMAN_CONF: &str = "/etc/pacman.conf";

/// Prefijo de la última línea de una respuesta: `foo-exit:<código>`.
const EXIT_PREFIX: &str = "foo-exit:";

/// Cuántos paquetes puede traer un pedido (por encima de esto no es un paso normal de `yay`).
const MAX_PACKAGES: usize = 64;

/// Cuánto vive el ayudante como máximo si nadie le avisa que terminó.
pub const DEFAULT_DEADLINE: Duration = Duration::from_secs(30 * 60);

/// Variable de entorno que le dice a `foo pacman` dónde está el socket del ayudante.
pub const SOCKET_ENV: &str = "FOO_BROKER_SOCKET";

/// Con `FOO_BROKER_ALLOW_UNTRUSTED=1` se permite usar el ayudante aunque `foo` no esté instalado
/// en un lugar de root. Solo para desarrollo: ver [`trusted_binary`].
pub const ALLOW_UNTRUSTED_ENV: &str = "FOO_BROKER_ALLOW_UNTRUSTED";

/// El motivo de instalación que se le pone a un paquete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Instalado como dependencia (`--asdeps`).
    Dependency,
    /// Instalado a pedido (`--asexplicit`).
    Explicit,
}

/// Un pedido al ayudante. No hay otros: cualquier cosa distinta se rechaza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Instalar paquetes de los repositorios.
    Sync(Vec<String>),
    /// Cambiar el motivo de instalación de paquetes ya instalados.
    Database(Reason, Vec<String>),
    /// Terminar: el ayudante se apaga.
    Done,
}

/// Por qué se rechazó un pedido.
#[derive(Debug, PartialEq, Eq)]
pub struct Rejected(pub String);

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Un nombre que pacman acepta para un paquete: `nombre` o `repo/nombre`.
fn valid_package(text: &str) -> bool {
    match text.split_once('/') {
        Some((repo, name)) => {
            !repo.is_empty()
                // Un nombre de repositorio empieza con letra o número (no `-`, no `..`).
                && repo.starts_with(|c: char| c.is_ascii_alphanumeric())
                && repo.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
                && valid_name(name)
        }
        None => valid_name(text),
    }
}

fn valid_packages(packages: &[String]) -> bool {
    !packages.is_empty() && packages.len() <= MAX_PACKAGES && packages.iter().all(|p| valid_package(p))
}

impl Request {
    /// La línea que viaja por el socket: `sync <paquetes>`, `asdeps <paquetes>`,
    /// `asexplicit <paquetes>` o `done`.
    pub fn to_line(&self) -> String {
        match self {
            Request::Sync(packages) => format!("sync {}", packages.join(" ")),
            Request::Database(Reason::Dependency, packages) => format!("asdeps {}", packages.join(" ")),
            Request::Database(Reason::Explicit, packages) => format!("asexplicit {}", packages.join(" ")),
            Request::Done => "done".to_string(),
        }
    }

    /// Lo contrario de [`Request::to_line`], **validando todo**: esto es lo que recibe un proceso
    /// root desde un socket al que puede hablarle cualquier proceso del usuario.
    pub fn parse_line(line: &str) -> Result<Request, Rejected> {
        let mut words = line.split_whitespace();
        let command = words.next().ok_or_else(|| Rejected(t!("apps-broker-empty-request")))?;
        let packages: Vec<String> = words.map(str::to_string).collect();
        let reject = |what: &str| Rejected(t!("apps-broker-request-not-allowed", request = what));
        match command {
            "done" if packages.is_empty() => Ok(Request::Done),
            "sync" | "asdeps" | "asexplicit" => {
                if !valid_packages(&packages) {
                    return Err(Rejected(t!("apps-broker-invalid-package-names")));
                }
                Ok(match command {
                    "sync" => Request::Sync(packages),
                    "asdeps" => Request::Database(Reason::Dependency, packages),
                    _ => Request::Database(Reason::Explicit, packages),
                })
            }
            other => Err(reject(other)),
        }
    }

    /// Los argumentos de `pacman` que corresponden. Los arma el ayudante: ninguna opción viene
    /// del pedido.
    pub fn pacman_args(&self) -> Option<Vec<String>> {
        let mut args: Vec<String> = Vec::new();
        let packages = match self {
            Request::Sync(packages) => {
                args.extend(["-S", "--needed", "--noconfirm"].map(String::from));
                packages
            }
            Request::Database(reason, packages) => {
                let flag = if *reason == Reason::Dependency { "--asdeps" } else { "--asexplicit" };
                args.extend(["-D", "-q", flag, "--noconfirm"].map(String::from));
                packages
            }
            Request::Done => return None,
        };
        args.extend(["--config", PACMAN_CONF, "--"].map(String::from));
        args.extend(packages.iter().cloned());
        Some(args)
    }
}

/// Decide si los argumentos que `yay` o `paru` le pasaron a `pacman` son uno de los pasos que el
/// ayudante puede hacer. Es **estricto**: una opción desconocida, otro `--config` o un nombre raro
/// devuelven `None`, y entonces el paso va por un `pkexec` normal.
///
/// Los dos escriben distinto lo mismo (`yay`: `-S ... --config /etc/pacman.conf -- x`; `paru`:
/// `--sync ... -- x`, sin `--config`), así que se aceptan las dos formas. `--config` es opcional
/// porque pacman usa `/etc/pacman.conf` de todos modos, pero si aparece tiene que ser ese.
pub fn classify(args: &[String]) -> Option<Request> {
    let (operation, rest) = args.split_first()?;
    let sync = match operation.as_str() {
        "-S" | "--sync" => true,
        "-D" | "--database" => false,
        _ => return None,
    };
    // Siempre con `--` antes de los nombres, como lo mandan los dos: sin él no es un paso conocido.
    let at = rest.iter().position(|a| a == "--")?;
    let (flags, packages) = (&rest[..at], rest[at + 1..].to_vec());
    if !valid_packages(&packages) {
        return None;
    }

    let mut reason = None;
    let mut iter = flags.iter();
    while let Some(flag) = iter.next() {
        match (sync, flag.as_str()) {
            (true, "--needed" | "--noconfirm") | (false, "-q" | "--quiet" | "--noconfirm") => {}
            (false, "--asdeps") if reason.is_none() => reason = Some(Reason::Dependency),
            (false, "--asexplicit") if reason.is_none() => reason = Some(Reason::Explicit),
            (_, "--config") if iter.next().map(String::as_str) == Some(PACMAN_CONF) => {}
            _ => return None,
        }
    }
    match (sync, reason) {
        (true, None) => Some(Request::Sync(packages)),
        (false, Some(reason)) => Some(Request::Database(reason, packages)),
        _ => None,
    }
}

/// Opciones del servidor (para poder probarlo con un `pacman` de mentira).
pub struct Options {
    /// El `pacman` que se corre.
    pub pacman: PathBuf,
    /// Cuánto vive como máximo.
    pub deadline: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Options { pacman: PathBuf::from("/usr/bin/pacman"), deadline: DEFAULT_DEADLINE }
    }
}

/// Corre el ayudante: escucha en `socket` hasta que llegue `done` o pase el plazo.
///
/// El socket se crea con un nombre provisional, se le da `uid` como dueño con permisos `0600` y
/// recién entonces se le pone su nombre definitivo. Así, quien espera a que exista el archivo
/// siempre lo encuentra ya listo, y mientras tanto nadie más que root puede abrirlo.
pub fn serve(socket: &Path, uid: u32, options: &Options) -> io::Result<()> {
    // La ruta la eligió el usuario y esto corre como root: la carpeta tiene que ser suya y no
    // estar abierta a otros, para que no se pueda usar esto para crear sockets en cualquier lado.
    let parent = socket
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, t!("apps-broker-path-without-folder")))?;
    let meta = std::fs::symlink_metadata(parent)?;
    if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o022 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            t!("apps-broker-unsafe-folder", path = parent.display().to_string()),
        ));
    }
    let staging = socket.with_extension("sock.tmp");
    let _ = std::fs::remove_file(&staging);
    let listener = UnixListener::bind(&staging)?;
    let ready = (|| {
        std::os::unix::fs::chown(&staging, Some(uid), None)?;
        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o600))?;
        std::fs::rename(&staging, socket)
    })();
    if let Err(e) = ready {
        let _ = std::fs::remove_file(&staging);
        return Err(e);
    }
    listener.set_nonblocking(true)?;

    let started = Instant::now();
    let result = loop {
        if started.elapsed() > options.deadline {
            break Ok(());
        }
        match listener.accept() {
            Ok((stream, _)) => {
                if handle(stream, options) == Flow::Stop {
                    break Ok(());
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(100)),
            Err(e) => break Err(e),
        }
    };
    let _ = std::fs::remove_file(socket);
    result
}

#[derive(PartialEq, Eq)]
enum Flow {
    Continue,
    Stop,
}

/// Atiende una conexión: lee **una** línea, la valida, corre `pacman` y responde con su salida y,
/// al final, `foo-exit:<código>`.
fn handle(mut stream: UnixStream, options: &Options) -> Flow {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut line = String::new();
    // Un tope de tamaño: nadie legítimo manda más que unos cuantos nombres.
    let read = BufReader::new(&stream).take(16 * 1024).read_line(&mut line);
    let finish = |mut stream: UnixStream, code: i32| {
        let _ = writeln!(stream, "\n{EXIT_PREFIX}{code}");
    };
    if read.is_err() {
        finish(stream, 2);
        return Flow::Continue;
    }
    match Request::parse_line(&line) {
        Err(rejected) => {
            let _ = writeln!(stream, "foo: {rejected}");
            finish(stream, 2);
            Flow::Continue
        }
        Ok(Request::Done) => {
            finish(stream, 0);
            Flow::Stop
        }
        Ok(request) => {
            let args = request.pacman_args().unwrap_or_default();
            let code = match (stream.try_clone(), stream.try_clone()) {
                (Ok(out), Ok(err)) => Command::new(&options.pacman)
                    .args(&args)
                    .env_clear()
                    .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
                    .stdin(Stdio::null())
                    // La salida de pacman va directo al socket.
                    .stdout(Stdio::from(std::os::fd::OwnedFd::from(out)))
                    .stderr(Stdio::from(std::os::fd::OwnedFd::from(err)))
                    .status()
                    .ok()
                    .and_then(|s| s.code())
                    .unwrap_or(1),
                _ => 1,
            };
            finish(stream, code);
            Flow::Continue
        }
    }
}

/// Le manda `request` al ayudante que escucha en `socket`. Escribe en `out` la salida de pacman
/// y devuelve su código de salida. Falla si no se puede hablar con el ayudante.
pub fn send(socket: &Path, request: &Request, out: &mut impl Write) -> io::Result<i32> {
    let mut stream = UnixStream::connect(socket)?;
    writeln!(stream, "{}", request.to_line())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response)?;
    let text = String::from_utf8_lossy(&response);
    let trimmed = text.trim_end();
    let (body, last) = trimmed.rsplit_once('\n').unwrap_or(("", trimmed));
    let code = last
        .strip_prefix(EXIT_PREFIX)
        .and_then(|n| n.trim().parse::<i32>().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, t!("apps-broker-incomplete-response")))?;
    out.write_all(body.trim_end_matches('\n').as_bytes())?;
    if !body.is_empty() {
        out.write_all(b"\n")?;
    }
    Ok(code)
}

/// ¿`path` y todas sus carpetas son de root y nadie más puede escribirlas? Si no, otro proceso
/// del usuario podría cambiar el programa que `pkexec` corre como root.
fn owned_by_root_all_the_way(path: &Path) -> bool {
    let Ok(real) = path.canonicalize() else { return false };
    let mut current: Option<&Path> = Some(&real);
    while let Some(p) = current {
        let Ok(meta) = std::fs::metadata(p) else { return false };
        if meta.uid() != 0 || meta.mode() & 0o022 != 0 {
            return false;
        }
        current = p.parent();
    }
    true
}

/// El `foo` que se puede pasar a `pkexec` para que lo corra como root, o `None` si no es de
/// fiar. Lo es si está instalado en un lugar que solo root puede modificar (por ejemplo
/// `/usr/bin/foo`): si estuviera en tu carpeta personal, cualquier programa tuyo podría
/// reemplazarlo y el próximo `pkexec` lo correría como root. Con `FOO_BROKER_ALLOW_UNTRUSTED=1`
/// se acepta igual (para desarrollar con `target/debug/foo`).
pub fn trusted_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let allow = std::env::var_os(ALLOW_UNTRUSTED_ENV).is_some_and(|v| v == "1");
    (allow || owned_by_root_all_the_way(&exe)).then_some(exe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    // ---- lo que `yay` realmente llama (copiado de /var/log/pacman.log) ----

    #[test]
    fn classifies_what_yay_really_runs() {
        let sync = strings(&[
            "-S",
            "--needed",
            "--noconfirm",
            "--config",
            "/etc/pacman.conf",
            "--",
            "extra/help2man",
        ]);
        assert_eq!(classify(&sync), Some(Request::Sync(strings(&["extra/help2man"]))));
        let deps = strings(&[
            "-D",
            "-q",
            "--asdeps",
            "--noconfirm",
            "--config",
            "/etc/pacman.conf",
            "--",
            "help2man",
        ]);
        assert_eq!(classify(&deps), Some(Request::Database(Reason::Dependency, strings(&["help2man"]))));
        let explicit = strings(&[
            "-D",
            "-q",
            "--asexplicit",
            "--noconfirm",
            "--config",
            "/etc/pacman.conf",
            "--",
            "pipes-rs-bin",
        ]);
        assert_eq!(
            classify(&explicit),
            Some(Request::Database(Reason::Explicit, strings(&["pipes-rs-bin"])))
        );
    }

    #[test]
    fn classifies_what_paru_really_runs() {
        // Copiado de /var/log/pacman.log: paru usa las opciones largas, repite --noconfirm y no
        // pasa --config.
        let sync = strings(&[
            "--sync",
            "--needed",
            "--noconfirm",
            "--noconfirm",
            "--",
            "extra/perl-locale-gettext",
            "extra/help2man",
        ]);
        assert_eq!(
            classify(&sync),
            Some(Request::Sync(strings(&["extra/perl-locale-gettext", "extra/help2man"])))
        );
        let deps =
            strings(&["--database", "--noconfirm", "--asdeps", "--", "perl-locale-gettext", "help2man"]);
        assert_eq!(
            classify(&deps),
            Some(Request::Database(Reason::Dependency, strings(&["perl-locale-gettext", "help2man"])))
        );
        let explicit = strings(&["--database", "--noconfirm", "--asexplicit", "--", "pipes-rs-bin"]);
        assert_eq!(
            classify(&explicit),
            Some(Request::Database(Reason::Explicit, strings(&["pipes-rs-bin"])))
        );
        // El que instala el archivo compilado sigue yendo por pkexec.
        let upgrade = strings(&[
            "--upgrade",
            "--noconfirm",
            "--noconfirm",
            "--",
            "/home/foo/.cache/paru/clone/pipes-rs-bin/pipes-rs-bin-1.6.4-2-x86_64.pkg.tar.zst",
        ]);
        assert_eq!(classify(&upgrade), None);
        // Las opciones largas siguen igual de estrictas.
        for case in [
            vec!["--sync", "--root", "/tmp/r", "--", "x"],
            vec!["--sync", "--config", "/tmp/x", "--", "x"],
            vec!["--sync", "--asdeps", "--", "x"],
            vec!["--sync", "--noscriptlet", "--", "x"],
            vec!["--database", "--", "x"],
            vec!["--remove", "--noconfirm", "--", "x"],
            vec!["--sysupgrade", "--noconfirm", "--", "x"],
            vec!["--sync", "--noconfirm", "--", "/tmp/evil.pkg.tar.zst"],
        ] {
            assert_eq!(classify(&strings(&case)), None, "{case:?}");
        }
    }

    #[test]
    fn the_install_of_a_built_file_is_never_classified() {
        // `-U` es el paso que instala código propio: siempre va con su propio pkexec.
        let install = strings(&[
            "-U",
            "--needed",
            "--noconfirm",
            "--config",
            "/etc/pacman.conf",
            "--",
            "/home/foo/.cache/yay/x/x-1-1-x86_64.pkg.tar.zst",
        ]);
        assert_eq!(classify(&install), None);
        assert!(Request::parse_line("-U /tmp/evil.pkg.tar.zst").is_err());
        assert!(Request::parse_line("sync /tmp/evil.pkg.tar.zst").is_err());
    }

    #[test]
    fn classify_rejects_anything_unexpected() {
        let ok = ["-S", "--needed", "--noconfirm", "--config", "/etc/pacman.conf", "--", "extra/help2man"];
        assert!(classify(&strings(&ok)).is_some());
        // `--config` es opcional (pacman usa el mismo archivo), pero si está tiene que ser ese.
        assert!(classify(&strings(&["-S", "--needed", "--noconfirm", "--", "help2man"])).is_some());
        let cases: Vec<Vec<&str>> = vec![
            // otra configuración, otra raíz, otros directorios, otras opciones
            vec!["-S", "--config", "/tmp/pacman.conf", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--root", "/tmp/r", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--dbpath", "/tmp/d", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--hookdir", "/tmp/h", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--noscriptlet", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--overwrite", "*", "--", "help2man"],
            vec!["-S", "--config=/tmp/x", "--", "help2man"],
            vec!["-S", "--config", "/etc/pacman.conf", "--asdeps", "--", "help2man"],
            // sin paquetes, sin `--`
            vec!["-S", "--config", "/etc/pacman.conf", "--"],
            vec!["-S", "--config", "/etc/pacman.conf", "help2man"],
            // nombres que no son nombres
            vec!["-S", "--config", "/etc/pacman.conf", "--", "-Syu"],
            vec!["-S", "--config", "/etc/pacman.conf", "--", "../x"],
            vec!["-S", "--config", "/etc/pacman.conf", "--", "/tmp/x.pkg.tar.zst"],
            vec!["-S", "--config", "/etc/pacman.conf", "--", "a b"],
            vec!["-S", "--config", "/etc/pacman.conf", "--", "extra/../x"],
            vec!["-S", "--config", "/etc/pacman.conf", "--", "-evil/pkg"],
            // otras operaciones
            vec!["-R", "--config", "/etc/pacman.conf", "--", "help2man"],
            vec!["-Syu", "--config", "/etc/pacman.conf", "--", "help2man"],
            vec!["-Rns", "--noconfirm", "help2man"],
            vec!["-D", "--config", "/etc/pacman.conf", "--", "help2man"], // sin motivo
            vec!["-D", "--asdeps", "--asexplicit", "--config", "/etc/pacman.conf", "--", "x"],
            vec![],
        ];
        for case in cases {
            assert_eq!(classify(&strings(&case)), None, "{case:?}");
        }
        // Demasiados paquetes.
        let mut many = strings(&["-S", "--config", "/etc/pacman.conf", "--"]);
        many.extend((0..65).map(|i| format!("p{i}")));
        assert_eq!(classify(&many), None);
    }

    #[test]
    fn requests_roundtrip_and_build_fixed_arguments() {
        for request in [
            Request::Sync(strings(&["extra/help2man", "git"])),
            Request::Database(Reason::Dependency, strings(&["a", "b"])),
            Request::Database(Reason::Explicit, strings(&["c"])),
            Request::Done,
        ] {
            assert_eq!(Request::parse_line(&request.to_line()), Ok(request));
        }
        let args = Request::Sync(strings(&["extra/help2man"])).pacman_args().unwrap();
        assert_eq!(args.join(" "), "-S --needed --noconfirm --config /etc/pacman.conf -- extra/help2man");
        let args = Request::Database(Reason::Explicit, strings(&["x"])).pacman_args().unwrap();
        assert_eq!(args.join(" "), "-D -q --asexplicit --noconfirm --config /etc/pacman.conf -- x");
        assert_eq!(Request::Done.pacman_args(), None);
    }

    #[test]
    fn parse_line_rejects_what_a_client_could_try() {
        for line in [
            "",
            "   ",
            "sync",
            "sync --root=/tmp",
            "sync -Syu",
            "sync a;b",
            "sync $(id)",
            "sync `id`",
            "sync a|b",
            "sync a\u{0}b",
            "pacman -S x",
            "done extra",
            "install x",
            "-U /tmp/evil",
            "asdeps",
            "asexplicit --config",
        ] {
            assert!(Request::parse_line(line).is_err(), "debería rechazar {line:?}");
        }
        assert!(Request::parse_line("sync repo/pkg-name_1.0+x").is_ok());
    }

    // ---- el servidor, con un pacman de mentira ----

    fn fake_pacman(dir: &Path) -> PathBuf {
        let path = dir.join("pacman");
        std::fs::write(&path, "#!/bin/sh\necho \"pacman $*\"\necho \"error simulado\" >&2\ncase \"$*\" in *fallo*) exit 3;; esac\n")
            .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn temp_dir(name: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("foo-broker-test-{}-{n}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Arranca el servidor en un hilo y espera a que exista el socket definitivo.
    fn start(dir: &Path) -> (PathBuf, thread::JoinHandle<io::Result<()>>) {
        let socket = dir.join("broker.sock");
        let options = Options { pacman: fake_pacman(dir), deadline: Duration::from_secs(20) };
        let uid = std::fs::metadata(dir).unwrap().uid();
        let path = socket.clone();
        let handle = thread::spawn(move || serve(&path, uid, &options));
        for _ in 0..200 {
            if socket.exists() {
                return (socket, handle);
            }
            thread::sleep(Duration::from_millis(25));
        }
        panic!("el socket no apareció");
    }

    #[test]
    fn the_server_runs_allowed_requests_and_reports_the_exit_code() {
        let dir = temp_dir("serve");
        let (socket, handle) = start(&dir);
        // El socket queda del usuario y con permisos 0600.
        let meta = std::fs::metadata(&socket).unwrap();
        assert_eq!(meta.mode() & 0o777, 0o600);
        assert!(!dir.join("broker.sock.tmp").exists(), "el nombre provisional no debe quedar");

        let mut out = Vec::new();
        let code = send(&socket, &Request::Sync(strings(&["extra/help2man"])), &mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.contains("pacman -S --needed --noconfirm --config /etc/pacman.conf -- extra/help2man"),
            "{out}"
        );
        assert!(out.contains("error simulado"), "también la salida de error: {out}");

        let mut out = Vec::new();
        let code =
            send(&socket, &Request::Database(Reason::Dependency, strings(&["fallo"])), &mut out).unwrap();
        assert_eq!(code, 3, "el código de pacman llega al cliente");

        send(&socket, &Request::Done, &mut Vec::new()).unwrap();
        handle.join().unwrap().unwrap();
        assert!(!socket.exists(), "al terminar se borra el socket");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_server_refuses_what_is_not_allowed_without_running_pacman() {
        let dir = temp_dir("refuse");
        let (socket, handle) = start(&dir);
        // Mandamos líneas crudas, como podría hacerlo un proceso malicioso.
        let raw = |line: &str| -> String {
            let mut stream = UnixStream::connect(&socket).unwrap();
            writeln!(stream, "{line}").unwrap();
            stream.shutdown(std::net::Shutdown::Write).unwrap();
            let mut text = String::new();
            stream.read_to_string(&mut text).unwrap();
            text
        };
        for line in ["-U /tmp/evil.pkg.tar.zst", "sync --root=/tmp/r x", "sync $(id)", "bash -c id", ""] {
            let reply = raw(line);
            assert!(reply.contains("foo-exit:2"), "{line:?} -> {reply:?}");
            assert!(!reply.contains("pacman "), "no debe correr pacman: {reply:?}");
        }
        // Una línea enorme no se come la memoria: el servidor lee un tope, la rechaza y puede
        // cerrar la conexión antes de que el cliente termine de escribir (por eso se ignoran los
        // errores de este lado). Lo que importa: no corre pacman y el servidor sigue vivo.
        let huge = "sync ".to_string() + &"a ".repeat(20_000);
        let reply = (|| -> io::Result<String> {
            let mut stream = UnixStream::connect(&socket)?;
            let _ = writeln!(stream, "{huge}");
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let mut text = String::new();
            let _ = stream.read_to_string(&mut text);
            Ok(text)
        })()
        .unwrap();
        assert!(!reply.contains("pacman "), "no debe correr pacman: {reply:?}");
        send(&socket, &Request::Done, &mut Vec::new()).unwrap();
        handle.join().unwrap().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_server_stops_by_itself_after_the_deadline() {
        let dir = temp_dir("deadline");
        let socket = dir.join("broker.sock");
        let options = Options { pacman: fake_pacman(&dir), deadline: Duration::from_millis(300) };
        let uid = std::fs::metadata(&dir).unwrap().uid();
        let started = Instant::now();
        serve(&socket, uid, &options).unwrap();
        assert!(started.elapsed() < Duration::from_secs(5));
        assert!(!socket.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_server_refuses_a_socket_in_a_folder_that_is_not_the_users() {
        // `/usr` es de root: con otro usuario como dueño del socket, no se crea nada ahí.
        let mine = std::fs::metadata(std::env::temp_dir()).unwrap().uid();
        if mine != 0 {
            let result = serve(Path::new("/usr/foo-test.sock"), mine, &Options::default());
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            assert!(!Path::new("/usr/foo-test.sock").exists());
        }
        // Una carpeta abierta a otros (como /tmp) tampoco.
        let open = temp_dir("open");
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
        let uid = std::fs::metadata(&open).unwrap().uid();
        let result = serve(&open.join("x.sock"), uid, &Options::default());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        let _ = std::fs::remove_dir_all(&open);
    }

    #[test]
    fn sending_to_nothing_fails_so_the_caller_can_fall_back() {
        let dir = temp_dir("nothing");
        assert!(send(&dir.join("no-hay.sock"), &Request::Done, &mut Vec::new()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---- si `foo` es de fiar para que root lo corra ----

    #[test]
    fn only_binaries_owned_by_root_all_the_way_are_trusted() {
        // Un programa de root en una carpeta de root.
        assert!(owned_by_root_all_the_way(Path::new("/usr/bin/ls")));
        // Uno nuestro, en una carpeta temporal nuestra, no.
        let dir = temp_dir("trust");
        let mine = dir.join("foo");
        std::fs::write(&mine, "x").unwrap();
        assert!(!owned_by_root_all_the_way(&mine));
        // Ni algo que no existe.
        assert!(!owned_by_root_all_the_way(&dir.join("no-existe")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
