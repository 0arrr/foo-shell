//! `fooos usb`: baja la última ISO de Arch Linux o de CachyOS, la verifica y la escribe en un pendrive.
//!
//! El orden está pensado para que **la confirmación quede pegada a la escritura**: primero se baja
//! y se verifica todo (suma y firma), y recién después se le muestra a la persona qué disco se va a
//! borrar y se le pide que escriba su ruta. Si algo falla antes, no se tocó ningún dispositivo.
//! Decisiones: `docs/adr/0038-fooos-usb.md`.

use std::fs;
use std::io::{BufRead, Write};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

use crate::device::{self, human, Candidate};
use crate::iso::{self, Flavor, Release};
use crate::runner::{Cmd, Runner};
use crate::setup::{cannot_run, in_path, io, Error};
use crate::verify;

#[derive(Debug, Clone)]
pub struct Options {
    /// Qué distro; sin esto se pregunta.
    pub flavor: Option<Flavor>,
    /// El disco (`/dev/sdb`). Sin esto se elige de una lista; con `--yes`, es obligatorio: nunca se
    /// elige un disco solo.
    pub device: Option<String>,
    /// Muestra qué haría y no baja ni escribe nada.
    pub dry_run: bool,
    /// No pregunta salvo lo que no se puede saltear. Con `--device`, tampoco pide escribir la ruta.
    pub yes: bool,
}

#[derive(Debug, Clone)]
pub struct Env {
    pub path: String,
    pub uid: u32,
    /// Donde se guardan las ISO bajadas (se reusan si ya están enteras).
    pub cache: PathBuf,
    /// Carpeta de trabajo (se crea y se borra): el llavero temporal de la verificación.
    pub work: PathBuf,
}

/// Con `sudo` si hace falta (no somos root y el destino es un dispositivo).
fn elevate(cmd: Cmd, sudo: bool) -> Cmd {
    if !sudo {
        return cmd;
    }
    let mut args = vec![cmd.program.clone()];
    args.extend(cmd.args.iter().cloned());
    Cmd::new("sudo", &args)
}

/// ¿Escribir en `target` pide ser root? Un archivo común (las pruebas) no; un dispositivo sí.
fn needs_sudo(uid: u32, target: &str) -> bool {
    uid != 0 && fs::metadata(target).map_or(true, |m| m.file_type().is_block_device() || !m.is_file())
}

fn read_line(input: &mut dyn BufRead) -> Result<String, Error> {
    let mut line = String::new();
    let n = input.read_line(&mut line).map_err(io)?;
    if n == 0 {
        return Err(Error::Refused(t!("installer-usb-input-closed")));
    }
    Ok(line.trim().to_string())
}

fn choose_flavor(out: &mut dyn Write, input: &mut dyn BufRead) -> Result<Flavor, Error> {
    writeln!(out, "{}", t!("installer-usb-choose-distro")).map_err(io)?;
    for (n, flavor) in [Flavor::Arch, Flavor::CachyOs].iter().enumerate() {
        writeln!(out, "  {}) {}", n + 1, flavor.label()).map_err(io)?;
    }
    write!(out, "{} ", t!("installer-choose-number", count = 2)).map_err(io)?;
    out.flush().map_err(io)?;
    let answer = read_line(input)?;
    match answer.as_str() {
        "1" => Ok(Flavor::Arch),
        "2" => Ok(Flavor::CachyOs),
        other => {
            Flavor::parse(other).ok_or_else(|| Error::Refused(t!("installer-not-an-option", answer = other)))
        }
    }
}

fn choose_device(
    out: &mut dyn Write,
    input: &mut dyn BufRead,
    found: &[Candidate],
) -> Result<Candidate, Error> {
    writeln!(out, "\n{}", t!("installer-usb-choose-device")).map_err(io)?;
    for (n, c) in found.iter().enumerate() {
        writeln!(out, "  {}) {}", n + 1, c.describe()).map_err(io)?;
    }
    write!(out, "{} ", t!("installer-choose-number", count = found.len())).map_err(io)?;
    out.flush().map_err(io)?;
    let answer = read_line(input)?;
    answer
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| found.get(i))
        .cloned()
        .ok_or_else(|| Error::Refused(t!("installer-not-an-option", answer = answer.as_str())))
}

