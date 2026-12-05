//! `fooos install`: instala el sistema completo en un disco, desde el live ISO de Arch Linux o de
//! CachyOS, y le pone foo encima.
//!
//! **Borra el disco entero.** Por eso el diseño es conservador (decisiones:
//! `docs/adr/0039-fooos-install.md`): solo corre desde el live ISO y como root; solo UEFI; el disco
//! se nombra o se elige de una lista que muestra qué tiene (y no incluye discos en uso); hay que
//! escribir su ruta para confirmar; y todo lo que se puede validar se valida *antes* de tocarlo.
//!
//! El sistema que deja: tabla GPT con una partición de arranque (1 GiB, FAT32, montada en `/boot`) y
//! una raíz ext4 con el resto; `systemd-boot`; un usuario con `sudo` y la cuenta de root bloqueada;
//! NetworkManager; y foo (niri, `food` y la barra) con la configuración de niri ya hecha.

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::device::{self, human, partition_path, Target};
use crate::distro::{self, Distro};
use crate::iso::Flavor;
use crate::niri;
use crate::runner::{Cmd, Runner};
use crate::setup::{cannot_run, in_path, io, Compositor, Error};
use crate::shells::{self, Prompt, Shell};

/// Una contraseña: no se muestra nunca (ni en un `Debug`), solo se lee con `expose` donde se le pasa a `chpasswd`.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Secret {
    fn from(text: &str) -> Secret {
        Secret(text.to_string())
    }
}

impl From<String> for Secret {
    fn from(text: String) -> Secret {
        Secret(text)
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<oculto>")
    }
}

/// Las terminales que se ofrecen: el paquete de pacman y el programa que lanza (`Mod+Return`, con `foo terminal`).
/// La primera es la de siempre.
pub const TERMINALS: [(&str, &str); 5] = [
    ("alacritty", "alacritty"),
    ("kitty", "kitty"),
    ("foot", "foot"),
    ("wezterm", "wezterm"),
    ("ghostty", "ghostty"),
];

pub fn valid_terminal(name: &str) -> bool {
    TERMINALS.iter().any(|(pkg, _)| *pkg == name)
}

const GIB: u64 = 1 << 30;
/// Lo mínimo para el sistema, las dependencias de foo y compilarlo.
pub const MIN_DISK: u64 = 20 * GIB;

#[derive(Debug, Clone)]
pub struct Options {
    /// Qué distro es la que se instala; sin esto, la del live ISO.
    pub flavor: Option<Flavor>,
    pub disk: Option<String>,
    pub hostname: Option<String>,
    pub user: Option<String>,
    /// Lee la contraseña de la primera línea de la entrada (para instalar sin preguntar). Con `no_sudo`,
    /// la de root va en la segunda.
    pub password_stdin: bool,
    /// El usuario no tiene `sudo` (no entra a `wheel`): root queda activo con su propia contraseña.
    pub no_sudo: bool,
    /// La terminal (un paquete de [`TERMINALS`]); sin esto, `alacritty`.
    pub terminal: Option<String>,
    /// Instala solo lo que foo necesita, sin los paquetes recomendados (`fooos setup --minimal`).
    pub minimal: bool,
    /// Paquetes extra elegidos (navegador, editor, Bluetooth...): se instalan con `fooos setup --with`.
    pub apps: Vec<String>,
    /// Instala `sddm` y activa el tema de inicio de sesión de foo (`fooos setup --sddm`).
    pub sddm: bool,
    /// La shell del usuario (`bash`, `zsh` o `fish`); sin esto, `bash`.
    pub shell: Option<String>,
    /// El prompt (`foo` o `starship`); sin esto, el de foo.
    pub prompt: Option<String>,
    /// Los agentes de IA a instalar (ids de [`shells::AGENTS`]).
    pub agents: Vec<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub keymap: Option<String>,
    pub compositor: Compositor,
    /// Parámetros extra del kernel (por ejemplo `console=ttyS0`).
    pub kernel_params: String,
    /// El código de foo que se instala (la carpeta con `packaging/arch/PKGBUILD`).
    pub source: Option<PathBuf>,
    pub dry_run: bool,
    pub yes: bool,
    /// No exige estar en un live ISO (para probar).
    pub no_live_check: bool,
    /// El idioma de foo en el sistema nuevo (`es`, `en`…): el de `--lang` o el del asistente. Sin esto
    /// no se toca (queda `auto`, que sigue al `locale` del sistema).
    pub language: Option<String>,
}

/// Dónde está cada cosa (las pruebas lo apuntan a carpetas temporales).
#[derive(Debug, Clone)]
pub struct Env {
    pub path: String,
    pub uid: u32,
    pub cwd: PathBuf,
    /// Este mismo programa: se copia al sistema nuevo para correr `fooos setup` adentro.
    pub exe: PathBuf,
    /// Donde se monta el sistema nuevo (`/mnt`).
    pub mnt: PathBuf,
    /// Existe solo dentro de un live ISO de archiso.
    pub live_marker: PathBuf,
    /// Existe solo si se arrancó en UEFI.
    pub efi_dir: PathBuf,
    pub cpuinfo: PathBuf,
    pub zoneinfo: PathBuf,
    pub os_release: PathBuf,
    /// El `/etc` del live ISO: de ahí se copian los repositorios de CachyOS al sistema nuevo.
    pub host_etc: PathBuf,
}

impl Env {
    pub fn system() -> Env {
        Env {
            path: std::env::var("PATH").unwrap_or_default(),
            uid: fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m)).unwrap_or(1),
            cwd: std::env::current_dir().unwrap_or_default(),
            exe: std::env::current_exe().unwrap_or_default(),
            mnt: PathBuf::from("/mnt"),
            live_marker: PathBuf::from("/run/archiso"),
            efi_dir: PathBuf::from("/sys/firmware/efi"),
            cpuinfo: PathBuf::from("/proc/cpuinfo"),
            zoneinfo: PathBuf::from("/usr/share/zoneinfo"),
            os_release: PathBuf::from("/etc/os-release"),
            host_etc: PathBuf::from("/etc"),
        }
    }
}

// ---- validar lo que se escribe ----

/// Un nombre de máquina: letras minúsculas, números y guiones, de hasta 32, sin empezar ni terminar en guion.
pub fn valid_hostname(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Un nombre de usuario de Linux: empieza con letra minúscula o `_`; sigue con letras, números, `_` y `-`; hasta 32.
/// Nada que `useradd` o la shell puedan malentender, ni nombres que ya existen en un sistema nuevo.
pub fn valid_username(name: &str) -> bool {
    const RESERVED: [&str; 12] = [
        "root",
        "bin",
        "daemon",
        "sys",
        "nobody",
        "http",
        "mail",
        "ftp",
        "git",
        "systemd-network",
        "dbus",
        "polkitd",
    ];
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && name.len() <= 32
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && !RESERVED.contains(&name)
}

/// Una contraseña: no vacía y sin saltos de línea ni símbolos de control (`chpasswd` lee una línea).
pub fn valid_password(password: &str) -> bool {
    !password.is_empty() && password.len() <= 256 && !password.chars().any(char::is_control)
}

/// `es_AR.UTF-8` o `en_US` (se instala siempre en UTF-8).
pub fn normalize_locale(locale: &str) -> Option<String> {
    let base = locale.strip_suffix(".UTF-8").or_else(|| locale.strip_suffix(".utf8")).unwrap_or(locale);
    let (lang, country) = base.split_once('_')?;
    let ok = (2..=3).contains(&lang.len())
        && lang.chars().all(|c| c.is_ascii_lowercase())
        && country.len() == 2
        && country.chars().all(|c| c.is_ascii_uppercase());
    ok.then(|| format!("{base}.UTF-8"))
}

/// Una distribución de teclado de consola (`us`, `es`, `la-latin1`, `de-latin1`...).
pub fn valid_keymap(keymap: &str) -> bool {
    !keymap.is_empty()
        && keymap.len() <= 32
        && keymap.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Una zona horaria que existe en `zoneinfo` (`America/Argentina/Buenos_Aires`, `UTC`...), sin
/// salirse de la carpeta.
pub fn valid_timezone(zone: &str, zoneinfo: &Path) -> bool {
    !zone.is_empty()
        && zone.len() <= 64
        && !zone.starts_with('/')
        && zone.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part.chars().all(|c| c.is_ascii_alphanumeric() || "_+-".contains(c))
        })
        && zoneinfo.join(zone).is_file()
}

/// Parámetros extra del kernel: sin saltos de línea.
fn valid_kernel_params(params: &str) -> bool {
    params.len() <= 256 && !params.chars().any(|c| c.is_control())
}

// ---- lo que se decide ----

/// Todo lo necesario para instalar, ya validado.
#[derive(Debug, Clone)]
pub struct Settings {
    pub flavor: Flavor,
    pub disk: Target,
    pub hostname: String,
    pub user: String,
    pub password: Secret,
    /// `sudo`: el usuario entra a `wheel` y root queda bloqueado. Sin `sudo`, root tiene su contraseña.
    pub sudo: bool,
    pub root_password: Secret,
    /// El paquete de la terminal (uno de [`TERMINALS`]).
    pub terminal: String,
    pub minimal: bool,
    /// Las apps a instalar con `fooos setup --with`, `aur:` y `any:`: las elegidas más las de los agentes.
    pub apps: Vec<String>,
    /// Instala `sddm` y activa el tema de foo (`fooos setup --sddm`).
    pub sddm: bool,
    pub shell: Shell,
    pub prompt: Prompt,
    /// Los agentes de IA elegidos (ids).
    pub agents: Vec<String>,
    pub timezone: String,
    pub locale: String,
    pub keymap: String,
    pub compositor: Compositor,
    pub kernel_params: String,
    pub source: PathBuf,
    /// `intel-ucode` o `amd-ucode`, según el procesador.
    pub ucode: Option<&'static str>,
    /// El idioma de foo para el usuario (`foo config set language`), si se eligió uno.
    pub language: Option<String>,
}

impl Settings {
    fn esp(&self) -> String {
        partition_path(&self.disk.path, 1)
    }
    fn root(&self) -> String {
        partition_path(&self.disk.path, 2)
    }
    /// El kernel y su imagen inicial, según la distro.
    fn kernel(&self) -> (&'static str, &'static str) {
        match self.flavor {
            Flavor::Arch => ("vmlinuz-linux", "initramfs-linux.img"),
            Flavor::CachyOs => ("vmlinuz-linux-cachyos", "initramfs-linux-cachyos.img"),
        }
    }
    fn packages(&self) -> Vec<String> {
        let mut pkgs: Vec<&str> = match self.flavor {
            Flavor::Arch => vec!["base", "linux", "linux-firmware"],
            Flavor::CachyOs => vec!["base", "linux-cachyos", "linux-firmware"],
        };
        pkgs.extend(["sudo", "networkmanager", "base-devel", "git", "nano", "dosfstools", "xdg-utils"]);
        pkgs.push(self.terminal.as_str());
        if let Some(shell) = self.shell.package() {
            pkgs.push(shell);
        }
        if self.prompt == Prompt::Starship {
            pkgs.push("starship");
        }
        // El llavero y los espejos de CachyOS: sin ellos el sistema nuevo no podría actualizar su kernel.
        if self.flavor == Flavor::CachyOs {
            pkgs.extend(["cachyos-keyring", "cachyos-mirrorlist"]);
        }
        if let Some(u) = self.ucode {
            pkgs.push(u);
        }
        // Lo de `catalog/packages.conf` (heredado de foo-installer): la base relevada de la máquina.
        // Solo con CachyOS, que es de donde salió la lista; en Arch algunos paquetes no están en los
        // repositorios y `pacstrap` fallaría. Lo que decide una opción no se duplica: el kernel lo
        // elige la distro, y el compositor, el terminal y SDDM sus opciones.
        if self.flavor == Flavor::CachyOs {
            for pkg in crate::catalog::packages().packages.iter().map(String::as_str) {
                let owned = (pkg == "niri" && self.compositor != Compositor::Niri)
                    || (pkg == "sddm" && !self.sddm)
                    || (pkg == "kitty" && self.terminal != "kitty");
                if !owned && !pkgs.contains(&pkg) {
                    pkgs.push(pkg);
                }
            }
        }
        pkgs.into_iter().map(String::from).collect()
    }
}

/// El `.desktop` del primer gestor de archivos gráfico entre las apps elegidas (los de terminal, como
/// yazi, no abren carpetas desde `xdg-open` sin un terminal asociado).
fn file_manager_desktop(apps: &[String]) -> Option<&'static str> {
    apps.iter().find_map(|a| match a.as_str() {
        "thunar" => Some("thunar.desktop"),
        "nautilus" => Some("org.gnome.Nautilus.desktop"),
        "nemo" => Some("nemo.desktop"),
        _ => None,
    })
}

/// La ciudad del clima a partir de la zona horaria: la última parte, con los `_` como espacios
/// (`America/Argentina/Buenos_Aires` → `Buenos Aires`). `None` para UTC, que no es una ciudad.
pub fn timezone_city(timezone: &str) -> Option<String> {
    let city = timezone.rsplit('/').next()?.replace('_', " ");
    (!city.is_empty() && city != "UTC").then_some(city)
}

/// `intel-ucode` o `amd-ucode` según `/proc/cpuinfo`.
pub fn ucode_for(cpuinfo: &str) -> Option<&'static str> {
    let vendor =
        cpuinfo.lines().find_map(|l| l.strip_prefix("vendor_id").and_then(|r| r.split(':').nth(1)))?.trim();
    match vendor {
        "GenuineIntel" => Some("intel-ucode"),
        "AuthenticAMD" => Some("amd-ucode"),
        _ => None,
    }
}

// ---- los pasos ----

#[derive(Debug, Clone)]
enum Step {
    /// Un programa. `warn_only`: si falla, avisa y sigue.
    Run { title: String, cmd: Cmd, warn_only: bool },
    /// Un archivo en el sistema nuevo (la ruta es la del sistema nuevo, con `/` al principio).
    Write { title: String, path: String, content: String, mode: u32 },
    /// `genfstab -U` al `/etc/fstab` del sistema nuevo.
    Fstab,
    /// Activa los idiomas en `/etc/locale.gen`.
    Locales,
    /// CachyOS: copia al sistema nuevo la configuración de `pacman` del live ISO (que trae el repositorio
    /// de CachyOS) y sus listas de espejos, para que el kernel y el resto se sigan actualizando de ahí.
    CopyRepos,
    /// La entrada de arranque (necesita el UUID de la raíz, que recién existe después de formatear).
    BootEntry,
    /// Copia el código de foo y este programa adentro del sistema nuevo.
    CopyFoo,
    /// La configuración de niri del usuario nuevo: la de niri sin las teclas de `foo-binds.kdl`, más los
    /// tres archivos de foo y los colores del tema ([`niri::merge`]).
    NiriConfig,
    /// Que niri arranque al entrar por la consola 1: se agrega al `.bash_profile` del usuario.
    Profile,
    /// Borra lo temporal: el código copiado y el permiso de `sudo` sin contraseña. Se corre siempre.
    Cleanup,
}

impl Step {
    fn title(&self) -> String {
        match self {
            Step::Run { title, .. } | Step::Write { title, .. } => title.clone(),
            Step::Fstab => t!("installer-step-fstab"),
            Step::Locales => t!("installer-step-locales"),
            Step::CopyRepos => t!("installer-step-copy-repos"),
            Step::BootEntry => t!("installer-step-boot-entry"),
            Step::CopyFoo => t!("installer-step-copy-foo"),
            Step::NiriConfig => t!("installer-step-niri-config"),
            Step::Profile => t!("installer-step-profile"),
            Step::Cleanup => t!("installer-step-cleanup"),
        }
    }
}

fn run(title: String, program: &str, args: &[&str]) -> Step {
    Step::Run { title, cmd: Cmd::new(program, args), warn_only: false }
}

fn chroot(title: String, mnt: &Path, args: &[&str]) -> Step {
    let mut full: Vec<String> = vec![mnt.display().to_string()];
    full.extend(args.iter().map(|a| a.to_string()));
    Step::Run { title, cmd: Cmd::new("arch-chroot", &full), warn_only: false }
}

fn write(title: String, path: &str, content: impl Into<String>, mode: u32) -> Step {
    Step::Write { title, path: path.into(), content: content.into(), mode }
}

/// El contenido de `/boot/loader/entries/*.conf`.
fn boot_entry(s: &Settings, uuid: &str) -> String {
    let (kernel, initramfs) = s.kernel();
    let mut text = format!("title   {}\nlinux   /{kernel}\n", s.flavor.label());
    if let Some(u) = s.ucode {
        let _ = writeln!(text, "initrd  /{u}.img");
    }
    let _ = writeln!(text, "initrd  /{initramfs}");
    let extra = if s.kernel_params.trim().is_empty() {
        String::new()
    } else {
        format!(" {}", s.kernel_params.trim())
    };
    let _ = writeln!(text, "options root=UUID={uuid} rw{extra}");
    text
}

/// `~/.config/tmux/tmux.conf`: las bindings de Omarchy (basecamp/omarchy). El popup de ayuda usa
/// `tmux list-keys` porque `omarchy-menu-tmux-keybindings` no existe en foo.
fn tmux_conf() -> &'static str {
    r##"# tmux: las bindings de Omarchy (basecamp/omarchy, config/tmux/tmux.conf).

