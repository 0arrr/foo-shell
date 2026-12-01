//! `foo system info`: «Acerca de este equipo» (ver `foo_system::machine`). Solo lee.

use foo_i18n::t;
use foo_system::machine;

use crate::{print_json, CliError};

/// `foo system info`. `None` si `words` no es este comando.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    match words {
        ["system", "info"] => Some(show(json)),
        _ => None,
    }
}

fn show(json: bool) -> Result<(), CliError> {
    let mut info = machine::read_all();
    info.compositor = foo_compositor::detect().map(|k| k.name().to_string());
    if json {
        return print_json(&info);
    }
    let row = |label: String, value: Option<String>| {
        println!("{label:<14} {}", value.unwrap_or_else(|| "-".into()))
    };
    row(t!("cli-system-info-cpu"), info.cpu.clone());
    for gpu in &info.gpus {
        let vram = gpu.vram_bytes.map(|b| format!(" ({} GB)", (b as f64 / (1u64 << 30) as f64).round()));
        row(t!("cli-system-info-gpu"), Some(format!("{}{}", gpu.name, vram.unwrap_or_default())));
    }
    row(t!("cli-system-info-memory"), info.memory_text.clone());
    row(t!("cli-system-info-board"), info.board.clone());
    row(t!("cli-system-info-distro"), info.distro.clone());
    row(t!("cli-system-info-kernel"), info.kernel.clone());
    row(t!("cli-system-info-compositor"), info.compositor.clone());
    row(t!("cli-system-info-hostname"), info.hostname.clone());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_system_info_is_taken_and_plain_system_is_left_alone() {
        assert!(command(&["system"], false).is_none(), "`foo system` sigue siendo el estado");
        assert!(command(&["battery"], false).is_none());
    }
}
