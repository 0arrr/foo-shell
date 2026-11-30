//! Verificar una ISO: la suma SHA-256 (que dice si la descarga llegó entera) y la firma PGP (que
//! dice que la hizo quien tiene que haberla hecho). Sin la firma, una ISO cambiada en el servidor
//! pasaría la suma, porque viene del mismo lugar: por eso la firma se exige siempre y se compara
//! contra una **huella fijada en el programa**, con la clave pública guardada en el repositorio.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::runner::{Cmd, Runner};

/// La suma SHA-256 de un archivo (con `sha256sum`).
pub fn sha256_of(runner: &mut dyn Runner, file: &Path) -> Result<String, String> {
    let cmd = Cmd::new("sha256sum", &[file.display().to_string()]);
    match runner.output(&cmd) {
        Ok((0, out)) => out
            .split_whitespace()
            .next()
            .filter(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
            .map(str::to_lowercase)
            .ok_or_else(|| t!("installer-sha256-unexpected")),
        Ok((code, _)) => Err(t!("installer-sha256-failed", code = code, file = file.display().to_string())),
        Err(e) => Err(t!("installer-sha256-cannot-run", error = e.to_string())),
    }
}

/// Lo que dijo `gpg --status-fd` de una verificación: es buena solo si la firma es válida, la
/// clave no está vencida ni revocada y quien firmó es **la clave esperada** (la primaria, por su
/// huella completa; no vale una subclave ni una clave parecida).
pub fn check_status(status: &str, expected: &str) -> Result<(), String> {
    let lines: Vec<Vec<&str>> = status
        .lines()
        .filter_map(|l| l.strip_prefix("[GNUPG:] "))
        .map(|l| l.split_whitespace().collect())
        .collect();
    for bad in ["BADSIG", "ERRSIG", "EXPSIG", "EXPKEYSIG", "REVKEYSIG", "NO_PUBKEY"] {
        if lines.iter().any(|l| l.first() == Some(&bad)) {
            return Err(t!("installer-signature-invalid", status = bad));
        }
    }
    if !lines.iter().any(|l| l.first() == Some(&"GOODSIG")) {
        return Err(t!("installer-signature-unconfirmed"));
    }
    // VALIDSIG <fpr> <fecha> <tiempo> <vence> <versión> <reservado> <alg. clave> <alg. hash> <clase> <huella primaria>
    let primary = lines
        .iter()
        .find(|l| l.first() == Some(&"VALIDSIG"))
        .and_then(|l| l.get(10).or_else(|| l.get(1)))
        .ok_or_else(|| t!("installer-signature-no-fingerprint"))?;
    if primary.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(t!("installer-signature-other-key", signer = *primary, expected = expected))
    }
}