# Prefix
set -g prefix C-Space
set -g prefix2 C-b
bind C-Space send-prefix

# Config and help
bind q source-file ~/.config/tmux/tmux.conf \; display "Configuration reloaded"
bind ? display-popup -E -w 80% -h 70% -T "Tmux keybindings" "tmux list-keys | less -R"

# Vi mode for copy
setw -g mode-keys vi
bind -T copy-mode-vi v send -X begin-selection
bind -T copy-mode-vi y send -X copy-selection-and-cancel

# Pane Controls
bind -n M-Enter split-window -v -c "#{pane_current_path}"
bind -n M-S-Enter split-window -h -c "#{pane_current_path}"
bind -n M-Escape kill-pane

bind h split-window -v -c "#{pane_current_path}"
bind v split-window -h -c "#{pane_current_path}"
bind x kill-pane

bind -n C-M-Left select-pane -L
bind -n C-M-Right select-pane -R
bind -n C-M-Up select-pane -U
bind -n C-M-Down select-pane -D

bind -n C-M-S-Left resize-pane -L 5
bind -n C-M-S-Down resize-pane -D 5
bind -n C-M-S-Up resize-pane -U 5
bind -n C-M-S-Right resize-pane -R 5

# Window navigation
bind r command-prompt -I "#W" "rename-window -- '%%'"
bind c new-window -c "#{pane_current_path}"
bind k kill-window

bind -n M-1 select-window -t 1
bind -n M-2 select-window -t 2
bind -n M-3 select-window -t 3
bind -n M-4 select-window -t 4
bind -n M-5 select-window -t 5
bind -n M-6 select-window -t 6
bind -n M-7 select-window -t 7
bind -n M-8 select-window -t 8
bind -n M-9 select-window -t 9

bind -n M-Left select-window -t -1
bind -n M-Right select-window -t +1
bind -n M-S-Left swap-window -t -1 \; select-window -t -1
bind -n M-S-Right swap-window -t +1 \; select-window -t +1

# Session controls
bind R command-prompt -I "#S" "rename-session -- '%%'"
bind C new-session -c "#{pane_current_path}"
bind K kill-session
bind P switch-client -p
bind N switch-client -n

bind -n M-Up switch-client -p
bind -n M-Down switch-client -n

# General
set -g default-terminal "tmux-256color"
set -ag terminal-overrides ",*:RGB"
set -g mouse on
set -g base-index 1
setw -g pane-base-index 1
set -g renumber-windows on
set -g history-limit 50000
set -g escape-time 0
set -g focus-events on
set -g set-clipboard on
set -g allow-passthrough on
setw -g aggressive-resize on
set -g detach-on-destroy off
set -g extended-keys on
set -g extended-keys-format csi-u
set -sg escape-time 10

# Status bar
set -g status-position top
set -g status-interval 5
set -g status-left-length 30
set -g status-right-length 50
set -g window-status-separator ""
set -gw automatic-rename on
set -gw automatic-rename-format '#{b:pane_current_path}'

# Theme
set -g status-style "bg=default,fg=default"
set -g status-left "#[fg=black,bg=blue,bold] #S #[bg=default] "
set -g status-right "#[fg=blue]#{?pane_in_mode,COPY ,}#{?client_prefix,PREFIX ,}#{?window_zoomed_flag,ZOOM ,}#[fg=brightblack]#h "
set -g window-status-format "#[fg=brightblack] #I:#W "
set -g window-status-current-format "#[fg=blue,bold] #I:#W "
set -g pane-border-style "fg=brightblack"
set -g pane-active-border-style "fg=blue"
set -g message-style "bg=default,fg=blue"
set -g message-command-style "bg=default,fg=blue"
set -g mode-style "bg=blue,fg=black"
setw -g clock-mode-colour blue
"##
}

/// `~/.config/kitty/kitty.conf`: incluye el tema de foo y abre siempre la misma sesión de tmux.
fn kitty_conf() -> &'static str {
    r#"# ~/.config/kitty/kitty.conf: written by `fooos install`.

include foo-theme.conf

font_family JetBrains Mono

# Aire y estela del cursor (smear). foo-theme.conf también los escribe; quedan como override.
window_padding_width 8
adjust_line_height 110%
cursor_trail 5
cursor_trail_decay 0.1 0.4
cursor_trail_start_threshold 2
confirm_os_window_close 0

# tmux: siempre la misma sesión. El `--` evita que kitty se coma `-A -s main` como opciones de launch.
map ctrl+shift+alt+t launch --type=window --cwd=current -- tmux new-session -A -s main
"#
}