/// Baja (o reusa) la ISO y la deja verificada: suma y firma. Devuelve la ruta.
fn fetch_and_verify(
    release: &Release,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
) -> Result<PathBuf, Error> {
    let iso_path = env.cache.join(&release.file);
    let step = |what: String| Error::Failed { step: what, code: 1 };
    let sum = |runner: &mut dyn Runner| verify::sha256_of(runner, &iso_path).map_err(Error::Refused);

    // ¿Ya está bajada entera?
    let mut have = false;
    if iso_path.is_file() {
        writeln!(out, "\n{}", t!("installer-usb-cached", path = iso_path.display().to_string()))
            .map_err(io)?;
        have = sum(runner)? == release.sha256;
        if have {
            writeln!(out, "  {}", t!("installer-usb-sum-ok-cached")).map_err(io)?;
        }
    }
    if !have {
        writeln!(out, "\n{}", t!("installer-usb-downloading", url = release.url.as_str())).map_err(io)?;
        let download = Cmd::new(
            "curl",
            &[
                "-fL",
                "--retry",
                "3",
                "-C",
                "-",
                "--progress-bar",
                "-o",
                &iso_path.display().to_string(),
                &release.url,
            ],
        );
        match runner.status(&download) {
            Ok(0) => {}
            Ok(_) | Err(_) => return Err(step(t!("installer-usb-step-download"))),
        }
        writeln!(out, "{}", t!("installer-usb-verifying")).map_err(io)?;
        let got = sum(runner)?;
        if got != release.sha256 {
            // Una descarga retomada sobre un resto roto no se arregla sola: se borra.
            let _ = fs::remove_file(&iso_path);
            let expected = release.sha256.as_str();
            return Err(Error::Refused(t!("installer-usb-sum-mismatch", expected = expected, got = got)));
        }
        writeln!(out, "  {}", t!("installer-usb-sum-ok")).map_err(io)?;
    }

    // La firma: es lo que dice que la ISO es de quien tiene que ser.
    let sig_path = env.cache.join(format!("{}.sig", release.file));
    let sig = Cmd::new(
        "curl",
        &["-fsSL", "--max-time", "60", "-o", &sig_path.display().to_string(), &release.sig_url],
    );
    if !matches!(runner.status(&sig), Ok(0)) {
        return Err(Error::Refused(t!("installer-usb-no-signature", url = release.sig_url.as_str())));
    }
    verify::verify_signature(
        runner,
        &env.work,
        release.flavor.key(),
        release.flavor.fingerprint(),
        &sig_path,
        &iso_path,
    )
    .map_err(|e| Error::Refused(t!("installer-usb-signature-failed", error = e)))?;
    writeln!(out, "  {}", t!("installer-usb-signature-ok", fingerprint = release.flavor.fingerprint()))
        .map_err(io)?;
    Ok(iso_path)
}

/// Escribe `iso` en `target` y comprueba que quedó igual: `dd`, `sync` y `cmp`. `sudo` si hace falta.
pub fn write_image(
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    iso: &Path,
    target: &str,
    size: u64,
    sudo: bool,
) -> Result<(), Error> {
    let run = |runner: &mut dyn Runner, cmd: Cmd| -> Result<i32, Error> {
        let cmd = elevate(cmd, sudo);
        runner.status(&cmd).map_err(|e| Error::Io(cannot_run(&cmd, &e)))
    };
    writeln!(out, "\n{}", t!("installer-usb-writing", target = target)).map_err(io)?;
    let dd = Cmd::new(
        "dd",
        &[
            format!("if={}", iso.display()),
            format!("of={target}"),
            "bs=4M".into(),
            "conv=fsync".into(),
            "status=progress".into(),
        ],
    );
    if run(runner, dd)? != 0 {
        return Err(Error::Failed { step: t!("installer-usb-step-write"), code: 1 });
    }
    if run(runner, Cmd::new("sync", &[] as &[&str]))? != 0 {
        return Err(Error::Failed { step: t!("installer-step-sync"), code: 1 });
    }
    writeln!(out, "{}", t!("installer-usb-checking")).map_err(io)?;
    let cmp =
        Cmd::new("cmp", &["-n".to_string(), size.to_string(), iso.display().to_string(), target.to_string()]);
    match run(runner, cmp)? {
        0 => Ok(()),
        1 => Err(Error::Refused(t!("installer-usb-copy-mismatch", target = target))),
        code => Err(Error::Failed { step: t!("installer-usb-step-check"), code }),
    }
}