/// Verifica `sig` sobre `file` con la clave pública `key` (armada) y exige que la firme `expected`.
/// Usa un llavero temporal en `work`: no toca el de la persona.
pub fn verify_signature(
    runner: &mut dyn Runner,
    work: &Path,
    key: &str,
    expected: &str,
    sig: &Path,
    file: &Path,
) -> Result<(), String> {
    let home = work.join("gnupg");
    fs::create_dir_all(&home).map_err(|e| {
        t!("installer-cannot-create", path = home.display().to_string(), error = e.to_string())
    })?;
    // gpg se queja si el llavero lo puede leer otro usuario.
    fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let key_file = work.join("firmante.asc");
    fs::write(&key_file, key).map_err(|e| t!("installer-cannot-write-key", error = e.to_string()))?;
    let home_arg = home.display().to_string();
    let import = Cmd::new(
        "gpg",
        &["--homedir", &home_arg, "--batch", "--no-tty", "--import", &key_file.display().to_string()],
    );
    match runner.output(&import) {
        Ok((0, _)) => {}
        Ok((code, _)) => return Err(t!("installer-gpg-import-failed", code = code)),
        Err(e) => return Err(t!("installer-gpg-missing", error = e.to_string())),
    }
    let verify = Cmd::new(
        "gpg",
        &[
            "--homedir",
            &home_arg,
            "--batch",
            "--no-tty",
            "--status-fd",
            "1",
            "--verify",
            &sig.display().to_string(),
            &file.display().to_string(),
        ],
    );
    // gpg sale con error si la firma es mala, pero lo que importa es lo que dice en el estado.
    let (_, status) =
        runner.output(&verify).map_err(|e| t!("installer-gpg-cannot-run", error = e.to_string()))?;
    check_status(&status, expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::System;

    const FPR: &str = "3E80CA1A8B89F69CBA57D98A76A5EF9054449A5C";

    fn good(primary: &str) -> String {
        format!(
            "[GNUPG:] NEWSIG\n[GNUPG:] KEY_CONSIDERED {primary} 0\n[GNUPG:] SIG_ID abc 2026-11-01 1793522737\n[GNUPG:] GOODSIG 76A5EF9054449A5C Pierre\n[GNUPG:] VALIDSIG AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA 2026-11-01 1793522737 0 4 0 22 10 00 {primary}\n[GNUPG:] TRUST_UNDEFINED 0 pgp\n"
        )
    }

    #[test]
    fn only_a_valid_signature_by_the_pinned_primary_key_passes() {
        foo_i18n::set_language("es");
        assert!(check_status(&good(FPR), FPR).is_ok());
        assert!(check_status(&good(&FPR.to_lowercase()), FPR).is_ok(), "mayúsculas o minúsculas");
        // Otra clave.
        let other = check_status(&good("1111111111111111111111111111111111111111"), FPR).unwrap_err();
        assert!(other.contains("otra clave"), "{other}");
        // La firma la hizo una subclave de otra clave: la huella de la subclave (campo 1) no engaña.
        let sub = format!("[GNUPG:] GOODSIG X Y\n[GNUPG:] VALIDSIG {FPR} d 1 0 4 0 22 10 00 2222222222222222222222222222222222222222\n");
        assert!(check_status(&sub, FPR).is_err());
        // Mala, vencida, revocada, sin clave, ilegible o vacía.
        for bad in ["BADSIG", "EXPSIG", "EXPKEYSIG", "REVKEYSIG", "ERRSIG", "NO_PUBKEY"] {
            let status = format!("{}[GNUPG:] {bad} 76A5EF9054449A5C x\n", good(FPR));
            assert!(check_status(&status, FPR).unwrap_err().contains(bad), "{bad}");
        }
        assert!(check_status("", FPR).is_err());
        assert!(check_status("gpg: texto cualquiera\n", FPR).is_err());
        // Un texto que imita las líneas sin el prefijo no cuenta.
        assert!(check_status(&format!("GOODSIG x\nVALIDSIG {FPR}\n"), FPR).is_err());
        // Sin VALIDSIG, aunque haya GOODSIG.
        assert!(check_status("[GNUPG:] GOODSIG X Y\n", FPR).is_err());
    }

    fn temp(name: &str) -> std::path::PathBuf {
        foo_i18n::set_language("es");
        let dir = std::env::temp_dir().join(format!("fooos-verify-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_sha256_of_a_file_is_the_real_one() {
        let dir = temp("sha");
        let file = dir.join("a.iso");
        fs::write(&file, b"abc").unwrap();
        // El vector de prueba conocido de SHA-256 para «abc».
        assert_eq!(
            sha256_of(&mut System, &file).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(sha256_of(&mut System, &dir.join("no-existe")).is_err());
    }

    /// Un `gpg` de verdad con una clave de prueba recién creada: firma un archivo y se verifica con
    /// la misma función que verifica las ISO. Prueba que la cadena entera (importar, verificar,
    /// comparar la huella) anda, y que un archivo cambiado o una huella distinta no pasan.
    #[test]
    fn a_real_gpg_signature_is_accepted_and_a_changed_file_or_other_key_is_refused() {
        let dir = temp("gpg");
        let maker = dir.join("maker");
        fs::create_dir_all(&maker).unwrap();
        fs::set_permissions(&maker, fs::Permissions::from_mode(0o700)).unwrap();
        let m = maker.display().to_string();
        let gpg = |args: &[&str]| {
            let mut full = vec!["--homedir", m.as_str(), "--batch", "--no-tty"];
            full.extend_from_slice(args);
            System.output(&Cmd::new("gpg", &full)).unwrap()
        };
        if gpg(&["--version"]).0 != 0 {
            return; // sin gpg en esta máquina no hay nada que probar
        }
        assert_eq!(
            gpg(&[
                "--passphrase",
                "",
                "--pinentry-mode",
                "loopback",
                "--quick-generate-key",
                "Prueba <p@x.org>",
                "ed25519",
                "sign",
                "1d"
            ])
            .0,
            0
        );
        let (_, listing) = gpg(&["--list-keys", "--with-colons"]);
        let fpr =
            listing.lines().find(|l| l.starts_with("fpr:")).unwrap().split(':').nth(9).unwrap().to_string();
        let (_, key) = gpg(&["--armor", "--export", &fpr]);
        let file = dir.join("imagen.iso");
        let sig = dir.join("imagen.iso.sig");
        fs::write(&file, b"contenido de la imagen").unwrap();
        assert_eq!(
            gpg(&[
                "--passphrase",
                "",
                "--pinentry-mode",
                "loopback",
                "--detach-sign",
                "-o",
                &sig.display().to_string(),
                &file.display().to_string()
            ])
            .0,
            0
        );

        let check = |work: &str, expected: &str| {
            verify_signature(&mut System, &dir.join(work), &key, expected, &sig, &file)
        };
        assert_eq!(check("w1", &fpr), Ok(()));
        // Otra huella esperada: la firma es buena, pero no es de quien se esperaba.
        let other = check("w2", "1111111111111111111111111111111111111111").unwrap_err();
        assert!(other.contains("otra clave"), "{other}");
        // Un archivo cambiado.
        fs::write(&file, b"contenido ALTERADO de la imagen").unwrap();
        assert!(check("w3", &fpr).unwrap_err().contains("BADSIG"));
        // Una clave que no es la que firmó (sin la pública del firmante).
        let stranger = verify_signature(&mut System, &dir.join("w4"), "", &fpr, &sig, &file);
        assert!(stranger.is_err());
    }
}