/// Todos los pasos, en orden.
fn plan(s: &Settings, env: &Env) -> Vec<Step> {
    let mnt = env.mnt.as_path();
    let m = mnt.display().to_string();
    let (disk, esp, root) = (s.disk.path.clone(), s.esp(), s.root());
    let user = s.user.as_str();
    let home = format!("/home/{user}");
    let mut steps = vec![
        // 1. El disco.
        run(t!("installer-step-wipe-signatures"), "wipefs", &["--all", "--force", &disk]),
        run(t!("installer-step-zap"), "sgdisk", &["--zap-all", &disk]),
        run(
            t!("installer-step-partition"),
            "sgdisk",
            &[
                "-n",
                "1:0:+1GiB",
                "-t",
                "1:ef00",
                "-c",
                "1:EFI",
                "-n",
                "2:0:0",
                "-t",
                "2:8304",
                "-c",
                "2:Linux",
                &disk,
            ],
        ),
        run(t!("installer-step-partprobe"), "partprobe", &[&disk]),
        run(t!("installer-step-settle"), "udevadm", &["settle"]),
        run(t!("installer-step-format-esp"), "mkfs.fat", &["-F", "32", "-n", "EFI", &esp]),
        run(t!("installer-step-format-root"), "mkfs.ext4", &["-F", "-q", "-L", "linux", &root]),
        run(t!("installer-step-mount-root"), "mount", &[&root, &m]),
        run(t!("installer-step-mount-esp"), "mount", &["--mkdir", &esp, &format!("{m}/boot")]),
    ];
    // 2. El sistema base.
    let mut pacstrap = vec!["-K".to_string(), m.clone()];
    pacstrap.extend(s.packages());
    steps.push(Step::Run {
        title: t!("installer-step-pacstrap"),
        cmd: Cmd::new("pacstrap", &pacstrap),
        warn_only: false,
    });
    if s.flavor == Flavor::CachyOs {
        steps.push(Step::CopyRepos);
        steps.push(chroot(
            t!("installer-step-keys"),
            mnt,
            &["pacman-key", "--populate", "archlinux", "cachyos"],
        ));
    }
    steps.push(Step::Fstab);
    // 3. La configuración del sistema.
    steps.extend([
        Step::Run {
            title: t!("installer-step-timezone"),
            cmd: Cmd::new(
                "ln",
                &["-sf", &format!("/usr/share/zoneinfo/{}", s.timezone), &format!("{m}/etc/localtime")],
            ),
            warn_only: false,
        },
        Step::Run {
            title: t!("installer-step-hwclock"),
            cmd: Cmd::new("arch-chroot", &[m.as_str(), "hwclock", "--systohc"]),
            warn_only: true,
        },
        Step::Locales,
        chroot(t!("installer-step-locale-gen"), mnt, &["locale-gen"]),
        write(t!("installer-step-locale-conf"), "/etc/locale.conf", format!("LANG={}\n", s.locale), 0o644),
        write(t!("installer-step-vconsole"), "/etc/vconsole.conf", format!("KEYMAP={}\n", s.keymap), 0o644),
        write(t!("installer-step-hostname"), "/etc/hostname", format!("{}\n", s.hostname), 0o644),
        write(
            t!("installer-step-hosts"),
            "/etc/hosts",
            format!(
                "127.0.0.1\tlocalhost\n::1\t\tlocalhost\n127.0.1.1\t{h}.localdomain\t{h}\n",
                h = s.hostname
            ),
            0o644,
        ),
    ]);
    // 4. El arranque.
    steps.extend([
        chroot(t!("installer-step-bootctl"), mnt, &["bootctl", "install"]),
        write(
            t!("installer-step-loader"),
            "/boot/loader/loader.conf",
            "default  arch.conf\ntimeout  3\nconsole-mode  max\neditor   no\n",
            0o644,
        ),
        Step::BootEntry,
        chroot(t!("installer-step-mkinitcpio"), mnt, &["mkinitcpio", "-P"]),
    ]);
    // Los servicios del sistema: los de siempre y, con CachyOS, los de `packages.conf`. SDDM va aparte
    // (solo con `--sddm`, con `-f`).
    let mut services = vec!["NetworkManager.service".to_string(), "systemd-timesyncd.service".to_string()];
    if s.flavor == Flavor::CachyOs {
        for service in &crate::catalog::packages().services {
            if service != "sddm.service" && !services.contains(service) {
                services.push(service.clone());
            }
        }
    }
    services.insert(0, "systemctl".into());
    services.insert(1, "enable".into());
    steps.push(chroot(
        t!("installer-step-services"),
        mnt,
        &services.iter().map(String::as_str).collect::<Vec<_>>(),
    ));
    // Los servicios de usuario para todos (`pipewire`, `wireplumber`): arrancan con cada sesión.
    if s.flavor == Flavor::CachyOs && !crate::catalog::packages().user_services.is_empty() {
        let mut cmd = vec!["systemctl".to_string(), "--global".to_string(), "enable".to_string()];
        cmd.extend(crate::catalog::packages().user_services.iter().cloned());
        steps.push(chroot(
            t!("installer-step-enable-global-user"),
            mnt,
            &cmd.iter().map(String::as_str).collect::<Vec<_>>(),
        ));
    }
    // 5. El usuario.
    steps.extend([
        if s.sudo {
            chroot(
                t!("installer-step-useradd"),
                mnt,
                &["useradd", "-m", "-G", "wheel", "-s", &s.shell.path(), user],
            )
        } else {
            chroot(t!("installer-step-useradd-no-sudo"), mnt, &["useradd", "-m", "-s", &s.shell.path(), user])
        },
        Step::Run {
            title: t!("installer-step-password"),
            cmd: Cmd::new("arch-chroot", &[m.as_str(), "chpasswd"])
                .stdin(format!("{user}:{}\n", s.password.expose())),
            warn_only: false,
        },
    ]);
    if s.sudo {
        steps.push(chroot(t!("installer-step-lock-root"), mnt, &["passwd", "-l", "root"]));
        steps.push(write(
            t!("installer-step-sudoers"),
            "/etc/sudoers.d/10-wheel",
            "%wheel ALL=(ALL:ALL) ALL\n",
            0o440,
        ));
    } else {
        steps.push(Step::Run {
            title: t!("installer-step-root-password"),
            cmd: Cmd::new("arch-chroot", &[m.as_str(), "chpasswd"])
                .stdin(format!("root:{}\n", s.root_password.expose())),
            warn_only: false,
        });
    }
    steps.extend([
        // Temporal: `fooos setup` corre `sudo pacman` sin una terminal que pida la contraseña.
        write(
            t!("installer-step-temp-sudo"),
            "/etc/sudoers.d/99-fooos-install",
            format!("{user} ALL=(ALL:ALL) NOPASSWD: ALL\n"),
            0o440,
        ),
    ]);
    // La shell: su framework de fondo (en /opt) y el archivo de arranque con el prompt.
    {
        let (url, dir) = s.shell.framework();
        steps.push(Step::Run {
            title: t!("installer-step-shell-framework", shell = s.shell.name()),
            cmd: Cmd::new("arch-chroot", &[m.as_str(), "git", "clone", "--depth", "1", url, dir]),
            warn_only: true,
        });
        if s.shell == Shell::Fish {
            steps.push(Step::Run {
                title: t!("installer-step-omf"),
                cmd: as_user_cmd(
                    &m,
                    user,
                    &home,
                    &["fish", "/opt/oh-my-fish/bin/install", "--offline", "--noninteractive", "--yes"],
                ),
                warn_only: true,
            });
        }
        let (rc, content) = match s.shell {
            Shell::Bash => (".bashrc", shells::bashrc(s.prompt)),
            Shell::Zsh => (".zshrc", shells::zshrc(s.prompt)),
            Shell::Fish => (".config/fish/config.fish", shells::fish_config(s.prompt)),
        };
        steps.push(write(
            t!("installer-step-rc", shell = s.shell.name()),
            &format!("{home}/{rc}"),
            content,
            0o644,
        ));
    }
    // tmux (bindings de Omarchy) y, con kitty, su configuración con el atajo a la sesión `main`.
    steps.push(write(
        t!("installer-step-tmux"),
        &format!("{home}/.config/tmux/tmux.conf"),
        tmux_conf(),
        0o644,
    ));
    if s.terminal == "kitty" {
        steps.push(write(
            t!("installer-step-kitty"),
            &format!("{home}/.config/kitty/kitty.conf"),
            kitty_conf(),
            0o644,
        ));
    }
    // 6. foo.
    let compositor = match s.compositor {
        Compositor::Niri => "niri",
        Compositor::Hyprland => "hyprland",
        Compositor::None => "none",
    };
    // Los argumentos de `fooos setup` adentro del sistema nuevo.
    let mut setup_args: Vec<String> = [
        "runuser",
        "-u",
        user,
        "--",
        "env",
        &format!("HOME={home}"),
        "TMPDIR=/var/tmp",
        "/var/tmp/fooos-install/fooos",
        "setup",
        "--source",
        "/var/tmp/fooos-install/foo",
        "--compositor",
        compositor,
        "--yes",
        "--skip-units",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    if s.minimal {
        setup_args.push("--minimal".into());
    }
    if s.sddm {
        setup_args.push("--sddm".into());
    }
    // Los del AUR (`aur:nombre`) no los instala `fooos setup`: van aparte, después, con `makepkg`.
    let repo_apps: Vec<&str> = s
        .apps
        .iter()
        .map(String::as_str)
        .filter(|a| {
            crate::setup::aur_name(a).is_none()
                && crate::setup::any_name(a).is_none()
                && crate::setup::gh_name(a).is_none()
        })
        .collect();
    let aur_apps: Vec<&str> = s.apps.iter().filter_map(|a| crate::setup::aur_name(a)).collect();
    // `any:`: de pacman si está en los repositorios y, si no, del AUR (CachyOS trae algunos que Arch no).
    let any_apps: Vec<&str> = s.apps.iter().filter_map(|a| crate::setup::any_name(a)).collect();
    // `gh:`: el último release de GitHub (el tar.gz x86_64), extraído en el sistema nuevo.
    let gh_apps: Vec<&str> = s.apps.iter().filter_map(|a| crate::setup::gh_name(a)).collect();
    if !repo_apps.is_empty() {
        setup_args.push("--with".into());
        setup_args.push(repo_apps.join(","));
    }
    // `fooos setup` habla en el mismo idioma que este instalador.
    if let Some(language) = &s.language {
        setup_args.push("--lang".into());
        setup_args.push(language.clone());
    }
    steps.extend([
        Step::CopyFoo,
        chroot(
            t!("installer-step-chown-source"),
            mnt,
            &["chown", "-R", &format!("{user}:{user}"), "/var/tmp/fooos-install"],
        ),
        chroot(t!("installer-step-setup"), mnt, &setup_args.iter().map(String::as_str).collect::<Vec<_>>()),
        chroot(
            t!("installer-step-enable-global"),
            mnt,
            &[
                "systemctl",
                "--global",
                "enable",
                "food.service",
                "foo-shell.service",
                "foo-clipboard.service",
            ],
        ),
    ]);
    // Lo que abren Mod+Return y Mod+F: el terminal elegido (`foo terminal` usa `launcher.terminal`) y, si se
    // eligió un gestor de archivos gráfico, el que abre las carpetas (`foo files` usa `xdg-open`). Si algo
    // falla es un aviso: los atajos igual buscan un terminal y el gestor que haya.
    let foo_as_user = |args: &[&str]| -> Vec<String> {
        let mut full: Vec<String> =
            ["runuser", "-u", user, "--", "env"].iter().map(|a| a.to_string()).collect();
        full.push(format!("HOME={home}"));
        full.push(format!("XDG_CONFIG_HOME={home}/.config"));
        full.extend(args.iter().map(|a| a.to_string()));
        full
    };
    let terminal_cmd =
        foo_as_user(&["/usr/bin/foo", "config", "set", "launcher.terminal", s.terminal.as_str()]);
    steps.push(Step::Run {
        title: t!("installer-step-terminal"),
        cmd: Cmd::new("arch-chroot", &[vec![m.clone()], terminal_cmd].concat()),
        warn_only: true,
    });
    // El idioma de foo: el que se eligió para instalar (si no se eligió, foo sigue al `locale`).
    if let Some(language) = &s.language {
        let language_cmd = foo_as_user(&["/usr/bin/foo", "config", "set", "language", language.as_str()]);
        steps.push(Step::Run {
            title: t!("installer-step-language"),
            cmd: Cmd::new("arch-chroot", &[vec![m.clone()], language_cmd].concat()),
            warn_only: true,
        });
    }
    // El clima de la ciudad de la zona horaria elegida: `foo weather set-city` busca sus coordenadas.
    if let Some(city) = timezone_city(&s.timezone) {
        let weather_cmd = foo_as_user(&["/usr/bin/foo", "weather", "set-city", city.as_str()]);
        steps.push(Step::Run {
            title: t!("installer-step-weather", city = city.as_str()),
            cmd: Cmd::new("arch-chroot", &[vec![m.clone()], weather_cmd].concat()),
            warn_only: true,
        });
    }
    if let Some(desktop) = file_manager_desktop(&s.apps) {
        let mime_cmd = foo_as_user(&["xdg-mime", "default", desktop, "inode/directory"]);
        steps.push(Step::Run {
            title: t!("installer-step-file-manager"),
            cmd: Cmd::new("arch-chroot", &[vec![m.clone()], mime_cmd].concat()),
            warn_only: true,
        });
    }
    // Los colores para niri y Zen: la configuración de niri incluye este archivo, y niri se queja si
    // no existe. Si falla, se corta acá (mejor que un niri que arranca con la configuración rota).
    if s.compositor == Compositor::Niri {
        steps.push(chroot(
            t!("installer-step-theme-export"),
            mnt,
            &[
                "runuser",
                "-u",
                user,
                "--",
                "env",
                &format!("HOME={home}"),
                &format!("XDG_CONFIG_HOME={home}/.config"),
                "/usr/bin/foo",
                "theme",
                "export",
            ],
        ));
    }
    // Paquetes del AUR: se bajan y se construyen como el usuario nuevo (con el `sudo` temporal para el
    // `pacman -U` de `makepkg -i`). Si uno falla no se cancela la instalación del sistema: es un aviso.
    for name in &aur_apps {
        let script = "set -e; d=$(mktemp -d /var/tmp/aur.XXXXXX); git clone --depth 1 \"https://aur.archlinux.org/$1.git\" \"$d/$1\"; cd \"$d/$1\"; makepkg -si --noconfirm; rm -rf \"$d\"";
        steps.push(Step::Run {
            title: t!("installer-step-aur", package = *name),
            cmd: Cmd::new(
                "arch-chroot",
                &[
                    m.as_str(),
                    "runuser",
                    "-u",
                    user,
                    "--",
                    "env",
                    &format!("HOME={home}"),
                    "TMPDIR=/var/tmp",
                    "sh",
                    "-c",
                    script,
                    "sh",
                    name,
                ],
            ),
            warn_only: true,
        });
    }
    for name in &any_apps {
        let script = "set -e; if pacman -Si \"$1\" >/dev/null 2>&1; then sudo pacman -S --needed --noconfirm \"$1\"; else d=$(mktemp -d /var/tmp/aur.XXXXXX); git clone --depth 1 \"https://aur.archlinux.org/$1.git\" \"$d/$1\"; cd \"$d/$1\"; makepkg -si --noconfirm; rm -rf \"$d\"; fi";
        steps.push(Step::Run {
            title: t!("installer-step-any", package = *name),
            cmd: as_user_cmd(&m, user, &home, &["sh", "-c", script, "sh", name]),
            warn_only: true,
        });
    }
    // Programas de GitHub (`gh:OWNER/REPO`): se baja el tar.gz x86_64 del último release desde el live y se
    // extrae en el sistema nuevo (los tarballs traen usr/bin, .desktop, íconos...). Si uno falla, es un aviso.
    for repo in &gh_apps {
        let script = r#"set -e; url=$(curl -fsS "https://api.github.com/repos/$1/releases/latest" | grep -o '"browser_download_url": *"[^"]*"' | sed 's/.*"\(https[^"]*\)"/\1/' | grep -E 'x86_64-linux\.tar\.gz$' | head -n1); [ -n "$url" ]; t=$(mktemp); curl -fsSL "$url" -o "$t"; tar --no-same-owner -xzf "$t" -C "$2"; rm -f "$t""#;
        steps.push(Step::Run {
            title: t!("installer-step-gh", package = *repo),
            cmd: Cmd::new("sh", &["-c", script, "sh", repo, m.as_str()]),
            warn_only: true,
        });
    }
    // Engram (la memoria de los agentes) en cada agente de terminal elegido, y las skills de foo en los que las leen.
    // Si algo falla es un aviso: el agente se configura a mano con `engram setup <agente>` y `foo skills sync`.
    for slug in shells::engram_slugs(&s.agents) {
        steps.push(Step::Run {
            title: t!("installer-step-engram", agent = slug),
            cmd: as_user_cmd(&m, user, &home, &["engram", "setup", slug]),
            warn_only: true,
        });
    }
    // Los foodies: lo que hace cada agente llega a la barra. Claude Code, con los hooks de `foo agent install-hooks`;
    // OpenCode, con el plugin del paquete enlazado en su carpeta de plugins. Un fallo es un aviso.
    if s.agents.iter().any(|a| a == "claude-code") {
        steps.push(Step::Run {
            title: t!("installer-step-claude-hooks"),
            cmd: as_user_cmd(&m, user, &home, &["/usr/bin/foo", "agent", "install-hooks"]),
            warn_only: true,
        });
    }
    if s.agents.iter().any(|a| a == "opencode") {
        let script = "set -e; mkdir -p \"$HOME/.config/opencode/plugins\"; ln -sf /usr/share/foo/opencode/foo-agent.js \"$HOME/.config/opencode/plugins/foo-agent.js\"";
        steps.push(Step::Run {
            title: t!("installer-step-opencode-plugin"),
            cmd: as_user_cmd(&m, user, &home, &["sh", "-c", script]),
            warn_only: true,
        });
    }
    // El fondo de foo (las luces de la bienvenida y del inicio de sesión, hasta que se elija una imagen).
    // Ya viene encendido por defecto (ADR 0023); se deja escrito en la config del usuario nuevo para que no
    // dependa del valor por defecto. Es un aviso si falla.
    steps.push(Step::Run {
        title: t!("installer-step-wallpaper"),
        cmd: as_user_cmd(&m, user, &home, &["/usr/bin/foo", "wallpaper", "on"]),
        warn_only: true,
    });
    let skill_agents = shells::skills_agents(&s.agents);
    if !skill_agents.is_empty() {
        steps.push(Step::Run {
            title: t!("installer-step-skills"),
            cmd: as_user_cmd(
                &m,
                user,
                &home,
                &["/usr/bin/foo", "skills", "sync", "--agent", &skill_agents.join(",")],
            ),
            warn_only: true,
        });
    }
    // Servicios de lo que se eligió (si el paquete no estaba en los repositorios, no se habilita nada: es solo un aviso).
    for (pkg, unit) in [("bluez", "bluetooth.service"), ("cups", "cups.service")] {
        if services.iter().any(|s| s == unit) {
            continue; // ya se habilitó con los servicios del sistema
        }
        // También si viene en la lista recomendada (sin `--minimal`): `fooos setup` lo instala.
        if s.apps.iter().any(|a| a == pkg) || (!s.minimal && crate::setup::RECOMMENDED.contains(&pkg)) {
            steps.push(Step::Run {
                title: t!("installer-step-enable-unit", unit = unit),
                cmd: Cmd::new("arch-chroot", &[m.as_str(), "systemctl", "enable", unit]),
                warn_only: true,
            });
        }
    }
    // SDDM no arranca solo: sin la unidad habilitada el equipo reinicia a una consola. `-f` pisa
    // el display-manager que hubiera.
    if s.sddm {
        steps.push(chroot(t!("installer-step-sddm"), mnt, &["systemctl", "enable", "-f", "sddm.service"]));
    }
    if s.compositor == Compositor::Niri {
        steps.push(Step::NiriConfig);
        steps.push(Step::Profile);
    }
    steps.extend([
        chroot(t!("installer-step-chown-home"), mnt, &["chown", "-R", &format!("{user}:{user}"), &home]),
        Step::Cleanup,
        run(t!("installer-step-sync"), "sync", &[]),
        // gpg-agent y dirmngr (de pacman-key, dentro del chroot) quedan vivos y dejan el disco
        // «ocupado»: se cierran antes de desmontar. Si no hay nada que cerrar, no es un error.
        Step::Run {
            title: t!("installer-step-kill"),
            cmd: Cmd::new("sh", &["-c", &format!("fuser -km {m} >/dev/null 2>&1; sleep 1; exit 0")]),
            warn_only: true,
        },
        run(t!("installer-step-umount"), "umount", &["-R", &m]),
    ]);
    steps
}

/// Descomenta (o agrega) `locale UTF-8` en el texto de `locale.gen`.
pub fn enable_locales(text: &str, locales: &[String]) -> String {
    let mut out: Vec<String> = text.lines().map(String::from).collect();
    for locale in locales {
        let wanted = format!("{locale} UTF-8");
        let at = out.iter().position(|l| l.trim_start_matches('#').trim() == wanted);
        match at {
            Some(i) => out[i] = wanted,
            None => out.push(wanted),
        }
    }
    out.join("\n") + "\n"
}

// ---- ejecutar ----

/// Copia `from` en `to` (carpetas), sin `target/` ni `.git/`.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "target" || name == ".git" {
            continue;
        }
        let (src, dst) = (entry.path(), to.join(&name));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&src, &dst)?;
        } else if kind.is_file() {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

fn on_mnt(env: &Env, path: &str) -> PathBuf {
    env.mnt.join(path.trim_start_matches('/'))
}

fn write_file(env: &Env, path: &str, content: &str, mode: u32) -> Result<(), Error> {
    let target = on_mnt(env, path);
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    fs::write(&target, content).map_err(|e| {
        Error::Io(t!("installer-cannot-write", path = target.display().to_string(), error = e.to_string()))
    })?;
    fs::set_permissions(&target, fs::Permissions::from_mode(mode)).map_err(io)
}

/// Un comando del sistema nuevo, corrido como el usuario (con su `HOME` y su `XDG_CONFIG_HOME`).
fn as_user_cmd(mnt: &str, user: &str, home: &str, args: &[&str]) -> Cmd {
    let mut full: Vec<String> =
        [mnt, "runuser", "-u", user, "--", "env"].iter().map(|a| a.to_string()).collect();
    full.push(format!("HOME={home}"));
    full.push(format!("XDG_CONFIG_HOME={home}/.config"));
    full.extend(args.iter().map(|a| a.to_string()));
    Cmd::new("arch-chroot", &full)
}

fn failed(step: &Step, code: i32) -> Error {
    Error::Failed { step: step.title(), code }
}

fn exec(
    step: &Step,
    s: &Settings,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
) -> Result<(), Error> {
    match step {
        Step::Run { cmd, warn_only, .. } => {
            let code = runner.status(cmd).map_err(|e| Error::Io(cannot_run(cmd, &e)))?;
            if code != 0 {
                if *warn_only {
                    writeln!(out, "  {}", t!("installer-step-warning", command = cmd.display(), code = code))
                        .map_err(io)?;
                } else {
                    return Err(failed(step, code));
                }
            }
        }
        Step::Write { path, content, mode, .. } => write_file(env, path, content, *mode)?,
        Step::Fstab => {
            let (code, text) =
                runner.output(&Cmd::new("genfstab", &["-U", &env.mnt.display().to_string()])).map_err(io)?;
            if code != 0 || !text.contains("UUID=") {
                return Err(failed(step, code));
            }
            write_file(env, "/etc/fstab", &text, 0o644)?;
        }
        Step::Locales => {
            let path = on_mnt(env, "/etc/locale.gen");
            let current = fs::read_to_string(&path).unwrap_or_default();
            let mut locales = vec!["en_US.UTF-8".to_string()];
            if s.locale != "en_US.UTF-8" {
                locales.push(s.locale.clone());
            }
            write_file(env, "/etc/locale.gen", &enable_locales(&current, &locales), 0o644)?;
        }
        Step::BootEntry => {
            let (code, text) =
                runner.output(&Cmd::new("blkid", &["-s", "UUID", "-o", "value", &s.root()])).map_err(io)?;
            let uuid = text.trim();
            if code != 0 || uuid.len() != 36 || !uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
                return Err(Error::Io(t!("installer-no-uuid", partition = s.root(), output = uuid)));
            }
            write_file(env, "/boot/loader/entries/arch.conf", &boot_entry(s, uuid), 0o644)?;
        }
        Step::CopyRepos => {
            let conf = env.host_etc.join("pacman.conf");
            let path = conf.display().to_string();
            let text = fs::read_to_string(&conf).map_err(|e| {
                Error::Io(t!("installer-cannot-read", path = path.as_str(), error = e.to_string()))
            })?;
            // Si el live no trae el repositorio de CachyOS configurado, se usa el pacman.conf que trae
            // fooos (el del catálogo de foo-installer): así no queda un sistema sin actualizaciones.
            let text = if text.contains("[cachyos") { text } else { crate::catalog::PACMAN_CONF.to_string() };
            write_file(env, "/etc/pacman.conf", &text, 0o644)?;
            // Las listas de espejos de CachyOS, las que haya (la genérica y las de las variantes v3 y v4).
            for name in ["cachyos-mirrorlist", "cachyos-v3-mirrorlist", "cachyos-v4-mirrorlist"] {
                if let Ok(list) = fs::read_to_string(env.host_etc.join("pacman.d").join(name)) {
                    write_file(env, &format!("/etc/pacman.d/{name}"), &list, 0o644)?;
                }
            }
        }
        Step::CopyFoo => {
            let base = on_mnt(env, "/var/tmp/fooos-install");
            copy_tree(&s.source, &base.join("foo"))
                .map_err(|e| Error::Io(t!("installer-cannot-copy-source", error = e.to_string())))?;
            fs::copy(&env.exe, base.join("fooos"))
                .map_err(|e| Error::Io(t!("installer-cannot-copy-fooos", error = e.to_string())))?;
            fs::set_permissions(base.join("fooos"), fs::Permissions::from_mode(0o755)).map_err(io)?;
        }
        Step::NiriConfig => {
            // La de niri por defecto, sin las teclas que define foo, más los tres archivos de foo y los
            // colores del tema (`foo theme export` ya corrió antes, como el usuario).
            let default = fs::read_to_string(on_mnt(env, "/usr/share/doc/niri/default-config.kdl"));
            let share = on_mnt(env, "/usr/share/foo/compositors/niri");
            let files: std::io::Result<Vec<String>> =
                niri::FILES.iter().map(|f| fs::read_to_string(share.join(f))).collect();
            let (Ok(default), Ok(files)) = (default, files) else {
                writeln!(out, "  {}", t!("installer-niri-config-missing")).map_err(io)?;
                return Ok(());
            };
            let binds =
                niri::FILES.iter().position(|f| *f == "foo-binds.kdl").map_or("", |i| files[i].as_str());
            let export = format!("/home/{}/.config/foo/export/niri.kdl", s.user);
            let merged = niri::merge(&default, binds, Some(&export));
            let dir = format!("/home/{}/.config/niri", s.user);
            for (file, text) in niri::FILES.iter().zip(&files) {
                write_file(env, &format!("{dir}/{file}"), text, 0o644)?;
            }
            write_file(env, &format!("{dir}/config.kdl"), &merged.text, 0o644)?;
            if !merged.dropped.is_empty() {
                writeln!(out, "  {}", t!("installer-niri-binds-dropped", keys = merged.dropped.join(", ")))
                    .map_err(io)?;
            }
        }
        Step::Profile => {
            let (rel, snippet) = shells::niri_login(s.shell);
            let path = format!("/home/{}/{rel}", s.user);
            let current = fs::read_to_string(on_mnt(env, &path)).unwrap_or_default();
            // Una sola vez: si ya está, no se repite.
            if !current.contains(PROFILE_MARK) {
                let mut text = current;
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(snippet);
                write_file(env, &path, &text, 0o644)?;
            }
        }
        Step::Cleanup => cleanup(env),
    }
    Ok(())
}

/// Lo que se agrega al `.bash_profile`: al entrar por la consola 1 sin una sesión gráfica, arranca niri.
///
/// La variable `FUOS_NIRI` es una guardia **necesaria**: `niri-session` se vuelve a ejecutar a sí mismo
/// como shell de login (`bash -l`), y esa shell lee este mismo archivo; sin la guardia volvería a
/// ejecutar `niri-session`, en un bucle infinito en el que niri nunca arranca. (Lo encontró la prueba
/// real: el proceso quedaba dando vueltas en la consola 1.)
const PROFILE_MARK: &str = "# foo: on login at console 1";

/// Borra lo temporal. No falla: si algo no está, no importa.
fn cleanup(env: &Env) {
    let _ = fs::remove_dir_all(on_mnt(env, "/var/tmp/fooos-install"));
    let _ = fs::remove_file(on_mnt(env, "/etc/sudoers.d/99-fooos-install"));
}

fn execute(
    steps: &[Step],
    s: &Settings,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
) -> Result<(), Error> {
    let total = steps.len();
    for (n, step) in steps.iter().enumerate() {
        writeln!(out, "\n[{}/{total}] {}", n + 1, step.title()).map_err(io)?;
        if let Err(e) = exec(step, s, env, runner, out) {
            // Lo temporal se borra igual, y se suelta el montaje si se puede: el disco queda como está.
            cleanup(env);
            let _ = runner.status(&Cmd::new("umount", &["-R", &env.mnt.display().to_string()]));
            return Err(e);
        }
    }
    Ok(())
}