fn show_plan(out: &mut dyn Write, release: &Release, device: Option<&Candidate>) -> std::io::Result<()> {
    writeln!(out, "\nfooos usb: {} {}", release.flavor.label(), release.version)?;
    writeln!(out, "  {}", t!("installer-usb-plan-iso", url = release.url.as_str()))?;
    writeln!(out, "  {}", t!("installer-usb-plan-sum", sum = release.sha256.as_str()))?;
    writeln!(out, "  {}", t!("installer-usb-plan-signature", fingerprint = release.flavor.fingerprint()))?;
    match device {
        Some(c) => writeln!(out, "  {}", t!("installer-usb-plan-target", target = c.describe()))?,
        None => writeln!(out, "  {}", t!("installer-usb-plan-no-target"))?,
    }
    writeln!(out, "\n{}", t!("installer-usb-plan-steps"))
}

/// Baja la ISO, la verifica y la escribe en un pendrive.
pub fn run(
    opts: &Options,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
) -> Result<(), Error> {
    let mut tools = vec!["curl", "sha256sum", "gpg", "lsblk", "dd", "cmp", "sync"];
    if env.uid != 0 {
        tools.push("sudo");
    }
    for tool in tools {
        if !in_path(&env.path, tool) {
            return Err(Error::Refused(if tool == "gpg" {
                t!("installer-missing-tool-gpg")
            } else {
                t!("installer-missing-tool", tool = tool)
            }));
        }
    }
    if opts.yes && opts.device.is_none() && !opts.dry_run {
        return Err(Error::Refused(t!("installer-usb-yes-needs-device")));
    }

    let flavor = match opts.flavor {
        Some(f) => f,
        None => choose_flavor(out, input)?,
    };
    writeln!(out, "\n{}", t!("installer-usb-searching", distro = flavor.label())).map_err(io)?;
    let release = iso::latest(runner, flavor).map_err(Error::Refused)?;

    let devs = device::list(runner).map_err(Error::Refused)?;
    let chosen: Option<Candidate> = match (&opts.device, opts.dry_run) {
        (Some(path), _) => Some(device::check_explicit(&devs, path, 0).map_err(Error::Refused)?),
        (None, true) => None,
        (None, false) => {
            let found = device::candidates(&devs);
            if found.is_empty() {
                return Err(Error::Refused(t!("installer-usb-no-pendrive")));
            }
            Some(choose_device(out, input, &found)?)
        }
    };
    show_plan(out, &release, chosen.as_ref()).map_err(io)?;
    if opts.dry_run {
        if chosen.is_none() {
            let found = device::candidates(&devs);
            let seen = if found.is_empty() {
                t!("installer-usb-pendrives-none")
            } else {
                t!("installer-usb-pendrives-seen")
            };
            writeln!(out, "\n{seen}").map_err(io)?;
            for c in &found {
                writeln!(out, "  {}", c.describe()).map_err(io)?;
            }
            writeln!(out, "{}", t!("installer-usb-pick-with-device")).map_err(io)?;
        }
        writeln!(out, "\n{}", t!("installer-usb-dry-run-done")).map_err(io)?;
        return Ok(());
    }
    let chosen = chosen.expect("sin --dry-run siempre hay un destino elegido");

    fs::create_dir_all(&env.cache).map_err(io)?;
    fs::create_dir_all(&env.work).map_err(io)?;
    let result = transfer(opts, env, runner, out, input, &release, &chosen);
    let _ = fs::remove_dir_all(&env.work);
    result
}