// ---- preguntar ----

fn read_line(input: &mut dyn BufRead) -> Result<String, Error> {
    let mut line = String::new();
    if input.read_line(&mut line).map_err(io)? == 0 {
        return Err(Error::Refused(t!("installer-input-closed")));
    }
    Ok(line.trim_end_matches(['\n', '\r']).to_string())
}

fn ask_value(
    out: &mut dyn Write,
    input: &mut dyn BufRead,
    label: &str,
    default: Option<&str>,
    valid: &dyn Fn(&str) -> bool,
) -> Result<String, Error> {
    loop {
        match default {
            Some(d) => write!(out, "{label} [{d}]: "),
            None => write!(out, "{label}: "),
        }
        .map_err(io)?;
        out.flush().map_err(io)?;
        let answer = read_line(input)?;
        let value = if answer.trim().is_empty() {
            default.unwrap_or("").to_string()
        } else {
            answer.trim().to_string()
        };
        if valid(&value) {
            return Ok(value);
        }
        writeln!(out, "  {}", t!("installer-invalid-retry")).map_err(io)?;
    }
}

/// Pide la contraseña dos veces sin mostrarla (`stty -echo`). `label`: «Contraseña del usuario».
fn ask_password(
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
    label: &str,
) -> Result<String, Error> {
    loop {
        let _ = runner.status(&Cmd::new("stty", &["-echo"]));
        write!(out, "{label}: ").map_err(io)?;
        out.flush().map_err(io)?;
        let first = read_line(input);
        write!(out, "\n{}: ", t!("installer-ask-password-again")).map_err(io)?;
        out.flush().map_err(io)?;
        let second = read_line(input);
        let _ = runner.status(&Cmd::new("stty", &["echo"]));
        writeln!(out).map_err(io)?;
        let (first, second) = (first?, second?);
        if first != second {
            writeln!(out, "  {}", t!("installer-passwords-mismatch")).map_err(io)?;
        } else if !valid_password(&first) {
            writeln!(out, "  {}", t!("installer-password-invalid")).map_err(io)?;
        } else {
            return Ok(first);
        }
    }
}

fn choose_disk(out: &mut dyn Write, input: &mut dyn BufRead, found: &[Target]) -> Result<Target, Error> {
    writeln!(out, "\n{}", t!("installer-choose-disk")).map_err(io)?;
    for (n, target) in found.iter().enumerate() {
        writeln!(out, "  {}) {}\n       {}", n + 1, target.describe(), target.describe_contents())
            .map_err(io)?;
    }
    write!(out, "{} ", t!("installer-choose-number", count = found.len())).map_err(io)?;
    out.flush().map_err(io)?;
    let answer = read_line(input)?;
    answer
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| found.get(i))
        .cloned()
        .ok_or_else(|| Error::Refused(t!("installer-not-an-option", answer = answer.as_str())))
}

/// Reúne y valida todo lo que hace falta, preguntando lo que no se dio.
fn collect(
    opts: &Options,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
) -> Result<Settings, Error> {
    // La distro: la pedida o la del live ISO.
    let flavor = match opts.flavor {
        Some(f) => f,
        None => match distro::detect(&env.os_release) {
            Ok(Distro::Arch) => Flavor::Arch,
            Ok(Distro::CachyOs) => Flavor::CachyOs,
            Ok(Distro::ArchBased(id)) => return Err(Error::Refused(t!("installer-arch-based-iso", id = id))),
            Err(e) => return Err(Error::Refused(e)),
        },
    };
    let devs = device::list(runner).map_err(Error::Refused)?;
    let disk = match &opts.disk {
        Some(path) => device::check_install_disk(&devs, path, MIN_DISK).map_err(Error::Refused)?,
        None => {
            if opts.yes {
                return Err(Error::Refused(t!("installer-yes-needs-disk")));
            }
            let found = device::install_targets(&devs, MIN_DISK);
            if found.is_empty() {
                return Err(Error::Refused(t!("installer-no-free-disk", size = human(MIN_DISK))));
            }
            choose_disk(out, input, &found)?
        }
    };
    let source = crate::setup::find_source(opts.source.as_deref(), &env.cwd)?;

    let hostname = match &opts.hostname {
        Some(h) if valid_hostname(h) => h.clone(),
        Some(h) => return Err(Error::Refused(t!("installer-invalid-hostname", hostname = h))),
        None if opts.yes => "foo".to_string(),
        None => ask_value(out, input, &t!("installer-ask-hostname"), Some("foo"), &valid_hostname)?,
    };
    let user = match &opts.user {
        Some(u) if valid_username(u) => u.clone(),
        Some(u) => return Err(Error::Refused(t!("installer-invalid-user", user = u))),
        None if opts.yes => return Err(Error::Refused(t!("installer-yes-needs-user"))),
        None => ask_value(out, input, &t!("installer-ask-user"), None, &valid_username)?,
    };
    let timezone = match &opts.timezone {
        Some(z) if valid_timezone(z, &env.zoneinfo) => z.clone(),
        Some(z) => return Err(Error::Refused(t!("installer-invalid-timezone", timezone = z))),
        None if opts.yes => "UTC".to_string(),
        None => ask_value(out, input, &t!("installer-ask-timezone"), Some("UTC"), &|z| {
            valid_timezone(z, &env.zoneinfo)
        })?,
    };
    let locale = match &opts.locale {
        Some(l) => {
            normalize_locale(l).ok_or_else(|| Error::Refused(t!("installer-invalid-locale", locale = l)))?
        }
        None if opts.yes => "en_US.UTF-8".to_string(),
        None => {
            let l = ask_value(out, input, &t!("installer-ask-locale"), Some("en_US.UTF-8"), &|l| {
                normalize_locale(l).is_some()
            })?;
            normalize_locale(&l).unwrap_or(l)
        }
    };
    let keymap = match &opts.keymap {
        Some(k) if valid_keymap(k) => k.clone(),
        Some(k) => return Err(Error::Refused(t!("installer-invalid-keymap", keymap = k))),
        None if opts.yes => "us".to_string(),
        None => ask_value(out, input, &t!("installer-ask-keymap"), Some("us"), &valid_keymap)?,
    };
    if !valid_kernel_params(&opts.kernel_params) {
        return Err(Error::Refused(t!("installer-invalid-kernel-params")));
    }
    // El idioma de foo: uno de los que trae (lo valida también `--lang`, pero las opciones pueden venir de otro lado).
    if let Some(language) = &opts.language {
        if !foo_i18n::available().contains(language) {
            let available = foo_i18n::available().join(", ");
            let error = t!("installer-unknown-language", language = language, available = available);
            return Err(Error::Refused(error));
        }
    }
    let terminal = match opts.terminal.as_deref() {
        None => TERMINALS[0].0.to_string(),
        Some(t) if valid_terminal(t) => t.to_string(),
        Some(t) => {
            let list: Vec<&str> = TERMINALS.iter().map(|(p, _)| *p).collect();
            let list = list.join(", ");
            return Err(Error::Refused(t!("installer-invalid-terminal", terminal = t, list = list)));
        }
    };
    if let Some(bad) = opts.apps.iter().find(|a| !crate::setup::valid_app(a)) {
        return Err(Error::Refused(t!("installer-invalid-package", package = bad)));
    }
    let shell = match opts.shell.as_deref() {
        None => Shell::Bash,
        Some(t) => Shell::parse(t).ok_or_else(|| Error::Refused(t!("installer-invalid-shell", shell = t)))?,
    };
    let prompt = match opts.prompt.as_deref() {
        None => Prompt::Foo,
        Some(t) => {
            Prompt::parse(t).ok_or_else(|| Error::Refused(t!("installer-invalid-prompt", prompt = t)))?
        }
    };
    if let Some(bad) = opts.agents.iter().find(|a| !shells::valid_agent(a)) {
        let known: Vec<&str> = shells::AGENTS.iter().map(|a| a.id).collect();
        return Err(Error::Refused(t!("installer-invalid-agent", agent = bad, list = known.join(", "))));
    }
    // Las apps elegidas más las de los agentes (con Engram si alguno de terminal lo usa), sin repetir.
    let mut apps = opts.apps.clone();
    for app in shells::apps_for(&opts.agents) {
        if !apps.contains(&app) {
            apps.push(app);
        }
    }
    let sudo = !opts.no_sudo;
    // Las contraseñas: de la entrada (la del usuario y, sin sudo, la de root en la línea siguiente), o
    // preguntadas dos veces cada una (en una simulación no hacen falta).
    let mut passwords = Vec::new();
    for (root, needed) in [(false, true), (true, !sudo)] {
        if !needed || opts.dry_run {
            passwords.push(Secret::default());
        } else if opts.password_stdin {
            let p = read_line(input)?;
            if !valid_password(&p) {
                return Err(Error::Refused(if root {
                    t!("installer-root-password-invalid")
                } else {
                    t!("installer-user-password-invalid")
                }));
            }
            passwords.push(Secret::from(p));
        } else if opts.yes {
            return Err(Error::Refused(t!("installer-yes-needs-password-stdin")));
        } else {
            let label =
                if root { t!("installer-ask-root-password") } else { t!("installer-ask-user-password") };
            passwords.push(Secret::from(ask_password(runner, out, input, &label)?));
        }
    }
    let root_password = passwords.pop().unwrap_or_default();
    let password = passwords.pop().unwrap_or_default();
    let ucode = fs::read_to_string(&env.cpuinfo).ok().and_then(|c| ucode_for(&c));
    Ok(Settings {
        flavor,
        disk,
        hostname,
        user,
        password,
        sudo,
        root_password,
        terminal,
        minimal: opts.minimal,
        apps,
        sddm: opts.sddm,
        shell,
        prompt,
        agents: opts.agents.clone(),
        timezone,
        locale,
        keymap,
        compositor: opts.compositor,
        kernel_params: opts.kernel_params.trim().to_string(),
        source,
        ucode,
        language: opts.language.clone(),
    })
}

fn show_plan(out: &mut dyn Write, s: &Settings, steps: &[Step]) -> std::io::Result<()> {
    writeln!(out, "\n{}", t!("installer-plan-title", distro = s.flavor.label(), disk = s.disk.describe()))?;
    writeln!(out, "  {}", t!("installer-plan-contents", contents = s.disk.describe_contents()))?;
    writeln!(out, "  {}", t!("installer-plan-partitions", esp = s.esp(), root = s.root()))?;
    if s.sudo {
        writeln!(out, "  {}", t!("installer-plan-user-sudo", user = s.user.as_str()))?;
    } else {
        writeln!(out, "  {}", t!("installer-plan-user-no-sudo", user = s.user.as_str()))?;
    }
    let terminal = if s.prompt == Prompt::Starship {
        t!("installer-plan-terminal-starship", terminal = s.terminal.as_str(), shell = s.shell.name())
    } else {
        t!("installer-plan-terminal-foo-prompt", terminal = s.terminal.as_str(), shell = s.shell.name())
    };
    writeln!(out, "  {terminal}")?;
    if !s.agents.is_empty() {
        let names: Vec<&str> = s.agents.iter().filter_map(|a| shells::agent(a)).map(|a| a.label).collect();
        let agents = if shells::engram_slugs(&s.agents).is_empty() {
            t!("installer-plan-agents", agents = names.join(", "))
        } else {
            t!("installer-plan-agents-engram", agents = names.join(", "))
        };
        writeln!(out, "  {agents}")?;
    }
    if s.sddm {
        writeln!(out, "  {}", t!("installer-plan-sddm"))?;
    }
    if s.minimal || !s.apps.is_empty() {
        let (count, apps) = (s.apps.len(), s.apps.join(" "));
        let line = if s.minimal {
            t!("installer-plan-apps-minimal", count = count, apps = apps)
        } else {
            t!("installer-plan-apps-recommended", count = count, apps = apps)
        };
        writeln!(out, "  {line}")?;
    }
    if let Some(language) = &s.language {
        let name = foo_i18n::Localizer::new(language).format("language-name", &[]);
        writeln!(out, "  {}", t!("installer-plan-language", language = name))?;
    }
    let (hostname, locale, keymap, timezone) = (&s.hostname, &s.locale, &s.keymap, &s.timezone);
    let machine = t!(
        "installer-plan-machine",
        hostname = hostname,
        locale = locale,
        keymap = keymap,
        timezone = timezone
    );
    writeln!(out, "  {machine}")?;
    let desktop = match s.compositor {
        Compositor::Niri => t!("installer-plan-desktop-niri"),
        Compositor::Hyprland => t!("installer-plan-desktop-hyprland"),
        Compositor::None => t!("installer-plan-desktop-none"),
    };
    writeln!(out, "  {desktop}")?;
    writeln!(out, "\n{}", t!("installer-plan-steps"))?;
    for (n, step) in steps.iter().enumerate() {
        match step {
            Step::Run { title, cmd, .. } => {
                writeln!(out, "  {:>2}. {title}\n        {}", n + 1, cmd.display())?
            }
            other => writeln!(out, "  {:>2}. {}", n + 1, other.title())?,
        }
    }
    Ok(())
}

/// Que se pueda instalar acá: live ISO, UEFI, root y las herramientas. Se mira antes de abrir el
/// asistente, para no hacer contestar todo y recién después negarse.
pub fn preflight(opts: &Options, env: &Env) -> Result<(), Error> {
    if !opts.no_live_check && !env.live_marker.exists() {
        return Err(Error::Refused(t!("installer-not-live")));
    }
    if !env.efi_dir.exists() {
        return Err(Error::Refused(t!("installer-not-uefi")));
    }
    if env.uid != 0 && !opts.dry_run {
        return Err(Error::Refused(t!("installer-needs-root")));
    }
    for tool in [
        "lsblk",
        "sgdisk",
        "wipefs",
        "partprobe",
        "udevadm",
        "mkfs.fat",
        "mkfs.ext4",
        "mount",
        "umount",
        "pacstrap",
        "genfstab",
        "arch-chroot",
        "blkid",
        "sync",
    ] {
        if !in_path(&env.path, tool) {
            return Err(Error::Refused(if tool == "sgdisk" {
                t!("installer-missing-tool-sgdisk")
            } else {
                t!("installer-missing-tool", tool = tool)
            }));
        }
    }

    Ok(())
}