fn transfer(
    opts: &Options,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
    release: &Release,
    chosen: &Candidate,
) -> Result<(), Error> {
    let iso_path = fetch_and_verify(release, env, runner, out)?;
    let size = fs::metadata(&iso_path).map_err(io)?.len();

    // Se vuelve a mirar el disco ya con el tamaño de la ISO: pudo cambiar durante la descarga.
    let check = |runner: &mut dyn Runner| -> Result<Candidate, Error> {
        let devs = device::list(runner).map_err(Error::Refused)?;
        device::check_explicit(&devs, &chosen.path, size).map_err(Error::Refused)
    };
    let target = check(runner)?;

    writeln!(out, "\n{}", "=".repeat(64)).map_err(io)?;
    writeln!(out, "{}\n    {}", t!("installer-usb-wipe-warning"), target.describe()).map_err(io)?;
    for m in &target.mounts {
        writeln!(out, "    {}", t!("installer-usb-will-unmount", mount = m.as_str())).map_err(io)?;
    }
    writeln!(out, "{}", "=".repeat(64)).map_err(io)?;
    // Con --yes y --device la persona ya dijo cuál: no hace falta repetirlo.
    if !(opts.yes && opts.device.is_some()) {
        write!(out, "{} ", t!("installer-confirm-path", path = target.path.as_str())).map_err(io)?;
        out.flush().map_err(io)?;
        if read_line(input)? != target.path {
            return Err(Error::Declined);
        }
    }
    // Justo antes de escribir, otra vez: lo que se confirmó tiene que seguir siendo lo mismo.
    let now = check(runner)?;
    if now.path != target.path || now.size != target.size {
        return Err(Error::Refused(t!("installer-usb-device-changed")));
    }

    let sudo = needs_sudo(env.uid, &now.path);
    for mount in &now.mounts {
        writeln!(out, "{}", t!("installer-usb-unmounting", mount = mount.as_str())).map_err(io)?;
        let cmd = elevate(Cmd::new("umount", &[mount.as_str()]), sudo);
        if !matches!(runner.status(&cmd), Ok(0)) {
            return Err(Error::Failed {
                step: t!("installer-usb-step-unmount", mount = mount.as_str()),
                code: 1,
            });
        }
    }
    write_image(runner, out, &iso_path, &now.path, size, sudo)?;
    let (distro, version, path, size) =
        (release.flavor.label(), release.version.as_str(), now.path.as_str(), human(size));
    let done = t!("installer-usb-done", distro = distro, version = version, path = path, size = size);
    writeln!(out, "\n{done}").map_err(io)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::System;
    use std::io::Cursor;

    const CONTENT: &[u8] = b"CONTENIDO DE LA ISO DE PRUEBA";

    fn temp(name: &str) -> PathBuf {
        // Las pruebas miran los textos en español.
        foo_i18n::set_language("es");
        let dir = std::env::temp_dir().join(format!("fooos-usb-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// La suma real de `CONTENT` (con `sha256sum`), calculada una sola vez: las pruebas corren en
    /// paralelo y no pueden pisarse un archivo temporal.
    fn content_sha() -> String {
        static SHA: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        SHA.get_or_init(|| {
            let dir = temp("sha");
            let file = dir.join("contenido");
            fs::write(&file, CONTENT).unwrap();
            verify::sha256_of(&mut System, &file).unwrap()
        })
        .clone()
    }

    fn lsblk(sda_size: u64, extra: &str) -> String {
        format!(
            "NAME=\"nvme0n1\" PATH=\"/dev/nvme0n1\" SIZE=\"500000000000\" TYPE=\"disk\" RM=\"0\" TRAN=\"nvme\" MODEL=\"Disco\" PKNAME=\"\" MOUNTPOINT=\"\" RO=\"0\"\n\
             NAME=\"nvme0n1p2\" PATH=\"/dev/nvme0n1p2\" SIZE=\"1\" TYPE=\"part\" RM=\"0\" TRAN=\"\" MODEL=\"\" PKNAME=\"nvme0n1\" MOUNTPOINT=\"/\" RO=\"0\"\n\
             NAME=\"sda\" PATH=\"/dev/sda\" SIZE=\"{sda_size}\" TYPE=\"disk\" RM=\"1\" TRAN=\"usb\" MODEL=\"SanDisk\\x20Ultra\" PKNAME=\"\" MOUNTPOINT=\"\" RO=\"0\"\n\
             NAME=\"sda1\" PATH=\"/dev/sda1\" SIZE=\"1\" TYPE=\"part\" RM=\"1\" TRAN=\"\" MODEL=\"\" PKNAME=\"sda\" MOUNTPOINT=\"/run/media/yo/PEN\" RO=\"0\"\n{extra}"
        )
    }

    struct Fake {
        calls: Vec<String>,
        sums: String,
        /// Lo que lista `lsblk` en cada llamada (la última se repite).
        lsblk: Vec<String>,
        lsblk_calls: usize,
        sha_override: Option<String>,
        sig_status: String,
        download_code: i32,
        dd_code: i32,
        cmp_code: i32,
        umount_code: i32,
    }

    impl Fake {
        fn new() -> Fake {
            let sums = format!("{}  archlinux-2026.11.01-x86_64.iso\n", content_sha());
            let good = "[GNUPG:] GOODSIG 76A5EF9054449A5C Pierre\n[GNUPG:] VALIDSIG AAAA 2026-11-01 1 0 4 0 22 10 00 3E80CA1A8B89F69CBA57D98A76A5EF9054449A5C\n".to_string();
            Fake {
                calls: Vec::new(),
                sums,
                lsblk: vec![lsblk(16_000_000_000, "")],
                lsblk_calls: 0,
                sha_override: None,
                sig_status: good,
                download_code: 0,
                dd_code: 0,
                cmp_code: 0,
                umount_code: 0,
            }
        }
        fn ran(&self, needle: &str) -> bool {
            self.calls.iter().any(|c| c.contains(needle))
        }
        fn position(&self, needle: &str) -> usize {
            self.calls
                .iter()
                .position(|c| c.contains(needle))
                .unwrap_or_else(|| panic!("no corrió {needle}: {:?}", self.calls))
        }
        /// Sin el `sudo` de adelante.
        fn bare(cmd: &Cmd) -> (String, Vec<String>) {
            if cmd.program == "sudo" {
                (cmd.args[0].clone(), cmd.args[1..].to_vec())
            } else {
                (cmd.program.clone(), cmd.args.clone())
            }
        }
    }

    impl Runner for Fake {
        fn status(&mut self, cmd: &Cmd) -> std::io::Result<i32> {
            self.calls.push(cmd.display());
            let (program, args) = Fake::bare(cmd);
            Ok(match program.as_str() {
                "curl" => {
                    let out = args.iter().position(|a| a == "-o").map(|i| args[i + 1].clone()).unwrap();
                    if self.download_code != 0 && !out.ends_with(".sig") {
                        return Ok(self.download_code);
                    }
                    fs::write(&out, if out.ends_with(".sig") { &b"firma"[..] } else { CONTENT }).unwrap();
                    0
                }
                "dd" => self.dd_code,
                "cmp" => self.cmp_code,
                "umount" => self.umount_code,
                _ => 0,
            })
        }
        fn output(&mut self, cmd: &Cmd) -> std::io::Result<(i32, String)> {
            self.calls.push(cmd.display());
            Ok(match cmd.program.as_str() {
                "curl" if cmd.args.last().map(String::as_str) == Some(iso::ARCH_SUMS_URL) => {
                    (0, self.sums.clone())
                }
                "curl" => (22, String::new()),
                "lsblk" => {
                    let n = self.lsblk_calls.min(self.lsblk.len() - 1);
                    self.lsblk_calls += 1;
                    (0, self.lsblk[n].clone())
                }
                "sha256sum" => match &self.sha_override {
                    Some(h) => (0, format!("{h}  x\n")),
                    None => System.output(cmd)?,
                },
                "gpg" if cmd.args.iter().any(|a| a == "--verify") => (1, self.sig_status.clone()),
                "gpg" => (0, String::new()),
                other => panic!("comando inesperado: {other}"),
            })
        }
    }

    fn env(name: &str) -> Env {
        let root = temp(name);
        fs::create_dir_all(root.join("bin")).unwrap();
        for tool in ["curl", "sha256sum", "gpg", "lsblk", "dd", "cmp", "sync", "sudo"] {
            fs::write(root.join("bin").join(tool), "").unwrap();
        }
        Env {
            path: root.join("bin").display().to_string(),
            uid: 1000,
            cache: root.join("cache"),
            work: root.join("work"),
        }
    }

    fn opts() -> Options {
        Options { flavor: Some(Flavor::Arch), device: Some("/dev/sda".into()), dry_run: false, yes: true }
    }

    fn go(opts: &Options, env: &Env, fake: &mut Fake, stdin: &str) -> (Result<(), Error>, String) {
        foo_i18n::set_language("es");
        let mut out = Vec::new();
        let result = run(opts, env, fake, &mut out, &mut Cursor::new(stdin.to_string()));
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn the_happy_path_verifies_everything_before_touching_the_device() {
        let env = env("happy");
        let mut fake = Fake::new();
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        // El orden: se baja, se verifica la suma y la firma, y recién entonces se toca el pendrive.
        let order =
            ["--progress-bar", "sha256sum /", "--verify", "umount /run/media/yo/PEN", "dd if=", "cmp -n"];
        let at: Vec<usize> = order.iter().map(|n| fake.position(n)).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{order:?} -> {at:?}\n{:#?}", fake.calls);
        let dd = fake.calls.iter().find(|c| c.contains("dd if=")).unwrap();
        assert!(
            dd.starts_with("sudo dd if=")
                && dd.contains("archlinux-2026.11.01-x86_64.iso")
                && dd.contains("of=/dev/sda bs=4M conv=fsync status=progress"),
            "{dd}"
        );
        assert!(fake.ran(&format!("sudo cmp -n {} ", CONTENT.len())));
        assert!(out.contains("firma verificada") && out.contains("Listo: Arch Linux 2026.11.01"), "{out}");
        assert!(!env.work.exists(), "el llavero temporal se borra");
        assert!(env.cache.join("archlinux-2026.11.01-x86_64.iso").is_file(), "la ISO queda en el caché");
    }

    #[test]
    fn without_yes_the_exact_device_path_has_to_be_typed() {
        let env = env("typed");
        let mut o = opts();
        o.yes = false;
        for answer in ["/dev/sdb\n", "sda\n", "\n", "si\n"] {
            let mut fake = Fake::new();
            let (result, out) = go(&o, &env, &mut fake, answer);
            assert!(matches!(result, Err(Error::Declined)), "{answer:?}");
            assert!(
                out.contains("Se va a BORRAR TODO") && out.contains("(se desmonta /run/media/yo/PEN)"),
                "{out}"
            );
            assert!(!fake.ran("umount") && !fake.ran("dd if="), "no tocó el pendrive: {:?}", fake.calls);
        }
        let mut fake = Fake::new();
        let (result, _) = go(&o, &env, &mut fake, "/dev/sda\n");
        result.unwrap();
        assert!(fake.ran("dd if="));
    }

    #[test]
    fn yes_without_a_device_is_refused_before_doing_anything_and_a_menu_picks_one() {
        let env = env("menu");
        let mut o = opts();
        o.device = None;
        let mut fake = Fake::new();
        let (result, _) = go(&o, &env, &mut fake, "");
        assert!(matches!(result, Err(Error::Refused(m)) if m.contains("nunca elige solo")));
        assert!(fake.calls.is_empty());
        // Sin --yes: se elige de la lista (solo está el pendrive; el disco del sistema no aparece) y se confirma.
        o.yes = false;
        let mut fake = Fake::new();
        let (result, out) = go(&o, &env, &mut fake, "1\n/dev/sda\n");
        result.unwrap();
        assert!(out.contains("1) /dev/sda") && !out.contains("nvme0n1  "), "{out}");
        // Una opción que no existe, y una entrada que se cierra.
        let mut fake = Fake::new();
        assert!(
            matches!(go(&o, &env, &mut fake, "9\n").0, Err(Error::Refused(m)) if m.contains("no es una opción"))
        );
        assert!(matches!(go(&o, &env, &mut fake, "").0, Err(Error::Refused(_))));
        assert!(!fake.ran("dd if="));
    }

    #[test]
    fn a_wrong_hash_a_bad_signature_or_a_failed_download_stop_before_the_device() {
        let env = env("fail");
        // Suma que no coincide: se borra el archivo.
        let mut fake = Fake::new();
        fake.sha_override = Some("0".repeat(64));
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(
            matches!(&result, Err(Error::Refused(m)) if m.contains("no coincide") && m.contains("borré")),
            "{result:?}"
        );
        assert!(!env.cache.join("archlinux-2026.11.01-x86_64.iso").exists());
        assert!(!fake.ran("--verify") && !fake.ran("umount") && !fake.ran("dd if="));
        // Firma mala, de otra clave, o sin firma: no se escribe nada.
        for status in [
            "[GNUPG:] BADSIG 76A5EF9054449A5C Pierre\n".to_string(),
            "[GNUPG:] GOODSIG X Y\n[GNUPG:] VALIDSIG A d 1 0 4 0 22 10 00 1111111111111111111111111111111111111111\n".to_string(),
            String::new(),
        ] {
            let mut fake = Fake::new();
            fake.sig_status = status.clone();
            let (result, _) = go(&opts(), &env, &mut fake, "");
            assert!(matches!(&result, Err(Error::Refused(m)) if m.contains("firma") && m.contains("No se escribió nada")), "{status:?}: {result:?}");
            assert!(!fake.ran("umount") && !fake.ran("dd if="), "{:?}", fake.calls);
        }
        // La descarga falla (con un caché vacío: si ya estuviera entera, no se bajaría).
        let env = self::env("fail-download");
        let mut fake = Fake::new();
        fake.download_code = 22;
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(&result, Err(Error::Failed { step, .. }) if step.contains("Bajar")), "{result:?}");
        assert!(!fake.ran("dd if="));
    }

    #[test]
    fn a_dangerous_or_wrong_device_is_refused_before_downloading_anything() {
        let env = env("danger");
        for device in ["/dev/nvme0n1", "/dev/nvme0n1p2", "/dev/sda1", "/dev/sdz"] {
            let mut o = opts();
            o.device = Some(device.into());
            let mut fake = Fake::new();
            let (result, _) = go(&o, &env, &mut fake, "");
            assert!(matches!(result, Err(Error::Refused(_))), "{device}");
            assert!(!fake.ran("--progress-bar") && !fake.ran("dd if="), "{device}: {:?}", fake.calls);
        }
        // Se arrancó desde ese pendrive: `/` está en él.
        let mut fake = Fake::new();
        fake.lsblk = vec![lsblk(16_000_000_000, "NAME=\"sda2\" PATH=\"/dev/sda2\" SIZE=\"1\" TYPE=\"part\" RM=\"1\" TRAN=\"\" MODEL=\"\" PKNAME=\"sda\" MOUNTPOINT=\"/boot\" RO=\"0\"\n")];
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(result, Err(Error::Refused(m)) if m.contains("disco del sistema")));
        assert!(!fake.ran("dd if="));
    }

    #[test]
    fn a_device_that_changes_or_shrinks_during_the_run_is_refused() {
        let env = env("changes");
        // Muy chico para la ISO (se sabe recién después de bajarla).
        let mut fake = Fake::new();
        fake.lsblk = vec![lsblk(16_000_000_000, ""), lsblk(10, "")];
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(&result, Err(Error::Refused(m)) if m.contains("necesita")), "{result:?}");
        assert!(!fake.ran("umount") && !fake.ran("dd if="));
        // Cambió de tamaño entre la confirmación y la escritura (otro dispositivo en el mismo lugar).
        let mut fake = Fake::new();
        fake.lsblk = vec![lsblk(16_000_000_000, ""), lsblk(16_000_000_000, ""), lsblk(32_000_000_000, "")];
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(&result, Err(Error::Refused(m)) if m.contains("cambió")), "{result:?}");
        assert!(!fake.ran("umount") && !fake.ran("dd if="));
    }

    #[test]
    fn a_failing_write_or_a_copy_that_does_not_match_is_an_error() {
        let env = env("write");
        let mut fake = Fake::new();
        fake.dd_code = 1;
        assert!(
            matches!(go(&opts(), &env, &mut fake, "").0, Err(Error::Failed { step, .. }) if step.contains("Escribir"))
        );
        assert!(!fake.ran("cmp -n"));
        let mut fake = Fake::new();
        fake.cmp_code = 1;
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(&result, Err(Error::Refused(m)) if m.contains("NO coincide")), "{result:?}");
        let mut fake = Fake::new();
        fake.umount_code = 32;
        assert!(
            matches!(go(&opts(), &env, &mut fake, "").0, Err(Error::Failed { step, .. }) if step.contains("Desmontar"))
        );
        assert!(!fake.ran("dd if="), "si no se pudo desmontar, no se escribe");
    }

    #[test]
    fn a_complete_cached_iso_is_reused_but_a_partial_one_is_resumed() {
        let env = env("cache");
        fs::create_dir_all(&env.cache).unwrap();
        let cached = env.cache.join("archlinux-2026.11.01-x86_64.iso");
        fs::write(&cached, CONTENT).unwrap();
        let mut fake = Fake::new();
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(out.contains("no la bajo de nuevo"), "{out}");
        assert!(
            !fake.calls.iter().any(|c| c.contains("--progress-bar")),
            "no se bajó la ISO: {:?}",
            fake.calls
        );
        // Una descarga a medias: se retoma con `-C -`.
        fs::write(&cached, b"CONTENIDO DE").unwrap();
        let mut fake = Fake::new();
        let (result, _) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(
            fake.calls.iter().any(|c| c.contains("-C -") && c.contains("--progress-bar")),
            "{:?}",
            fake.calls
        );
    }

    #[test]
    fn a_dry_run_only_looks_and_lists_the_pendrives_when_none_was_named() {
        let env = env("dry");
        let mut o = opts();
        o.dry_run = true;
        o.device = None;
        o.yes = false;
        let mut fake = Fake::new();
        let (result, out) = go(&o, &env, &mut fake, "");
        result.unwrap();
        assert!(
            out.contains("simulación")
                && out.contains("elegí uno con --device")
                && out.contains("/dev/sda")
                && !out.contains("nvme"),
            "{out}"
        );
        assert!(
            !fake.ran("--progress-bar") && !fake.ran("umount") && !fake.ran("dd if="),
            "{:?}",
            fake.calls
        );
        assert!(!env.cache.exists() && !env.work.exists(), "no creó nada");
    }

    #[test]
    fn missing_tools_are_refused_and_gpg_says_why_it_matters() {
        let env = env("tools");
        fs::remove_file(Path::new(&env.path).join("gpg")).unwrap();
        let mut fake = Fake::new();
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(
            matches!(&result, Err(Error::Refused(m)) if m.contains("gpg") && m.contains("firma")),
            "{result:?}"
        );
        assert!(fake.calls.is_empty());
        // Como root no hace falta sudo, y los comandos van sin él.
        let mut env = self::env("root");
        fs::remove_file(Path::new(&env.path).join("sudo")).unwrap();
        env.uid = 0;
        let mut fake = Fake::new();
        let (result, _) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(fake.calls.iter().all(|c| !c.starts_with("sudo ")), "{:?}", fake.calls);
    }

    #[test]
    fn the_distro_menu_takes_a_number_or_a_name() {
        let run = |answer: &str| choose_flavor(&mut Vec::new(), &mut Cursor::new(answer.to_string()));
        assert_eq!(run("1\n").unwrap(), Flavor::Arch);
        assert_eq!(run("2\n").unwrap(), Flavor::CachyOs);
        assert_eq!(run("cachyos\n").unwrap(), Flavor::CachyOs);
        assert!(run("3\n").is_err() && run("ubuntu\n").is_err() && run("").is_err());
    }

    #[test]
    fn sudo_is_only_for_devices_and_never_for_a_plain_file() {
        let dir = temp("sudo");
        let file = dir.join("imagen.img");
        fs::write(&file, b"x").unwrap();
        assert!(!needs_sudo(1000, &file.display().to_string()), "un archivo común no pide root");
        assert!(needs_sudo(1000, "/dev/null"), "un dispositivo de caracteres tampoco es un archivo");
        assert!(needs_sudo(1000, "/dev/no-existe"));
        assert!(!needs_sudo(0, "/dev/sda"));
        let wrapped = elevate(Cmd::new("dd", &["if=a", "of=b"]), true);
        assert_eq!((wrapped.program.as_str(), wrapped.args.join(" ")), ("sudo", "dd if=a of=b".to_string()));
        assert_eq!(elevate(Cmd::new("dd", &["x"]), false).program, "dd");
    }

    /// La escritura de verdad (`dd`, `sync`, `cmp`) contra archivos: es lo más cerca de un pendrive
    /// que se puede estar sin tocar uno.
    #[test]
    fn the_real_write_copies_the_image_and_the_check_catches_a_difference() {
        let dir = temp("real");
        let iso = dir.join("imagen.iso");
        let image: Vec<u8> = (0..3_000_000u32).map(|n| (n % 251) as u8).collect();
        fs::write(&iso, &image).unwrap();
        // El «pendrive»: un archivo con basura que tiene que quedar pisada.
        let target = dir.join("pendrive.img");
        fs::write(&target, vec![0xAA; 4_000_000]).unwrap();
        let mut out = Vec::new();
        write_image(&mut System, &mut out, &iso, &target.display().to_string(), image.len() as u64, false)
            .unwrap();
        let written = fs::read(&target).unwrap();
        assert_eq!(&written[..image.len()], &image[..]);
        // (`dd` sobre un archivo común lo achica; en un dispositivo el tamaño no cambia.)
        assert_eq!(written.len(), image.len());
        // Comparar con otra imagen distinta (misma longitud) tiene que fallar: es lo que detecta un pendrive defectuoso.
        let other = dir.join("otra.iso");
        let mut changed = image.clone();
        changed[1_500_000] ^= 0xFF;
        fs::write(&other, &changed).unwrap();
        let cmp = Cmd::new(
            "cmp",
            &[
                "-n".to_string(),
                image.len().to_string(),
                other.display().to_string(),
                target.display().to_string(),
            ],
        );
        assert_eq!(System.status(&cmp).unwrap(), 1);
        // Un destino imposible: dd falla y se informa.
        let result = write_image(&mut System, &mut Vec::new(), &iso, "/no/existe/pendrive.img", 10, false);
        assert!(matches!(result, Err(Error::Failed { step, .. }) if step.contains("Escribir")));
    }
}