/// Instala el sistema.
pub fn run_install(
    opts: &Options,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
) -> Result<(), Error> {
    // 1. Que se pueda: live ISO, UEFI, root y las herramientas.
    preflight(opts, env)?;

    // 2. Reunir y validar todo antes de tocar nada.
    let settings = collect(opts, env, runner, out, input)?;
    let steps = plan(&settings, env);
    show_plan(out, &settings, &steps).map_err(io)?;
    if opts.dry_run {
        writeln!(out, "\n{}", t!("installer-dry-run-done")).map_err(io)?;
        return Ok(());
    }

    // 3. Confirmar: se escribe la ruta del disco (con --yes --disk ya se dijo cuál).
    writeln!(
        out,
        "\n{}\n{}\n    {}\n{}",
        "=".repeat(64),
        t!("installer-wipe-warning", disk = settings.disk.path.as_str()),
        settings.disk.describe_contents(),
        "=".repeat(64)
    )
    .map_err(io)?;
    if !(opts.yes && opts.disk.is_some()) {
        write!(out, "{} ", t!("installer-confirm-path", path = settings.disk.path.as_str())).map_err(io)?;
        out.flush().map_err(io)?;
        if read_line(input)?.trim() != settings.disk.path {
            return Err(Error::Declined);
        }
    }
    // Justo antes de empezar: el disco tiene que seguir siendo el mismo y seguir libre.
    let devs = device::list(runner).map_err(Error::Refused)?;
    let again = device::check_install_disk(&devs, &settings.disk.path, MIN_DISK).map_err(Error::Refused)?;
    if again.size != settings.disk.size {
        return Err(Error::Refused(t!("installer-disk-changed")));
    }

    // 4. Hacerlo.
    fs::create_dir_all(&env.mnt).map_err(io)?;
    execute(&steps, &settings, env, runner, out)?;
    let user = settings.user.as_str();
    writeln!(
        out,
        "\n{}\n\n{}",
        t!("installer-install-done", distro = settings.flavor.label(), disk = settings.disk.path.as_str()),
        if settings.compositor == Compositor::Niri {
            t!("installer-install-reboot-niri", user = user)
        } else {
            t!("installer-install-reboot", user = user)
        }
    )
    .map_err(io)?;
    if !settings.sudo {
        writeln!(out, "{}", t!("installer-install-no-sudo")).map_err(io)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn temp(name: &str) -> PathBuf {
        // Las pruebas miran los textos en español (es global al proceso: acá solo se fija `es`).
        foo_i18n::set_language("es");
        let dir = std::env::temp_dir().join(format!("fooos-install-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn what_is_typed_is_validated_strictly() {
        for ok in ["foo", "mi-pc", "a1", "x"] {
            assert!(valid_hostname(ok), "{ok}");
        }
        for bad in ["", "-a", "a-", "MiPC", "a b", "a_b", "a.b", &"x".repeat(33), "ñandú"] {
            assert!(!valid_hostname(bad), "{bad}");
        }
        for ok in ["ana", "_x", "ana-2", "a_b"] {
            assert!(valid_username(ok), "{ok}");
        }
        for bad in
            ["", "Ana", "1ana", "-ana", "root", "nobody", "a b", "a;b", "a$(x)", "a/b", &"x".repeat(33)]
        {
            assert!(!valid_username(bad), "{bad}");
        }
        assert!(valid_password("clave con espacios y ñ"));
        for bad in ["", "a\nb", "a\tb", "a\0b", &"x".repeat(257)] {
            assert!(!valid_password(bad), "{bad:?}");
        }
        assert_eq!(normalize_locale("es_AR").as_deref(), Some("es_AR.UTF-8"));
        assert_eq!(normalize_locale("en_US.UTF-8").as_deref(), Some("en_US.UTF-8"));
        assert_eq!(normalize_locale("de_DE.utf8").as_deref(), Some("de_DE.UTF-8"));
        for bad in ["", "es", "ES_ar", "es_AR.ISO-8859-1", "es-AR", "e_AR", "es_ARG", "es_AR; rm"] {
            assert_eq!(normalize_locale(bad), None, "{bad}");
        }
        for ok in ["us", "es", "la-latin1", "de-latin1-nodeadkeys", "uk"] {
            assert!(valid_keymap(ok), "{ok}");
        }
        for bad in ["", "us layout", "us;ls", &"x".repeat(33)] {
            assert!(!valid_keymap(bad), "{bad}");
        }
    }

    #[test]
    fn a_timezone_has_to_exist_and_cannot_escape_the_folder() {
        let zoneinfo = temp("zones");
        fs::create_dir_all(zoneinfo.join("America/Argentina")).unwrap();
        fs::write(zoneinfo.join("America/Argentina/Buenos_Aires"), "x").unwrap();
        fs::write(zoneinfo.join("UTC"), "x").unwrap();
        fs::write(zoneinfo.parent().unwrap().join("fuera"), "x").unwrap();
        assert!(valid_timezone("America/Argentina/Buenos_Aires", &zoneinfo));
        assert!(valid_timezone("UTC", &zoneinfo));
        for bad in [
            "",
            "Nada/Existe",
            "/UTC",
            "../fuera",
            "America/../UTC",
            "America//Argentina",
            "UTC ",
            "America/Argentina",
        ] {
            assert!(!valid_timezone(bad, &zoneinfo), "{bad}");
        }
    }

    #[test]
    fn the_microcode_follows_the_cpu_vendor() {
        assert_eq!(ucode_for("processor\t: 0\nvendor_id\t: GenuineIntel\n"), Some("intel-ucode"));
        assert_eq!(ucode_for("vendor_id\t: AuthenticAMD\n"), Some("amd-ucode"));
        assert_eq!(ucode_for("vendor_id\t: Otro\n"), None);
        assert_eq!(ucode_for("model name : ARM\n"), None);
    }

    #[test]
    fn the_weather_city_comes_from_the_timezone() {
        assert_eq!(timezone_city("America/Argentina/Buenos_Aires").as_deref(), Some("Buenos Aires"));
        assert_eq!(timezone_city("Europe/Madrid").as_deref(), Some("Madrid"));
        assert_eq!(timezone_city("America/New_York").as_deref(), Some("New York"));
        assert_eq!(timezone_city("UTC"), None);
    }

    #[test]
    fn locales_are_uncommented_or_added_without_touching_the_rest() {
        let gen = "# comentario\n#en_US.UTF-8 UTF-8\n#es_AR.UTF-8 UTF-8\n#es_ES.UTF-8 UTF-8\nya_activo.UTF-8 UTF-8\n";
        let out = enable_locales(gen, &["en_US.UTF-8".into(), "es_AR.UTF-8".into()]);
        assert!(out.contains("\nen_US.UTF-8 UTF-8\n") && out.contains("\nes_AR.UTF-8 UTF-8\n"));
        assert!(
            out.contains("#es_ES.UTF-8 UTF-8")
                && out.contains("# comentario")
                && out.contains("ya_activo.UTF-8 UTF-8")
        );
        // Idempotente, y agrega el que no estaba.
        assert_eq!(enable_locales(&out, &["en_US.UTF-8".into(), "es_AR.UTF-8".into()]), out);
        assert!(enable_locales("", &["fr_FR.UTF-8".into()]).contains("fr_FR.UTF-8 UTF-8"));
    }

    const NIRI_DEFAULT: &str = r#"input {
    keyboard { xkb { } }
}
binds {
    Mod+Shift+Slash { show-hotkey-overlay; }
    Mod+T hotkey-overlay-title="Open a Terminal: alacritty" { spawn "alacritty"; }
    Mod+D hotkey-overlay-title="Run an Application: fuzzel" { spawn "fuzzel"; }
    XF86AudioRaiseVolume allow-when-locked=true { spawn-sh "wpctl set-volume @DEFAULT_AUDIO_SINK@ 0.1+"; }
    XF86AudioMute        allow-when-locked=true { spawn-sh "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"; }
    Mod+Q repeat=false { close-window; }
    Mod+W {
        spawn "otra-cosa";
    }
}
"#;

    const FOO_BINDS: &str = r#"// foo: atajos
binds {
    Mod+D { spawn "foo" "launcher" "toggle"; }
    Mod+W { spawn "foo" "wallpaper" "picker"; }
    XF86AudioRaiseVolume  allow-when-locked=true { spawn "foo" "volume" "up" "5"; }
    XF86AudioMute         allow-when-locked=true { spawn "foo" "volume" "toggle-mute"; }
}
"#;

    /// Los tres archivos de foo como los deja el paquete en las pruebas (los atajos, `FOO_BINDS`).
    fn foo_file(name: &str) -> &'static str {
        if name == "foo-binds.kdl" {
            FOO_BINDS
        } else {
            "// foo\n"
        }
    }

    #[test]
    fn niri_keeps_its_config_minus_the_binds_foo_redefines_and_includes_foo() {
        let merged = niri::merge(NIRI_DEFAULT, FOO_BINDS, Some("/home/ana/.config/foo/export/niri.kdl"));
        assert_eq!(merged.dropped, ["Mod+D", "XF86AudioRaiseVolume", "XF86AudioMute", "Mod+W"]);
        let active: Vec<&str> = merged.text.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        assert!(!active
            .iter()
            .any(|l| l.contains("fuzzel") || l.contains("wpctl") || l.contains("otra-cosa")));
        // Lo demás queda, también la terminal de niri (Mod+T, que no choca con estos atajos).
        assert!(
            merged.text.contains("    Mod+T hotkey-overlay-title")
                && merged.text.contains("Mod+Q repeat=false")
                && merged.text.contains("show-hotkey-overlay")
        );
        assert!(merged.text.contains("keyboard { xkb { } }"));
        assert!(
            merged.text.ends_with("include \"foo-layout.kdl\"\ninclude \"foo-rules.kdl\"\ninclude \"foo-binds.kdl\"\ninclude \"/home/ana/.config/foo/export/niri.kdl\"\n"),
            "los colores van al final: {}",
            merged.text
        );
    }

    /// `foo-binds.kdl` de verdad (el que se instala) contra la configuración por defecto de niri de verdad
    /// (si está en esta máquina): después de mezclarlos no puede quedar ninguna tecla repetida, o niri no
    /// arranca. Si `niri` está instalado, además valida el resultado (en una carpeta temporal, con los tres
    /// archivos del repositorio y un archivo de colores).
    #[test]
    fn the_real_bindings_do_not_repeat_a_key_of_the_real_niri_default_config() {
        let Ok(default) = fs::read_to_string("/usr/share/doc/niri/default-config.kdl") else { return };
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compositors/niri");
        let binds = fs::read_to_string(repo.join("foo-binds.kdl")).unwrap();
        let dir = std::env::temp_dir().join(format!("fooos-niri-real-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let export = dir.join("export-niri.kdl");
        // Como lo escribe `foo theme export` (crates/foo-config/src/export.rs).
        let theme = "layout {\n    gaps 8\n    border {\n        off\n    }\n    focus-ring {\n        on\n        width 1\n        active-color \"#D0BCFF\"\n        inactive-color \"#00000000\"\n    }\n}\n\nwindow-rule {\n    geometry-corner-radius 12\n    clip-to-geometry true\n}\n";
        fs::write(&export, theme).unwrap();
        let merged = niri::merge(&default, &binds, Some(&export.display().to_string()));
        let ours = niri::keys(&binds);
        let kept = niri::keys(&merged.text);
        let repeated: Vec<&String> = ours.iter().filter(|k| kept.contains(*k)).collect();
        assert!(repeated.is_empty(), "teclas repetidas: {repeated:?}");
        // Las de foo que niri trae por defecto se comentaron (Mod+Q, Mod+T, Mod+C...).
        for key in ["Mod+Q", "Mod+T", "Mod+F", "Mod+R", "Mod+C", "Mod+V"] {
            assert!(
                merged.dropped.iter().any(|d| d == key) || !default.contains(&format!("    {key} ")),
                "{key} {:?}",
                merged.dropped
            );
        }
        for file in niri::FILES {
            fs::copy(repo.join(file), dir.join(file)).unwrap();
        }
        fs::write(dir.join("config.kdl"), &merged.text).unwrap();
        let validate =
            std::process::Command::new("niri").arg("validate").arg("-c").arg(dir.join("config.kdl")).output();
        if let Ok(result) = validate {
            let text = String::from_utf8_lossy(&result.stdout).into_owned()
                + &String::from_utf8_lossy(&result.stderr);
            assert!(result.status.success(), "niri validate: {text}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    fn settings(disk: &str) -> Settings {
        foo_i18n::set_language("es");
        Settings {
            flavor: Flavor::Arch,
            disk: Target {
                path: disk.into(),
                size: 40 * GIB,
                model: "Disco".into(),
                transport: "virtio".into(),
                removable: false,
                contents: vec!["ntfs «Windows»".into()],
            },
            hostname: "mi-pc".into(),
            user: "ana".into(),
            password: "clave-super-secreta".into(),
            sudo: true,
            root_password: Secret::default(),
            terminal: "alacritty".into(),
            minimal: false,
            apps: Vec::new(),
            sddm: false,
            shell: Shell::Bash,
            prompt: Prompt::Foo,
            agents: Vec::new(),
            timezone: "UTC".into(),
            locale: "es_AR.UTF-8".into(),
            keymap: "la-latin1".into(),
            compositor: Compositor::Niri,
            kernel_params: String::new(),
            source: PathBuf::from("/foo"),
            ucode: Some("amd-ucode"),
            language: None,
        }
    }

    #[test]
    fn the_boot_entry_names_the_kernel_the_microcode_the_root_and_extra_params() {
        let mut s = settings("/dev/vdb");
        let entry = boot_entry(&s, "1234abcd-0000-1111-2222-333344445555");
        assert_eq!(
            entry,
            "title   Arch Linux\nlinux   /vmlinuz-linux\ninitrd  /amd-ucode.img\ninitrd  /initramfs-linux.img\noptions root=UUID=1234abcd-0000-1111-2222-333344445555 rw\n"
        );
        s.ucode = None;
        s.kernel_params = "  console=ttyS0 quiet ".into();
        let entry = boot_entry(&s, "u");
        assert!(
            !entry.contains("ucode") && entry.contains("options root=UUID=u rw console=ttyS0 quiet\n"),
            "{entry}"
        );
        s.flavor = Flavor::CachyOs;
        let entry = boot_entry(&s, "u");
        assert!(
            entry.contains("title   CachyOS")
                && entry.contains("/vmlinuz-linux-cachyos")
                && entry.contains("/initramfs-linux-cachyos.img")
        );
    }

    #[test]
    fn the_plan_goes_from_the_disk_to_the_cleanup_in_a_safe_order_and_never_shows_the_password() {
        let s = settings("/dev/nvme0n1");
        let env = test_env("plan");
        let steps = plan(&s, &env);
        let titles: Vec<String> = steps.iter().map(Step::title).collect();
        let at = |needle: &str| {
            titles
                .iter()
                .position(|t| t.contains(needle))
                .unwrap_or_else(|| panic!("falta «{needle}»: {titles:#?}"))
        };
        let order = [
            "Borrar las firmas",
            "Borrar la tabla",
            "Crear las particiones",
            "Avisarle al kernel",
            "Formatear la partición de arranque",
            "Formatear la raíz",
            "Montar la raíz",
            "Montar la partición de arranque",
            "pacstrap",
            "fstab",
            "Zona horaria",
            "Activar los idiomas",
            "Instalar systemd-boot",
            "entrada de arranque",
            "Generar la imagen inicial",
            "Crear el usuario",
            "Contraseña del usuario",
            "Bloquear la cuenta de root",
            "sin contraseña mientras",
            "Copiar el código de foo",
            "fooos setup",
            "para todos los usuarios",
            "foo theme export",
            "Configurar niri",
            "arranque al entrar",
            "Borrar lo temporal",
            "Desmontar todo",
        ];
        let positions: Vec<usize> = order.iter().map(|o| at(o)).collect();
        assert!(positions.windows(2).all(|w| w[0] < w[1]), "{order:?} -> {positions:?}");
        assert_eq!(titles.last().unwrap(), "Desmontar todo");
        // Un NVMe lleva `p` antes del número de partición.
        let shown: Vec<String> = steps
            .iter()
            .filter_map(|s| if let Step::Run { cmd, .. } = s { Some(cmd.display()) } else { None })
            .collect();
        assert!(shown.iter().any(|c| c.starts_with("mkfs.fat -F 32 -n EFI /dev/nvme0n1p1")), "{shown:#?}");
        assert!(shown.iter().any(|c| c.starts_with("mkfs.ext4 -F -q -L linux /dev/nvme0n1p2")));
        assert!(shown.iter().any(|c| c
            .contains("sgdisk -n 1:0:+1GiB -t 1:ef00 -c 1:EFI -n 2:0:0 -t 2:8304 -c 2:Linux /dev/nvme0n1")));
        let pacstrap = shown.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(pacstrap.contains("-K") && pacstrap.contains(" base linux linux-firmware sudo networkmanager base-devel git nano dosfstools xdg-utils alacritty amd-ucode"), "{pacstrap}");
        // La contraseña nunca aparece: ni en los comandos, ni en el plan que se muestra, ni en un Debug.
        let mut shown_plan = Vec::new();
        show_plan(&mut shown_plan, &s, &steps).unwrap();
        let shown_plan = String::from_utf8(shown_plan).unwrap();
        assert!(
            !shown_plan.contains("clave-super-secreta")
                && !format!("{steps:?}").contains("clave-super-secreta")
        );
        assert!(
            shown_plan.contains("hoy tiene:   tiene: ntfs «Windows»")
                && shown_plan.contains("la cuenta de root queda bloqueada"),
            "{shown_plan}"
        );
        // Sin niri no hay configuración de niri ni arranque automático.
        let mut none = s.clone();
        none.compositor = Compositor::None;
        assert!(!plan(&none, &env).iter().any(|s| matches!(s, Step::NiriConfig)));
        let hypr = plan(&Settings { compositor: Compositor::Hyprland, ..s }, &env);
        assert!(!hypr.iter().any(|s| matches!(s, Step::NiriConfig)));
    }

    // ---- la instalación entera, con un ejecutor de mentira y una carpeta que hace de /mnt ----

    struct Fake {
        calls: Vec<String>,
        stdins: Vec<String>,
        lsblk: Vec<String>,
        lsblk_calls: usize,
        /// Los pasos que fallan: por un pedazo del comando.
        fail: Vec<(String, i32)>,
        uuid: String,
        env_mnt: PathBuf,
    }

    impl Fake {
        fn new(env: &Env) -> Fake {
            Fake {
                calls: Vec::new(),
                stdins: Vec::new(),
                lsblk: vec![lsblk_text(40 * GIB, "")],
                lsblk_calls: 0,
                fail: Vec::new(),
                uuid: "5f0c1b7e-1234-4abc-9def-0123456789ab".into(),
                env_mnt: env.mnt.clone(),
            }
        }
        fn ran(&self, needle: &str) -> bool {
            self.calls.iter().any(|c| c.contains(needle))
        }
        fn at(&self, needle: &str) -> usize {
            self.calls
                .iter()
                .position(|c| c.contains(needle))
                .unwrap_or_else(|| panic!("no corrió {needle}: {:#?}", self.calls))
        }
    }

    impl Runner for Fake {
        fn status(&mut self, cmd: &Cmd) -> std::io::Result<i32> {
            let shown = cmd.display();
            self.calls.push(shown.clone());
            if let Some(text) = &cmd.stdin {
                self.stdins.push(text.clone());
            }
            // Lo que haría el sistema de verdad: `pacstrap` deja el árbol del sistema nuevo y `niri` su configuración.
            if cmd.program == "pacstrap" {
                let m = &self.env_mnt;
                fs::create_dir_all(m.join("etc/sudoers.d")).unwrap();
                fs::create_dir_all(m.join("boot")).unwrap();
                fs::write(m.join("etc/locale.gen"), "#en_US.UTF-8 UTF-8\n#es_AR.UTF-8 UTF-8\n").unwrap();
                fs::create_dir_all(m.join("home/ana")).unwrap();
                fs::write(m.join("home/ana/.bash_profile"), "[[ -f ~/.bashrc ]] && . ~/.bashrc\n").unwrap();
                fs::create_dir_all(m.join("usr/share/doc/niri")).unwrap();
                fs::write(m.join("usr/share/doc/niri/default-config.kdl"), NIRI_DEFAULT).unwrap();
                fs::create_dir_all(m.join("usr/share/foo/compositors/niri")).unwrap();
                for file in niri::FILES {
                    fs::write(m.join("usr/share/foo/compositors/niri").join(file), foo_file(file)).unwrap();
                }
            }
            Ok(self.fail.iter().find(|(p, _)| shown.contains(p.as_str())).map_or(0, |(_, c)| *c))
        }
        fn output(&mut self, cmd: &Cmd) -> std::io::Result<(i32, String)> {
            self.calls.push(cmd.display());
            Ok(match cmd.program.as_str() {
                "lsblk" => {
                    let n = self.lsblk_calls.min(self.lsblk.len() - 1);
                    self.lsblk_calls += 1;
                    (0, self.lsblk[n].clone())
                }
                "genfstab" => (0, "# /dev/vdb2\nUUID=aaaa-bbbb\t/\text4\trw,relatime\t0 1\n".into()),
                "blkid" => (0, format!("{}\n", self.uuid)),
                other => panic!("comando inesperado: {other}"),
            })
        }
    }

    fn lsblk_text(vdb_size: u64, extra: &str) -> String {
        format!(
            "NAME=\"vda\" PATH=\"/dev/vda\" SIZE=\"107374182400\" TYPE=\"disk\" RM=\"0\" TRAN=\"\" MODEL=\"\" PKNAME=\"\" MOUNTPOINT=\"\" RO=\"0\" FSTYPE=\"\" LABEL=\"\"\n\
             NAME=\"vda1\" PATH=\"/dev/vda1\" SIZE=\"1\" TYPE=\"part\" RM=\"0\" TRAN=\"\" MODEL=\"\" PKNAME=\"vda\" MOUNTPOINT=\"/\" RO=\"0\" FSTYPE=\"ext4\" LABEL=\"\"\n\
             NAME=\"vdb\" PATH=\"/dev/vdb\" SIZE=\"{vdb_size}\" TYPE=\"disk\" RM=\"0\" TRAN=\"\" MODEL=\"Virtual\\x20Disk\" PKNAME=\"\" MOUNTPOINT=\"\" RO=\"0\" FSTYPE=\"\" LABEL=\"\"\n\
             NAME=\"vdb1\" PATH=\"/dev/vdb1\" SIZE=\"1\" TYPE=\"part\" RM=\"0\" TRAN=\"\" MODEL=\"\" PKNAME=\"vdb\" MOUNTPOINT=\"\" RO=\"0\" FSTYPE=\"ntfs\" LABEL=\"Windows\"\n{extra}"
        )
    }

    /// Un live ISO de mentira: UEFI, root, las herramientas y un repositorio de foo a mano.
    fn test_env(name: &str) -> Env {
        let root = temp(name);
        fs::create_dir_all(root.join("bin")).unwrap();
        for tool in [
            "lsblk",
            "sgdisk",
            "wipefs",
            "partprobe",
            "udevadm",
            "mkfs.fat",
            "mkfs.ext4",
            "mount",
            "umount",
            "pacstrap",
            "genfstab",
            "arch-chroot",
            "blkid",
            "sync",
        ] {
            fs::write(root.join("bin").join(tool), "").unwrap();
        }
        fs::create_dir_all(root.join("live")).unwrap();
        fs::create_dir_all(root.join("efi")).unwrap();
        fs::create_dir_all(root.join("zoneinfo")).unwrap();
        fs::write(root.join("zoneinfo/UTC"), "x").unwrap();
        fs::create_dir_all(root.join("zoneinfo/America/Argentina")).unwrap();
        fs::write(root.join("zoneinfo/America/Argentina/Buenos_Aires"), "x").unwrap();
        fs::write(root.join("cpuinfo"), "vendor_id\t: AuthenticAMD\n").unwrap();
        fs::write(root.join("os-release"), "ID=arch\n").unwrap();
        fs::write(root.join("fooos-exe"), "binario de fooos").unwrap();
        // El código de foo: con lo que se copia y lo que no.
        fs::create_dir_all(root.join("foo/packaging/arch")).unwrap();
        fs::write(root.join("foo/packaging/arch/PKGBUILD"), "pkgname=foo-shell\n").unwrap();
        fs::create_dir_all(root.join("foo/crates")).unwrap();
        fs::write(root.join("foo/crates/a.rs"), "x").unwrap();
        fs::create_dir_all(root.join("foo/target/debug")).unwrap();
        fs::write(root.join("foo/target/debug/enorme"), "x").unwrap();
        fs::create_dir_all(root.join("foo/.git")).unwrap();
        fs::write(root.join("foo/.git/HEAD"), "x").unwrap();
        Env {
            path: root.join("bin").display().to_string(),
            uid: 0,
            cwd: root.join("foo"),
            exe: root.join("fooos-exe"),
            mnt: root.join("mnt"),
            live_marker: root.join("live"),
            efi_dir: root.join("efi"),
            cpuinfo: root.join("cpuinfo"),
            zoneinfo: root.join("zoneinfo"),
            os_release: root.join("os-release"),
            host_etc: root.join("host-etc"),
        }
    }

    fn opts() -> Options {
        Options {
            flavor: None,
            disk: Some("/dev/vdb".into()),
            hostname: Some("mi-pc".into()),
            user: Some("ana".into()),
            password_stdin: true,
            no_sudo: false,
            shell: None,
            prompt: None,
            agents: Vec::new(),
            terminal: None,
            minimal: false,
            apps: Vec::new(),
            sddm: false,
            timezone: Some("America/Argentina/Buenos_Aires".into()),
            locale: Some("es_AR".into()),
            keymap: Some("la-latin1".into()),
            compositor: Compositor::Niri,
            kernel_params: String::new(),
            source: None,
            dry_run: false,
            yes: true,
            no_live_check: false,
            language: None,
        }
    }

    fn go(opts: &Options, env: &Env, fake: &mut Fake, stdin: &str) -> (Result<(), Error>, String) {
        foo_i18n::set_language("es");
        let mut out = Vec::new();
        let result = run_install(opts, env, fake, &mut out, &mut Cursor::new(stdin.to_string()));
        (result, String::from_utf8(out).unwrap())
    }

    const PASS: &str = "clave-super-secreta\n";

    #[test]
    fn a_full_install_runs_in_order_writes_the_right_files_and_cleans_up() {
        let env = test_env("full");
        let mut fake = Fake::new(&env);
        let (result, out) = go(&opts(), &env, &mut fake, PASS);
        result.unwrap();
        // El orden de lo que toca el disco.
        let order = [
            "wipefs --all --force /dev/vdb",
            "sgdisk --zap-all /dev/vdb",
            "sgdisk -n 1:0:+1GiB",
            "mkfs.fat",
            "mkfs.ext4",
            "mount /dev/vdb2",
            "mount --mkdir /dev/vdb1",
            "pacstrap -K",
            "genfstab",
            "bootctl install",
            "useradd",
            "chpasswd",
            "fooos setup",
            "umount -R",
        ];
        let at: Vec<usize> = order.iter().map(|n| fake.at(n)).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{order:?} -> {at:?}");
        assert!(fake.calls.last().unwrap().starts_with("umount -R "), "lo último es desmontar");
        // Lo que se le pasa a `fooos setup` adentro, como el usuario.
        let setup = fake
            .calls
            .iter()
            .find(|c| c.contains("fooos setup") || c.contains("/fooos-install/fooos setup"))
            .unwrap();
        assert!(setup.contains("runuser -u ana -- env HOME=/home/ana TMPDIR=/var/tmp /var/tmp/fooos-install/fooos setup --source /var/tmp/fooos-install/foo --compositor niri --yes --skip-units"), "{setup}");
        // La contraseña va por la entrada de chpasswd, nunca en un comando.
        assert_eq!(fake.stdins, ["ana:clave-super-secreta\n"]);
        assert!(fake.calls.iter().all(|c| !c.contains("secreta")) && !out.contains("secreta"));
        // Los archivos del sistema nuevo.
        let read = |p: &str| fs::read_to_string(env.mnt.join(p)).unwrap();
        let mode = |p: &str| fs::metadata(env.mnt.join(p)).unwrap().permissions().mode() & 0o777;
        assert_eq!(read("etc/hostname"), "mi-pc\n");
        assert_eq!(read("etc/locale.conf"), "LANG=es_AR.UTF-8\n");
        assert_eq!(read("etc/vconsole.conf"), "KEYMAP=la-latin1\n");
        assert!(read("etc/hosts").contains("127.0.1.1\tmi-pc.localdomain\tmi-pc"));
        assert!(
            read("etc/locale.gen").contains("\nes_AR.UTF-8 UTF-8\n")
                && read("etc/locale.gen").starts_with("en_US.UTF-8 UTF-8\n")
        );
        assert!(read("etc/fstab").contains("UUID=aaaa-bbbb"));
        let entry = read("boot/loader/entries/arch.conf");
        assert!(
            entry.contains("root=UUID=5f0c1b7e-1234-4abc-9def-0123456789ab rw")
                && entry.contains("initrd  /amd-ucode.img"),
            "{entry}"
        );
        assert!(
            read("boot/loader/loader.conf").contains("default  arch.conf")
                && read("boot/loader/loader.conf").contains("editor   no")
        );
        assert_eq!(read("etc/sudoers.d/10-wheel"), "%wheel ALL=(ALL:ALL) ALL\n");
        assert_eq!(mode("etc/sudoers.d/10-wheel"), 0o440, "sudo exige 0440");
        // Lo temporal se borró: el sudo sin contraseña y el código copiado.
        assert!(
            !env.mnt.join("etc/sudoers.d/99-fooos-install").exists(),
            "el sudo sin contraseña NO puede quedar"
        );
        assert!(!env.mnt.join("var/tmp/fooos-install").exists());
        // Niri: la configuración del usuario, sin los atajos repetidos, y el arranque automático.
        let niri = read("home/ana/.config/niri/config.kdl");
        assert!(
            niri.contains("include \"foo-binds.kdl\"")
                && niri.contains("// foo: Mod+D hotkey-overlay-title")
                && niri.contains("    Mod+T"),
            "{niri}"
        );
        for file in niri::FILES {
            assert_eq!(read(&format!("home/ana/.config/niri/{file}")), foo_file(file), "{file}");
        }
        // El aspecto de las ventanas (borde de 1 px del color del fondo) lo genera `foo theme export` como el
        // usuario, antes de que niri lea una configuración que lo incluye (si no existiera, niri se quejaría).
        assert!(
            niri.trim_end().ends_with("include \"/home/ana/.config/foo/export/niri.kdl\""),
            "va al final, para pisar lo de arriba: {niri}"
        );
        let export = fake.at("foo theme export");
        assert!(export > fake.at("fooos setup") && fake.calls[export].contains("runuser -u ana --"));
        // El arranque de niri va al .bash_profile que ya creó useradd (se conserva lo que tenía) y no se repite.
        let profile = read("home/ana/.bash_profile");
        assert!(
            profile.starts_with("[[ -f ~/.bashrc ]] && . ~/.bashrc\n")
                && profile.contains("exec niri-session"),
            "{profile}"
        );
        assert!(profile.contains("XDG_VTNR:-}\" = \"1\""));
        // La guardia contra el bucle: sin ella, niri-session (que se ejecuta de nuevo como shell de login y
        // lee este archivo) se llamaría a sí mismo para siempre.
        assert!(
            profile.contains("-z \"${FUOS_NIRI:-}\"") && profile.contains("export FUOS_NIRI=1"),
            "{profile}"
        );
        let export = profile.find("export FUOS_NIRI=1").unwrap();
        assert!(export < profile.find("exec niri-session").unwrap(), "la guardia se marca antes de ejecutar");
        assert!(
            out.contains("Listo: Arch Linux está instalado en /dev/vdb")
                && out.contains("«ana»")
                && out.contains("arranca niri"),
            "{out}"
        );
    }

    #[test]
    fn without_sudo_root_keeps_its_own_password_and_the_user_is_not_in_wheel() {
        let env = test_env("nosudo");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.no_sudo = true;
        let (result, out) = go(&o, &env, &mut fake, "clave-usuario\nclave-de-root\n");
        result.unwrap();
        let useradd = fake.calls.iter().find(|c| c.contains("useradd")).unwrap();
        assert!(!useradd.contains("wheel") && useradd.ends_with("useradd -m -s /bin/bash ana"), "{useradd}");
        // Las dos contraseñas van por la entrada de chpasswd, en ese orden, y nunca en un comando.
        assert_eq!(fake.stdins, ["ana:clave-usuario\n", "root:clave-de-root\n"]);
        assert!(fake.calls.iter().all(|c| !c.contains("clave-")) && !out.contains("clave-"));
        // Root no se bloquea y no hay regla de sudo para wheel; la temporal (con el nombre del usuario) se borró.
        assert!(!fake.calls.iter().any(|c| c.contains("passwd -l root")));
        assert!(!env.mnt.join("etc/sudoers.d/10-wheel").exists());
        assert!(!env.mnt.join("etc/sudoers.d/99-fooos-install").exists());
        assert!(out.contains("SIN sudo") && out.contains("entrá como root"), "{out}");
    }

    #[test]
    fn with_sudo_the_default_keeps_root_locked_and_asks_for_one_password() {
        let env = test_env("sudo");
        let mut fake = Fake::new(&env);
        let (result, _) = go(&opts(), &env, &mut fake, PASS);
        result.unwrap();
        // Sin --minimal entra la lista recomendada (con bluez): su servicio también se habilita.
        assert!(fake.calls.iter().any(|c| c.ends_with("systemctl enable bluetooth.service")));
        assert_eq!(fake.stdins.len(), 1);
        assert!(fake.calls.iter().any(|c| c.contains("passwd -l root")));
        // Sin sudo hace falta la segunda contraseña: si falta, se rechaza antes de tocar el disco.
        let env = test_env("sudo-missing");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.no_sudo = true;
        let (result, _) = go(&o, &env, &mut fake, PASS);
        assert!(matches!(result, Err(Error::Refused(_))));
        assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")), "no se tocó el disco");
    }

    #[test]
    fn the_chosen_language_goes_to_foo_and_to_the_inner_setup_and_an_unknown_one_is_refused() {
        let env = test_env("language");
        // Sin idioma elegido no se toca la configuración de foo (queda `auto`).
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        assert!(!fake.calls.iter().any(|c| c.contains("config set language") || c.contains("--lang")));
        // Con uno, se deja en la configuración del usuario y `fooos setup` habla en ese idioma.
        let env = test_env("language-en");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.language = Some("en".into());
        let (result, out) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let set = fake.calls.iter().find(|c| c.contains("config set language")).unwrap();
        assert!(
            set.contains("runuser -u ana --") && set.ends_with("/usr/bin/foo config set language en"),
            "{set}"
        );
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(setup.ends_with("--skip-units --lang en"), "{setup}");
        assert!(out.contains("idioma:      English"), "{out}");
        // Uno que foo no trae no se acepta (antes de tocar nada).
        let env = test_env("language-bad");
        let mut fake = Fake::new(&env);
        o.language = Some("fr".into());
        let (result, _) = go(&o, &env, &mut fake, PASS);
        assert!(matches!(&result, Err(Error::Refused(m)) if m.contains("fr")), "{result:?}");
        assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")), "no se tocó el disco");
    }

    #[test]
    fn the_chosen_terminal_replaces_alacritty_in_the_packages_and_is_the_one_of_mod_return() {
        let env = test_env("terminal");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.terminal = Some("kitty".into());
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(pacstrap.contains(" kitty ") && !pacstrap.contains("alacritty"), "{pacstrap}");
        // Mod+Return abre `foo terminal`, que lee `launcher.terminal`: se deja el elegido, como el usuario.
        let set = fake.calls.iter().find(|c| c.contains("launcher.terminal")).unwrap();
        assert!(
            set.contains("runuser -u ana --") && set.ends_with("foo config set launcher.terminal kitty"),
            "{set}"
        );
        // Una que no se ofrece se rechaza.
        let env = test_env("terminal-bad");
        let mut fake = Fake::new(&env);
        o.terminal = Some("xterm; rm -rf /".into());
        let (result, _) = go(&o, &env, &mut fake, PASS);
        assert!(matches!(result, Err(Error::Refused(_))));
        assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")));
    }

    #[test]
    fn the_weather_is_set_for_the_city_of_the_chosen_timezone() {
        let env = test_env("weather");
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        let set = fake.calls.iter().find(|c| c.contains("weather set-city")).unwrap();
        assert!(
            set.contains("runuser -u ana --")
                && set.contains("foo weather set-city")
                && set.contains("Buenos Aires"),
            "{set}"
        );
        // Con UTC no hay ciudad: no se configura nada.
        let env = test_env("weather-utc");
        let mut o = opts();
        o.timezone = Some("UTC".into());
        let mut fake = Fake::new(&env);
        go(&o, &env, &mut fake, PASS).0.unwrap();
        assert!(!fake.calls.iter().any(|c| c.contains("weather set-city")), "{:?}", fake.calls);
    }

    #[test]
    fn the_chosen_apps_go_to_fooos_setup_and_their_services_are_enabled() {
        let env = test_env("apps");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.minimal = true;
        o.apps = vec!["firefox".into(), "bluez".into(), "neovim".into()];
        let (result, out) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(setup.ends_with("--yes --skip-units --minimal --with firefox,bluez,neovim"), "{setup}");
        assert!(fake.calls.iter().any(|c| c.ends_with("systemctl enable bluetooth.service")));
        assert!(!fake.calls.iter().any(|c| c.contains("cups.service")));
        // Sin gestor de archivos gráfico elegido no se toca xdg-mime.
        assert!(!fake.calls.iter().any(|c| c.contains("xdg-mime")));
        assert!(out.contains("solo lo que foo necesita + firefox bluez neovim"), "{out}");
        // Un nombre que se leería como opción de pacman se rechaza antes de tocar nada.
        let env = test_env("apps-bad");
        let mut fake = Fake::new(&env);
        o.apps = vec!["--overwrite=*".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        assert!(matches!(result, Err(Error::Refused(_))));
        assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")));
    }

    #[test]
    fn the_sddm_choice_is_passed_to_fooos_setup_only_when_asked() {
        let env = test_env("sddm");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.sddm = true;
        go(&o, &env, &mut fake, PASS).0.unwrap();
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(setup.contains(" --sddm"), "{setup}");
        assert!(fake.ran("enable -f sddm.service"), "{:?}", fake.calls);
        assert!(fake.at("enable -f sddm.service") < fake.at("umount -R"));
        assert!(fake.at("fuser -km") < fake.at("umount -R"), "se cierran los procesos antes de desmontar");
        let env = test_env("no-sddm");
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        assert!(!fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap().contains(" --sddm"));
    }

    #[test]
    fn a_github_app_is_downloaded_and_extracted_into_the_new_system() {
        let env = test_env("gh");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.minimal = true;
        o.apps = vec!["firefox".into(), "gh:ilyamiro/Ski".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        // `fooos setup` no lo ve: se baja aparte, desde el live, y se extrae en /mnt.
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(setup.ends_with("--minimal --with firefox"), "{setup}");
        let gh = fake.calls.iter().find(|c| c.contains("api.github.com")).unwrap();
        assert!(gh.contains("sh ilyamiro/Ski ") && gh.ends_with("/mnt"), "{gh}");
        assert!(gh.contains("x86_64-linux") && gh.contains("tar --no-same-owner"), "{gh}");
        // Nombres que no son `OWNER/REPO`, rechazados antes de tocar el disco.
        for bad in ["gh:", "gh:owner", "gh:a/b/c", "gh:-x/y"] {
            let env = test_env("gh-bad");
            let mut fake = Fake::new(&env);
            o.apps = vec![bad.into()];
            let (result, _) = go(&o, &env, &mut fake, PASS);
            assert!(matches!(result, Err(Error::Refused(_))), "{bad}");
            assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")));
        }
    }

    #[test]
    fn an_aur_app_is_built_with_makepkg_as_the_user_after_fooos_setup_and_never_stops_the_install() {
        let env = test_env("aur");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.minimal = true;
        o.apps = vec!["firefox".into(), "aur:zen-browser-bin".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        // `fooos setup` solo recibe lo de pacman.
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(setup.ends_with("--minimal --with firefox") && !setup.contains("zen"), "{setup}");
        // El del AUR va después, como el usuario, con el nombre como argumento aparte (no pegado al script).
        let aur = fake.calls.iter().find(|c| c.contains("makepkg")).unwrap();
        assert!(aur.contains("runuser -u ana --") && aur.ends_with(" sh zen-browser-bin"), "{aur}");
        assert!(fake.at("makepkg") > fake.at("fooos setup"));
        assert!(fake.at("makepkg") < fake.at("umount -R"), "antes de borrar el sudo temporal");
        // Si falla, la instalación sigue.
        let env = test_env("aur-fails");
        let mut fake = Fake::new(&env);
        fake.fail = vec![("makepkg".into(), 1)];
        let (result, out) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        assert!(out.contains("Listo:"), "{out}");
        // Nombres que se leerían como opciones, rechazados antes de tocar el disco.
        for bad in ["aur:", "aur:-S", "aur:a b", "aur:A"] {
            let env = test_env("aur-bad");
            let mut fake = Fake::new(&env);
            o.apps = vec![bad.into()];
            let (result, _) = go(&o, &env, &mut fake, PASS);
            assert!(matches!(result, Err(Error::Refused(_))), "{bad}");
            assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")));
        }
    }

    #[test]
    fn the_chosen_graphical_file_manager_opens_folders_for_mod_r() {
        let env = test_env("fm");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.minimal = true;
        o.apps = vec!["yazi".into(), "nemo".into(), "thunar".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        // El primero gráfico (yazi es de terminal y se salta); como el usuario y sin que falle la instalación.
        let mime = fake.calls.iter().find(|c| c.contains("xdg-mime")).unwrap();
        assert!(
            mime.contains("runuser -u ana --")
                && mime.ends_with("xdg-mime default nemo.desktop inode/directory"),
            "{mime}"
        );
        assert!(fake.at("xdg-mime") > fake.at("fooos setup"), "después de instalar el gestor");
        assert_eq!(file_manager_desktop(&["yazi".into()]), None);
    }

    #[test]
    fn the_default_shell_is_bash_with_oh_my_bash_behind_and_the_foo_prompt() {
        let env = test_env("bash");
        let mut fake = Fake::new(&env);
        let (result, out) = go(&opts(), &env, &mut fake, PASS);
        result.unwrap();
        let useradd = fake.calls.iter().find(|c| c.contains("useradd")).unwrap();
        assert!(useradd.contains("-s /bin/bash"), "{useradd}");
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(
            !pacstrap.contains(" zsh ") && !pacstrap.contains(" fish") && !pacstrap.contains("starship"),
            "{pacstrap}"
        );
        assert!(fake.calls.iter().any(
            |c| c.ends_with("git clone --depth 1 https://github.com/ohmybash/oh-my-bash /opt/oh-my-bash")
        ));
        let rc = fs::read_to_string(env.mnt.join("home/ana/.bashrc")).unwrap();
        assert!(
            rc.contains("OSH_THEME=\"\"") && rc.contains("prompt.bash") && !rc.contains("starship"),
            "{rc}"
        );
        // niri arranca desde el login de bash.
        let profile = fs::read_to_string(env.mnt.join("home/ana/.bash_profile")).unwrap();
        assert!(profile.contains("exec niri-session"), "{profile}");
        assert!(out.contains("shell bash (con oh-my-bash) · prompt de foo"), "{out}");
        // Sin agentes no hay Engram ni skills.
        assert!(!fake.calls.iter().any(|c| c.contains("engram") || c.contains("skills sync")));
    }

    #[test]
    fn zsh_with_starship_gets_its_packages_framework_rc_and_login_file() {
        let env = test_env("zsh");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.shell = Some("zsh".into());
        o.prompt = Some("starship".into());
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(pacstrap.contains(" zsh ") && pacstrap.contains(" starship"), "{pacstrap}");
        let useradd = fake.calls.iter().find(|c| c.contains("useradd")).unwrap();
        assert!(useradd.contains("-s /bin/zsh"), "{useradd}");
        assert!(fake
            .calls
            .iter()
            .any(|c| c.ends_with("git clone --depth 1 https://github.com/ohmyzsh/ohmyzsh /opt/oh-my-zsh")));
        let rc = fs::read_to_string(env.mnt.join("home/ana/.zshrc")).unwrap();
        assert!(
            rc.contains("ZSH_THEME=\"\"") && rc.contains("starship init zsh") && !rc.contains("prompt.zsh"),
            "{rc}"
        );
        assert!(
            !env.mnt.join("home/ana/.bashrc").exists()
                || !fs::read_to_string(env.mnt.join("home/ana/.bashrc")).unwrap().contains("oh-my-bash")
        );
        // zsh lee `.zprofile` al entrar: ahí va el arranque de niri.
        let zprofile = fs::read_to_string(env.mnt.join("home/ana/.zprofile")).unwrap();
        assert!(zprofile.contains("exec niri-session") && zprofile.contains("FUOS_NIRI"), "{zprofile}");
    }

    #[test]
    fn fish_gets_oh_my_fish_for_the_user_its_config_and_a_fish_syntax_niri_start() {
        let env = test_env("fish");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.shell = Some("fish".into());
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let omf = fake.calls.iter().find(|c| c.contains("oh-my-fish/bin/install")).unwrap();
        assert!(
            omf.contains("runuser -u ana --") && omf.ends_with("--offline --noninteractive --yes"),
            "{omf}"
        );
        assert!(fake.at("oh-my-fish/bin/install") > fake.at("git clone"), "primero se baja");
        let cfg = fs::read_to_string(env.mnt.join("home/ana/.config/fish/config.fish")).unwrap();
        assert!(cfg.contains("omf/init.fish") && cfg.contains("prompt.fish"), "{cfg}");
        let login = fs::read_to_string(env.mnt.join("home/ana/.config/fish/conf.d/foo-niri.fish")).unwrap();
        assert!(login.contains("status is-login") && login.contains("exec niri-session"), "{login}");
    }

    #[test]
    fn the_chosen_agents_are_installed_then_engram_and_the_skills_are_configured_for_them() {
        let env = test_env("agents");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.agents = vec!["claude-code".into(), "gemini-cli".into(), "claude-desktop".into()];
        let (result, out) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        // Los de repositorio van a `fooos setup --with`; los que pueden ser del AUR, con pacman-o-AUR; Engram, del AUR.
        let setup = fake.calls.iter().find(|c| c.contains("fooos setup")).unwrap();
        assert!(
            setup.contains("--with") && setup.contains("gemini-cli") && !setup.contains("claude-code"),
            "{setup}"
        );
        let any_claude = fake.calls.iter().find(|c| c.ends_with(" sh claude-code")).unwrap();
        assert!(
            any_claude.contains("pacman -Si") && any_claude.contains("aur.archlinux.org"),
            "{any_claude}"
        );
        assert!(fake.calls.iter().any(|c| c.ends_with(" sh claude-desktop")));
        assert!(fake.calls.iter().any(|c| c.ends_with(" sh engram-bin") && c.contains("makepkg")));
        // Engram: un `engram setup` por agente de terminal (no por el de escritorio), después de instalarlos.
        let engram: Vec<&String> = fake.calls.iter().filter(|c| c.contains("engram setup")).collect();
        assert_eq!(engram.len(), 2, "{engram:?}");
        assert!(
            engram[0].ends_with("engram setup claude-code") && engram[1].ends_with("engram setup gemini-cli")
        );
        assert!(fake.at("engram setup claude-code") > fake.at(" sh engram-bin"));
        assert!(fake.at("engram setup claude-code") > fake.at(" sh claude-code"));
        // Las skills de foo, solo en los agentes de terminal.
        let skills = fake.calls.iter().find(|c| c.contains("skills sync")).unwrap();
        assert!(
            skills.contains("runuser -u ana --")
                && skills.ends_with("foo skills sync --agent claude-code,gemini-cli"),
            "{skills}"
        );
        // El fondo de foo se enciende para el usuario.
        let wallpaper = fake.calls.iter().find(|c| c.contains("wallpaper on")).unwrap();
        assert!(
            wallpaper.contains("runuser -u ana --") && wallpaper.ends_with("/usr/bin/foo wallpaper on"),
            "{wallpaper}"
        );
        // Los foodies: los hooks de Claude Code (no hay plugin de OpenCode porque no se eligió).
        let hooks = fake.calls.iter().find(|c| c.contains("agent install-hooks")).unwrap();
        assert!(
            hooks.contains("runuser -u ana --") && hooks.ends_with("/usr/bin/foo agent install-hooks"),
            "{hooks}"
        );
        assert!(!fake.calls.iter().any(|c| c.contains("foo-agent.js")));
        assert!(fake.at("agent install-hooks") < fake.at("umount -R"));
        // Todo antes de borrar el `sudo` temporal.
        assert!(fake.at("skills sync") < fake.at("umount -R"));
        assert!(out.contains("agentes IA:  Claude Code, Gemini CLI, Claude Desktop + Engram"), "{out}");
    }

    #[test]
    fn opencode_gets_the_foodies_plugin_linked_in_its_plugins_folder() {
        let env = test_env("opencode-plugin");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.agents = vec!["opencode".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        let plugin = fake.calls.iter().find(|c| c.contains("foo-agent.js")).unwrap();
        assert!(
            plugin.contains("runuser -u ana --") && plugin.contains("/usr/share/foo/opencode/foo-agent.js"),
            "{plugin}"
        );
        assert!(!fake.calls.iter().any(|c| c.contains("agent install-hooks")));
    }

    #[test]
    fn desktop_only_agents_get_no_engram_and_no_skills_and_a_failing_agent_step_does_not_stop_the_install() {
        let env = test_env("desktop");
        let mut fake = Fake::new(&env);
        let mut o = opts();
        o.agents = vec!["codex-app".into()];
        let (result, _) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        assert!(fake.calls.iter().any(|c| c.ends_with(" sh codex-app-unofficial")));
        assert!(!fake.calls.iter().any(|c| c.contains("engram") || c.contains("skills sync")));
        // Si falla Engram o el AUR, la instalación sigue (son avisos).
        let env = test_env("agents-fail");
        let mut fake = Fake::new(&env);
        fake.fail = vec![("engram setup".into(), 1), ("makepkg".into(), 1)];
        o.agents = vec!["codex".into()];
        let (result, out) = go(&o, &env, &mut fake, PASS);
        result.unwrap();
        assert!(out.contains("Listo:"), "{out}");
    }

    #[test]
    fn an_unknown_shell_prompt_or_agent_is_refused_before_touching_the_disk() {
        for (shell, prompt, agent) in
            [(Some("tcsh"), None, None), (None, Some("p10k"), None), (None, None, Some("hal9000; rm -rf /"))]
        {
            let env = test_env("bad-shell");
            let mut fake = Fake::new(&env);
            let mut o = opts();
            o.shell = shell.map(String::from);
            o.prompt = prompt.map(String::from);
            o.agents = agent.map(|a| vec![a.to_string()]).unwrap_or_default();
            let (result, _) = go(&o, &env, &mut fake, PASS);
            assert!(matches!(result, Err(Error::Refused(_))), "{shell:?} {prompt:?} {agent:?}");
            assert!(!fake.calls.iter().any(|c| c.starts_with("wipefs")));
        }
    }

    #[test]
    fn a_password_never_shows_in_a_debug() {
        let mut s = settings("/dev/vdb");
        s.root_password = "otra-clave-secreta".into();
        let text = format!("{s:?}");
        assert!(!text.contains("secreta") && text.contains("<oculto>"), "{text}");
    }

    #[test]
    fn the_niri_autostart_is_added_once_to_the_profile_and_keeps_what_was_there() {
        let env = test_env("profile");
        let s = settings("/dev/vdb");
        let mut fake = Fake::new(&env);
        let profile = env.mnt.join("home/ana/.bash_profile");
        fs::create_dir_all(profile.parent().unwrap()).unwrap();
        // Sin archivo previo: se crea. Después, una sola vez.
        exec(&Step::Profile, &s, &env, &mut fake, &mut Vec::new()).unwrap();
        let once = fs::read_to_string(&profile).unwrap();
        assert!(once.contains("exec niri-session"));
        exec(&Step::Profile, &s, &env, &mut fake, &mut Vec::new()).unwrap();
        assert_eq!(fs::read_to_string(&profile).unwrap(), once, "no se repite");
        // Con algo escrito sin salto de línea final: se conserva y se completa.
        fs::write(&profile, "export A=1").unwrap();
        exec(&Step::Profile, &s, &env, &mut fake, &mut Vec::new()).unwrap();
        let text = fs::read_to_string(&profile).unwrap();
        assert!(text.starts_with("export A=1\n") && text.contains("exec niri-session"), "{text}");
    }

    #[test]
    fn foo_and_this_program_are_copied_without_the_build_and_the_history() {
        let env = test_env("copy");
        let mut fake = Fake::new(&env);
        // El programa que copia se queda para mirarlo antes de la limpieza.
        let s = settings("/dev/vdb");
        let mut s = s;
        s.source = env.cwd.clone();
        fs::create_dir_all(&env.mnt).unwrap();
        exec(&Step::CopyFoo, &s, &env, &mut fake, &mut Vec::new()).unwrap();
        let base = env.mnt.join("var/tmp/fooos-install");
        assert!(base.join("foo/packaging/arch/PKGBUILD").is_file() && base.join("foo/crates/a.rs").is_file());
        assert!(!base.join("foo/target").exists() && !base.join("foo/.git").exists());
        assert_eq!(fs::read_to_string(base.join("fooos")).unwrap(), "binario de fooos");
        assert_eq!(fs::metadata(base.join("fooos")).unwrap().permissions().mode() & 0o777, 0o755);
        cleanup(&env);
        assert!(!base.exists());
    }

    #[test]
    fn it_refuses_before_touching_anything_when_the_machine_or_the_disk_is_not_right() {
        let mut fake_env = test_env("refuse");
        // No es un live ISO.
        fs::remove_dir_all(&fake_env.live_marker).unwrap();
        let mut fake = Fake::new(&fake_env);
        let (result, _) = go(&opts(), &fake_env, &mut fake, PASS);
        assert!(
            matches!(&result, Err(Error::Refused(m)) if m.contains("no parece un live ISO")),
            "{result:?}"
        );
        // ... salvo que se diga (para probar).
        let mut o = opts();
        o.no_live_check = true;
        assert!(go(&o, &fake_env, &mut Fake::new(&fake_env), PASS).0.is_ok());
        // Sin UEFI.
        fake_env = test_env("refuse2");
        fs::remove_dir_all(&fake_env.efi_dir).unwrap();
        assert!(
            matches!(go(&opts(), &fake_env, &mut Fake::new(&fake_env), PASS).0, Err(Error::Refused(m)) if m.contains("UEFI"))
        );
        // No es root.
        fake_env = test_env("refuse3");
        fake_env.uid = 1000;
        assert!(
            matches!(go(&opts(), &fake_env, &mut Fake::new(&fake_env), PASS).0, Err(Error::Refused(m)) if m.contains("root"))
        );
        // Falta una herramienta.
        fake_env = test_env("refuse4");
        fs::remove_file(Path::new(&fake_env.path).join("sgdisk")).unwrap();
        assert!(
            matches!(go(&opts(), &fake_env, &mut Fake::new(&fake_env), PASS).0, Err(Error::Refused(m)) if m.contains("sgdisk") && m.contains("gptfdisk"))
        );
        // El disco del sistema, una partición, uno que no existe, uno muy chico.
        let env = test_env("refuse5");
        for (disk, why) in
            [("/dev/vda", "montado en /"), ("/dev/vdb1", "disco entero"), ("/dev/vdz", "no es un disco")]
        {
            let mut o = opts();
            o.disk = Some(disk.into());
            let mut fake = Fake::new(&env);
            let (result, _) = go(&o, &env, &mut fake, PASS);
            assert!(matches!(&result, Err(Error::Refused(m)) if m.contains(why)), "{disk}: {result:?}");
            assert!(
                !fake.ran("wipefs") && !fake.ran("sgdisk") && !fake.ran("mkfs"),
                "{disk}: tocó el disco: {:?}",
                fake.calls
            );
        }
        let mut fake = Fake::new(&env);
        fake.lsblk = vec![lsblk_text(10 * GIB, "")];
        assert!(
            matches!(go(&opts(), &env, &mut fake, PASS).0, Err(Error::Refused(m)) if m.contains("hacen falta al menos"))
        );
        assert!(!fake.ran("wipefs"));
        // Un disco con una partición montada en otro lado (un pendrive de datos): también.
        let mut fake = Fake::new(&env);
        fake.lsblk = vec![lsblk_text(40 * GIB, "NAME=\"vdb2\" PATH=\"/dev/vdb2\" SIZE=\"1\" TYPE=\"part\" RM=\"0\" TRAN=\"\" MODEL=\"\" PKNAME=\"vdb\" MOUNTPOINT=\"/mnt/datos\" RO=\"0\" FSTYPE=\"ext4\" LABEL=\"\"\n")];
        assert!(
            matches!(go(&opts(), &env, &mut fake, PASS).0, Err(Error::Refused(m)) if m.contains("/mnt/datos"))
        );
        assert!(!fake.ran("wipefs"));
    }

    #[test]
    fn bad_names_and_missing_unattended_answers_are_refused_before_touching_the_disk() {
        let env = test_env("bad");
        type Change = Box<dyn Fn(&mut Options)>;
        let cases: Vec<(Change, &str)> = vec![
            (Box::new(|o| o.user = Some("root".into())), "usuario"),
            (Box::new(|o| o.user = Some("Ana María".into())), "usuario"),
            (Box::new(|o| o.hostname = Some("Mi PC".into())), "nombre de máquina"),
            (Box::new(|o| o.timezone = Some("../etc".into())), "zona horaria"),
            (Box::new(|o| o.locale = Some("español".into())), "idioma"),
            (Box::new(|o| o.keymap = Some("us; reboot".into())), "teclado"),
            (Box::new(|o| o.kernel_params = "a\nb".into()), "kernel-params"),
            (Box::new(|o| o.user = None), "hace falta --user"),
            (Box::new(|o| o.disk = None), "nunca elige solo"),
            (Box::new(|o| o.password_stdin = false), "--password-stdin"),
            (Box::new(|o| o.source = Some("/tmp".into())), "PKGBUILD"),
        ];
        for (change, expected) in cases {
            let mut o = opts();
            change(&mut o);
            let mut fake = Fake::new(&env);
            let (result, _) = go(&o, &env, &mut fake, PASS);
            assert!(
                matches!(&result, Err(Error::Refused(m)) if m.contains(expected)),
                "{expected}: {result:?}"
            );
            assert!(!fake.ran("wipefs") && !fake.ran("sgdisk"), "{expected}");
        }
        // Una contraseña vacía por la entrada.
        let mut fake = Fake::new(&env);
        assert!(
            matches!(go(&opts(), &env, &mut fake, "\n").0, Err(Error::Refused(m)) if m.contains("contraseña"))
        );
        assert!(!fake.ran("wipefs"));
    }

    #[test]
    fn without_yes_everything_is_asked_and_the_disk_path_must_be_typed() {
        let env = test_env("ask");
        let mut o = opts();
        o.yes = false;
        o.password_stdin = false;
        o.disk = None;
        o.hostname = None;
        o.user = None;
        o.timezone = None;
        o.locale = None;
        o.keymap = None;
        // Disco 1 (el único libre; el del sistema no se ofrece), nombre por defecto, usuario inválido y luego bueno,
        // zona y idioma por defecto, teclado, contraseña que no coincide y luego buena, y la ruta del disco.
        let input = "1\n\nROOT\nana\n\n\n\nuno\ndos\nclave1\nclave1\n/dev/vdb\n";
        let mut fake = Fake::new(&env);
        let (result, out) = go(&o, &env, &mut fake, input);
        result.unwrap();
        assert!(
            out.contains("1) /dev/vdb") && !out.contains("/dev/vda  "),
            "el disco del sistema no se ofrece: {out}"
        );
        assert!(out.contains("tiene: ntfs «Windows»"), "se muestra qué tiene: {out}");
        assert!(out.contains("no es válido, probá de nuevo") && out.contains("no coinciden"), "{out}");
        assert_eq!(fake.stdins, ["ana:clave1\n"]);
        assert!(
            fake.calls.iter().any(|c| c == "stty -echo") && fake.calls.iter().any(|c| c == "stty echo"),
            "la contraseña se pide sin eco"
        );
        assert_eq!(fs::read_to_string(env.mnt.join("etc/hostname")).unwrap(), "foo\n");
        // Escribir mal la ruta: no se toca nada.
        let env = test_env("ask2");
        for typed in ["/dev/vda", "vdb", "", "si"] {
            let mut fake = Fake::new(&env);
            let input = format!("1\n\nana\n\n\n\nclave1\nclave1\n{typed}\n");
            let (result, _) = go(&o, &env, &mut fake, &input);
            assert!(matches!(result, Err(Error::Declined)), "{typed:?}");
            assert!(!fake.ran("wipefs") && !fake.ran("sgdisk"), "{typed:?}: {:?}", fake.calls);
        }
        // Una entrada que se cierra a la mitad.
        let mut fake = Fake::new(&env);
        assert!(matches!(go(&o, &env, &mut fake, "1\n").0, Err(Error::Refused(_))));
        assert!(!fake.ran("wipefs"));
    }

    #[test]
    fn a_dry_run_shows_the_plan_and_changes_nothing_not_even_asking_for_the_password() {
        let env = test_env("dry");
        let mut o = opts();
        o.dry_run = true;
        o.password_stdin = false;
        o.yes = true;
        let mut fake = Fake::new(&env);
        let (result, out) = go(&o, &env, &mut fake, "");
        result.unwrap();
        assert!(
            out.contains("simulación")
                && out.contains("sgdisk --zap-all /dev/vdb")
                && out.contains("pacstrap"),
            "{out}"
        );
        assert!(fake.calls.iter().all(|c| c.starts_with("lsblk")), "{:?}", fake.calls);
        assert!(!env.mnt.exists(), "no creó nada");
        // Tampoco hace falta ser root para mirar.
        let mut env = test_env("dry2");
        env.uid = 1000;
        assert!(go(&o, &env, &mut Fake::new(&env), "").0.is_ok());
    }

    #[test]
    fn a_failure_in_the_middle_cleans_up_and_unmounts_and_says_which_step() {
        let env = test_env("failure");
        let mut fake = Fake::new(&env);
        fake.fail = vec![("fooos setup".into(), 1)];
        let (result, _) = go(&opts(), &env, &mut fake, PASS);
        assert!(
            matches!(&result, Err(Error::Failed { step, code: 1 }) if step.contains("fooos setup")),
            "{result:?}"
        );
        // El permiso de sudo sin contraseña ya estaba escrito: se borró igual. Y se soltó el montaje.
        assert!(
            !env.mnt.join("etc/sudoers.d/99-fooos-install").exists(),
            "el sudo sin contraseña NO puede quedar"
        );
        assert!(!env.mnt.join("var/tmp/fooos-install").exists());
        assert!(fake.calls.last().unwrap().starts_with("umount -R "), "{:?}", fake.calls.last());
        assert!(!fake.ran("bootctl") || fake.at("bootctl") < fake.at("fooos setup"));
        // Falla el formateo: no sigue con el sistema.
        let mut fake = Fake::new(&env);
        fake.fail = vec![("mkfs.ext4".into(), 1)];
        assert!(go(&opts(), &env, &mut fake, PASS).0.is_err());
        assert!(!fake.ran("pacstrap") && !fake.ran("useradd"), "{:?}", fake.calls);
        // Un UUID ilegible no escribe una entrada de arranque rota.
        let env = test_env("failure-uuid");
        let mut fake = Fake::new(&env);
        fake.uuid = "no-es-un-uuid".into();
        let (result, _) = go(&opts(), &env, &mut fake, PASS);
        assert!(matches!(&result, Err(Error::Io(m)) if m.contains("UUID")), "{result:?}");
        assert!(!env.mnt.join("boot/loader/entries/arch.conf").exists());
        // `hwclock` puede fallar (en una máquina virtual): solo avisa.
        let mut fake = Fake::new(&env);
        fake.fail = vec![("hwclock".into(), 1)];
        let (result, out) = go(&opts(), &env, &mut fake, PASS);
        result.unwrap();
        assert!(out.contains("aviso") && out.contains("hwclock"), "{out}");
    }

    #[test]
    fn cachyos_gets_its_keyring_its_repositories_and_trusts_their_keys() {
        let env = test_env("cachyos");
        fs::write(&env.os_release, "ID=cachyos\nID_LIKE=arch\n").unwrap();
        fs::create_dir_all(env.host_etc.join("pacman.d")).unwrap();
        fs::write(
            env.host_etc.join("pacman.conf"),
            "[options]\n[cachyos]\nInclude = /etc/pacman.d/cachyos-mirrorlist\n[core]\n",
        )
        .unwrap();
        fs::write(
            env.host_etc.join("pacman.d/cachyos-mirrorlist"),
            "Server = https://cdn77.cachyos.org/repo/$arch/$repo\n",
        )
        .unwrap();
        fs::write(env.host_etc.join("pacman.d/cachyos-v3-mirrorlist"), "Server = v3\n").unwrap();
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(
            pacstrap.contains("linux-cachyos") && pacstrap.contains("cachyos-keyring cachyos-mirrorlist"),
            "{pacstrap}"
        );
        // Se confía en las claves de los dos, y después de instalar los paquetes, antes de la configuración.
        let order = ["pacstrap", "pacman-key --populate archlinux cachyos", "genfstab", "bootctl install"];
        let at: Vec<usize> = order.iter().map(|n| fake.at(n)).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{order:?} -> {at:?}");
        // Los repositorios llegaron al sistema nuevo (los que había; el v4 no estaba y no pasa nada).
        let read = |p: &str| fs::read_to_string(env.mnt.join(p)).unwrap();
        assert!(read("etc/pacman.conf").contains("[cachyos]"));
        assert!(read("etc/pacman.d/cachyos-mirrorlist").contains("cdn77"));
        assert_eq!(read("etc/pacman.d/cachyos-v3-mirrorlist"), "Server = v3\n");
        assert!(!env.mnt.join("etc/pacman.d/cachyos-v4-mirrorlist").exists());
        // Un live ISO que no trae el repositorio de CachyOS: se usa el pacman.conf que trae fooos.
        let env = test_env("cachyos2");
        fs::create_dir_all(&env.host_etc).unwrap();
        fs::write(env.host_etc.join("pacman.conf"), "[core]\n[extra]\n").unwrap();
        let mut o = opts();
        o.flavor = Some(Flavor::CachyOs);
        let mut fake = Fake::new(&env);
        go(&o, &env, &mut fake, PASS).0.unwrap();
        let installed = fs::read_to_string(env.mnt.join("etc/pacman.conf")).unwrap();
        assert!(
            installed.contains("[cachyos]") && installed.contains("cachyos-mirrorlist"),
            "se escribe el pacman.conf del catálogo: {installed}"
        );
        // Arch no copia nada ni pide las claves de CachyOS.
        let env = test_env("cachyos3");
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        assert!(!fake.ran("--populate") && !fake.ran("cachyos-keyring"), "{:?}", fake.calls);
    }

    #[test]
    fn cachyos_gets_the_packages_and_services_of_packages_conf() {
        let env = test_env("base-packages");
        fs::write(&env.os_release, "ID=cachyos\nID_LIKE=arch\n").unwrap();
        fs::create_dir_all(env.host_etc.join("pacman.d")).unwrap();
        fs::write(env.host_etc.join("pacman.conf"), "[cachyos]\n[core]\n").unwrap();
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        // La base relevada va al pacstrap, sin repetir lo que ya estaba.
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        for pkg in ["neovim", "github-cli", "bluez-utils", "adwaita-fonts", "pipewire-alsa"] {
            assert!(pacstrap.contains(pkg), "{pkg} en {pacstrap}");
        }
        let count = |p: &str| pacstrap.matches(&format!(" {p} ")).count();
        assert_eq!(count("base"), 1, "sin repetir: {pacstrap}");
        // SDDM solo con `--sddm`; el terminal elegido no trae `kitty` de más.
        assert!(!pacstrap.contains(" sddm "), "{pacstrap}");
        assert!(!pacstrap.contains(" kitty "), "el terminal por defecto no es kitty: {pacstrap}");
        // Los servicios del sistema (SDDM va aparte) y los de usuario para todos.
        let services = fake.calls.iter().find(|c| c.contains("systemctl enable NetworkManager")).unwrap();
        assert!(
            services.ends_with("enable NetworkManager.service systemd-timesyncd.service bluetooth.service"),
            "{services}"
        );
        let user = fake.calls.iter().find(|c| c.contains("--global enable")).unwrap();
        assert!(user.ends_with("pipewire.socket pipewire-pulse.socket wireplumber.service"), "{user}");
        // Arch no usa esta lista: es de CachyOS.
        let env = test_env("base-packages-arch");
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        let pacstrap = fake.calls.iter().find(|c| c.starts_with("pacstrap")).unwrap();
        assert!(!pacstrap.contains(" adwaita-fonts"), "{pacstrap}");
        assert!(
            !fake.calls.iter().any(|c| c.contains("--global enable") && c.contains("pipewire")),
            "{:?}",
            fake.calls
        );
    }

    #[test]
    fn the_distro_comes_from_the_live_iso_unless_it_is_given() {
        let env = test_env("distro");
        // CachyOS en vivo: se instala CachyOS (otro kernel).
        fs::write(&env.os_release, "ID=cachyos\nID_LIKE=arch\n").unwrap();
        fs::create_dir_all(&env.host_etc).unwrap();
        fs::write(env.host_etc.join("pacman.conf"), "[cachyos]\n[core]\n").unwrap();
        let mut fake = Fake::new(&env);
        go(&opts(), &env, &mut fake, PASS).0.unwrap();
        assert!(
            fake.calls.iter().any(|c| c.starts_with("pacstrap") && c.contains("linux-cachyos")),
            "{:?}",
            fake.calls
        );
        assert!(fs::read_to_string(env.mnt.join("boot/loader/entries/arch.conf"))
            .unwrap()
            .contains("vmlinuz-linux-cachyos"));
        // Una derivada que no sé: hay que decirlo.
        let env = test_env("distro2");
        fs::write(&env.os_release, "ID=manjaro\nID_LIKE=arch\n").unwrap();
        let (result, _) = go(&opts(), &env, &mut Fake::new(&env), PASS);
        assert!(
            matches!(&result, Err(Error::Refused(m)) if m.contains("manjaro") && m.contains("--distro")),
            "{result:?}"
        );
        let mut o = opts();
        o.flavor = Some(Flavor::Arch);
        assert!(go(&o, &env, &mut Fake::new(&env), PASS).0.is_ok());
        // Otra distro del todo.
        fs::write(&env.os_release, "PRETTY_NAME=\"Debian\"\nID=debian\n").unwrap();
        assert!(go(&opts(), &env, &mut Fake::new(&env), PASS).0.is_err());
    }
}
