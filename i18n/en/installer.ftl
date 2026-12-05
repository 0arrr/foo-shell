# Texts for installer (see the foo-i18n skill table).
# The texts of `fooos`: the help, `setup`, `usb`, `install` and its wizard. What gets written into the
# new system's files (.bashrc comments, config.kdl…) is not here: it is in English in the code.

## The command line

installer-help =
    fooos: the foo installer

    USAGE:
        fooos setup [options]     Installs foo on an Arch Linux or CachyOS that is already installed
        fooos usb [options]       Downloads the latest Arch Linux or CachyOS ISO, verifies it and writes it to a USB stick
        fooos install [options]   From the live ISO: installs the system on a disk (ERASES the disk) and puts foo on it
        fooos help                This help
        fooos version             The version

    OPTIONS FOR ALL COMMANDS:
        --lang <code>            The language of fooos (es, en); without it, the system's. With `install`,
                                 also foo's language on the new system

    setup OPTIONS:
        --compositor niri|hyprland|none
                                 Which compositor to install (niri by default; none: you already have one)
        --source <folder>        The foo source code (the folder with packaging/arch/PKGBUILD);
                                 by default, the repository you run it from
        --installed              foo-shell is already installed with pacman (the one-line installer uses
                                 it): it doesn't look for the source, build anything or install base-devel
        --minimal                Only what foo needs and the compositor, without the recommended packages
        --sddm                   Installs sddm and enables foo's login theme (foo-sddm enable)
        --with <a,b,c>           Extra packages to install (terminal, browser...); those not in pacman are skipped
        --dry-run                Shows what it would do and changes nothing
        -y, --yes                Doesn't ask (and passes --noconfirm to pacman and makepkg)

    usb OPTIONS:
        --distro arch|cachyos    Which ISO (without it, it asks)
        --device <disk>          The USB stick, for example /dev/sdb (not a partition like /dev/sdb1).
                                 Without it you pick from a list; with --yes it is required
        --cache <folder>         Where to keep the downloaded ISOs (by default ~/.cache/fooos)
        --dry-run                Shows what it would do and neither downloads nor writes anything
        -y, --yes                Doesn't ask (with --device, it doesn't ask you to type the disk path either)

    `usb` ERASES the USB stick. It only writes to removable or USB disks that are not system disks, checks
    the ISO's checksum and PGP signature before touching anything, and verifies the copy at the end.

    install OPTIONS:
        --disk <disk>            The whole disk, for example /dev/sda or /dev/nvme0n1. Without it you pick from a list
                                 that shows what each one holds; with --yes it is required
        --user <name>            The user (has sudo; the root account is locked)
        --password-stdin         Reads the user's password from the input (otherwise it asks twice);
                                 with --no-sudo, root's goes on the next line
        --no-tui                 Doesn't open the wizard: asks one thing at a time, as text
        --no-sudo                The user has no sudo; root stays active with its own password
                                 (by default: sudo for the user and root locked)
        --shell bash|zsh|fish    The user's shell (bash by default); oh-my-bash, oh-my-zsh or oh-my-fish is installed underneath
        --prompt foo|starship    The prompt: foo's (in the «ys» style, like Taurus's, with foo's colors) or Starship
        --agents <a,b,c>         AI agents to install: claude-code, codex, gemini-cli, opencode (terminal);
                                 claude-desktop, codex-app (desktop). With a terminal one, Engram is installed and
                                 configured, and foo's skills are linked
        --terminal <name>        alacritty (default), kitty, foot, wezterm or ghostty
        --minimal                Only what foo needs, without the recommended packages
        --sddm                   Installs sddm and enables foo's login theme (without it, the wizard asks)
        --with <a,b,c>           Extra packages (browser, editor...); those not in pacman are skipped
        --hostname <name>        The machine's name (foo by default)
        --timezone <zone>        For example America/Argentina/Buenos_Aires (UTC by default)
        --locale <locale>        For example es_AR.UTF-8 (en_US.UTF-8 by default)
        --keymap <keymap>        The console keyboard, for example la-latin1 (us by default)
        --compositor niri|hyprland|none
                                 Which desktop (niri by default, set up with foo)
        --distro arch|cachyos    What gets installed (by default, the live ISO's)
        --kernel-params <text>   Extra kernel parameters
        --source <folder>        The foo source code to install (by default, the repository you run it from)
        --dry-run                Shows everything it would do and changes nothing
        -y, --yes                Doesn't ask (with --disk, it doesn't ask you to type the disk path either)

    `install` ERASES the whole disk. It only runs from the live ISO, on UEFI and as root; it neither offers
    nor accepts disks that are in use; and it asks you to type the disk path before starting.

    Don't run it as root: it asks for the password with sudo when needed. It doesn't touch your
    compositor's configuration: at the end it tells you what to add to it.

    EXIT CODES:
        0 ok · 1 error or cancelled · 2 wrong usage
installer-usage-error =
    fooos: { $message }
    try `fooos help`
installer-usage-lang = --lang needs a language, for example es or en
installer-unknown-language = I don't know the language “{ $language }” (available: { $available })
installer-unknown-command = I don't know the command “{ $command }”
installer-unknown-option = I don't know the option “{ $option }”
installer-usage-compositor = --compositor is niri, hyprland or none
installer-usage-source = --source needs a folder
installer-usage-with-aur = AUR packages (aur:name, any:name) are only installed by `fooos install`
installer-usage-with = --with needs package names separated by commas (for example kitty,firefox)
installer-usage-distro = --distro is arch or cachyos
installer-usage-device = --device needs a disk, for example /dev/sdb
installer-usage-cache = --cache needs a folder
installer-usage-disk = --disk needs a disk, for example /dev/sda
installer-usage-user = --user needs a name
installer-usage-hostname = --hostname needs a name
installer-usage-timezone = --timezone needs a time zone
installer-usage-locale = --locale needs a locale, for example es_AR.UTF-8
installer-usage-keymap = --keymap needs a keymap, for example la-latin1
installer-usage-kernel-params = --kernel-params needs a text
installer-usage-shell = --shell needs bash, zsh or fish
installer-usage-prompt = --prompt needs foo or starship
installer-usage-agents = --agents needs agents separated by commas (for example claude-code,codex)
installer-usage-terminal = --terminal needs a terminal, for example kitty

## Errors and questions shared by all commands

installer-cancelled = cancelled: nothing was changed
installer-step-failed = “{ $step }” failed (code { $code }); what was already installed stays
installer-cannot-run = I couldn't run `{ $command }`: { $error }
installer-cannot-read = I couldn't read { $path }: { $error }
installer-cannot-write = I couldn't write { $path }: { $error }
installer-cannot-create = I couldn't create { $path }: { $error }
installer-missing-tool = `{ $tool }` is missing from the PATH
installer-missing-tool-sgdisk = `sgdisk` is missing from the PATH (on the live ISO: pacman -S gptfdisk)
installer-missing-tool-gpg = `gpg` is missing from the PATH (on Arch: pacman -S gnupg): without it I can't verify the ISO's signature
installer-ask-yes-no = { $question } [y/N]
installer-dry-run-done = (dry run: nothing was changed)
installer-plan-steps = Steps:
installer-choose-number = Choose [1-{ $count }]:
installer-not-an-option = “{ $answer }” is not an option
installer-confirm-path = To confirm, type the disk path ({ $path }):

## fooos setup

installer-source-not-foo = { $path } has no packaging/arch/PKGBUILD: it is not foo's source code
installer-source-not-found = I can't find foo's source code (a folder with packaging/arch/PKGBUILD): run `fooos setup` inside the repository or pass --source <folder>
installer-package-not-in-repos = `{ $package }` is not in the pacman repositories (did you sync with `sudo pacman -Sy`?)
installer-sddm-not-in-repos = `sddm` is not in the pacman repositories
installer-setup-step-packages = Install the dependencies
installer-setup-step-build = Build the foo-shell package
installer-setup-step-install-built = Install foo-shell
installer-setup-step-enable-units = Enable food and foo-shell in your session
installer-setup-step-sddm = Enable foo's theme in SDDM
installer-setup-step-sddm-unit = Enable SDDM at boot
installer-setup-step-theme-export = Generate the theme colors for niri
installer-setup-step-niri-config = Set up niri with foo (layout, window rules and shortcuts)
installer-setup-step-niri-config-detail = copies foo-layout.kdl, foo-rules.kdl and foo-binds.kdl to ~/.config/niri/ and includes them in config.kdl (comments out clashing shortcuts; backup in config.kdl.foo-backup)
installer-setup-as-root = don't run it as root: `makepkg` refuses to build packages as root. Run `fooos` as your user (it asks for the password with sudo when needed)
installer-setup-confirm = Shall we go on?
installer-setup-plan-title = fooos setup: installs foo on { $distro }
installer-setup-plan-arch-based = (an Arch derivative: it uses pacman and the same packages, but it hasn't been tested)
installer-setup-plan-source = foo source:     { $path }
installer-setup-plan-no-compositor = none (you already have one)
installer-setup-plan-compositor = compositor:     { $compositor }
installer-setup-plan-packages = packages:       { $packages }
installer-setup-plan-skipped = not in the repositories (skipped): { $packages }
installer-setup-plan-untouched = Beyond what the steps say, it doesn't touch your configuration. If it changes niri's config.kdl, it keeps a copy in config.kdl.foo-backup.
installer-theme-export-failed = warning: I couldn't generate the theme colors ({ $error }): niri keeps its own. Do it later: foo theme export
installer-niri-config-failed = warning: I couldn't set up niri ({ $error }). Your config.kdl was left as it was; try again with `fooos setup`
installer-niri-config-already = already there: { $path } already includes foo's configuration
installer-niri-config-done = done: { $path } includes foo-layout.kdl, foo-rules.kdl and foo-binds.kdl
installer-niri-config-no-theme = (the theme colors, ~/.config/foo/export/niri.kdl, aren't there yet: after `foo theme export`, add its `include` with the full path at the end of config.kdl)
installer-exit-code = `{ $command }` exited with code { $code }
installer-makepkg-no-package = `makepkg` finished but didn't leave the package in { $path }
installer-sddm-failed = warning: I couldn't enable the SDDM theme. Do it later: { $command }
installer-units-failed = warning: I couldn't enable the units (is there a systemd user session?). Do it later: { $command }
installer-setup-done = foo is installed.
installer-setup-compositor-todo = One thing is left for you: telling your compositor to use foo (`fooos` doesn't touch its configuration).
installer-setup-hyprland = Hyprland: paste the lines of /usr/share/foo/compositors/hyprland/foo.conf into your configuration.
installer-setup-niri =
    niri: ~/.config/niri/config.kdl now includes foo's configuration (foo-layout.kdl, foo-rules.kdl and foo-binds.kdl).
          Your shortcuts that used the same keys as foo were commented out with `// foo:`, and the original is in config.kdl.foo-backup.
          The list of shortcuts: Mod+Shift+/ inside niri.
installer-setup-no-compositor = look at /usr/share/foo/compositors/ (there is a snippet for niri and another for Hyprland).
installer-setup-relogin = Then log out and back in (or, inside the session: systemctl --user start food foo-shell).
installer-setup-tray-hint = If you had another notification server or tray, close it or turn foo's off: foo config set tray.enabled false

## fooos install: the steps

installer-step-fstab = Generate /etc/fstab
installer-step-locales = Enable the locales
installer-step-copy-repos = Copy the CachyOS repositories to the new system
installer-step-boot-entry = Write the boot entry
installer-step-copy-foo = Copy foo's source code to the new system
installer-step-niri-config = Set up niri with foo for the user
installer-step-profile = Start niri on login at console 1
installer-step-cleanup = Delete the temporary files
installer-step-wipe-signatures = Wipe the disk's old signatures
installer-step-zap = Wipe the partition table
installer-step-partition = Create the partitions (1 GiB boot and root with the rest)
installer-step-partprobe = Tell the kernel about the new partitions
installer-step-settle = Wait for them to appear
installer-step-format-esp = Format the boot partition (FAT32)
installer-step-format-root = Format the root (ext4)
installer-step-mount-root = Mount the root
installer-step-mount-esp = Mount the boot partition on /boot
installer-step-pacstrap = Install the base system (pacstrap)
installer-step-keys = Trust the Arch and CachyOS keys
installer-step-timezone = Time zone
installer-step-hwclock = Hardware clock
installer-step-locale-gen = Generate the locales
installer-step-locale-conf = System locale
installer-step-vconsole = Console keyboard
installer-step-hostname = Machine name
installer-step-hosts = Hosts file
installer-step-bootctl = Install systemd-boot
installer-step-loader = Boot configuration
installer-step-mkinitcpio = Generate the kernel's initial image
installer-step-services = Enable the system services
installer-step-useradd = Create the user
installer-step-useradd-no-sudo = Create the user (without sudo)
installer-step-password = User password
installer-step-lock-root = Lock the root account (sudo is used)
installer-step-sudoers = sudo for the wheel group
installer-step-root-password = Root password
installer-step-temp-sudo = sudo without a password while foo is installed
installer-step-shell-framework = Install the shell framework (oh-my-{ $shell }) underneath
installer-step-omf = Install oh-my-fish for the user
installer-step-rc = { $shell } startup file with the prompt
installer-step-tmux = tmux configuration (Omarchy keybindings)
installer-step-kitty = kitty configuration (foo theme and tmux shortcut)
installer-step-chown-source = Owner of the copied source code
installer-step-setup = Install foo (fooos setup, inside the new system)
installer-step-enable-global = Enable food and foo-shell for all users
installer-step-enable-global-user = Enable PipeWire and its user services
installer-step-terminal = The Mod+Return terminal (foo config set launcher.terminal)
installer-step-language = foo's language (foo config set language)
installer-step-weather = The weather for { $city } (foo weather set-city)
installer-step-file-manager = The Mod+F file manager (xdg-mime)
installer-step-theme-export = Generate the look of the windows (foo theme export)
installer-step-aur = Install { $package } from the AUR (makepkg)
installer-step-any = Install { $package } (pacman or AUR)
installer-step-gh = Install { $package } from GitHub
installer-step-engram = Set up Engram for { $agent } (engram setup)
installer-step-claude-hooks = Connect Claude Code to the foodies (foo agent install-hooks)
installer-step-opencode-plugin = Connect OpenCode to the foodies (foo-agent plugin)
installer-step-wallpaper = Turn on foo's wallpaper (foo wallpaper on)
installer-step-skills = Link foo's skills into the agents (foo skills sync)
installer-step-enable-unit = Enable { $unit }
installer-step-sddm = Enable SDDM
installer-step-chown-home = Owner of the home folder
installer-step-sync = Sync
installer-step-kill = Close the processes using the disk
installer-step-umount = Unmount everything
installer-step-warning = warning: `{ $command }` ended with code { $code }; going on
installer-no-uuid = I couldn't read the UUID of { $partition } (blkid said “{ $output }”)
installer-cannot-copy-source = I couldn't copy foo's source code: { $error }
installer-cannot-copy-fooos = I couldn't copy fooos: { $error }
installer-niri-config-missing = warning: I didn't find niri's configuration or foo's: niri will use its own without foo's shortcuts
installer-niri-binds-dropped = I removed from niri's configuration the shortcuts foo uses: { $keys }

## fooos install: what is asked and validated

installer-input-closed = the input was closed: pass the options on the command line (or --yes with everything needed)
installer-invalid-retry = not valid, try again
installer-ask-password-again = Repeat it
installer-passwords-mismatch = they don't match, try again
installer-password-invalid = it has to have something and can't contain line breaks or control characters
installer-choose-disk = Disks you can install on (EVERYTHING on the one you choose is erased):
installer-arch-based-iso = the live ISO is “{ $id }”, an Arch derivative I don't know how to install: use --distro arch or --distro cachyos
installer-yes-needs-disk = with --yes, --disk is required: `fooos` never picks the disk to erase on its own
installer-no-free-disk = I don't see any free disk of at least { $size } (disks in use are not offered)
installer-invalid-hostname = “{ $hostname }” is not a valid machine name (lowercase letters, numbers and hyphens, up to 32)
installer-ask-hostname = Machine name
installer-invalid-user = “{ $user }” is not a valid user name (lowercase letters, numbers, _ and -; up to 32; and not one that already exists, like root)
installer-yes-needs-user = with --yes, --user is required
installer-ask-user = User name
installer-invalid-timezone = the time zone “{ $timezone }” doesn't exist (for example America/Argentina/Buenos_Aires or UTC)
installer-ask-timezone = Time zone
installer-invalid-locale = the locale “{ $locale }” is not valid (for example es_AR.UTF-8 or en_US.UTF-8)
installer-ask-locale = Locale
installer-invalid-keymap = the keyboard layout “{ $keymap }” is not valid (for example us, es or la-latin1)
installer-ask-keymap = Console keyboard
installer-invalid-kernel-params = --kernel-params can't contain line breaks or control characters
installer-invalid-terminal = the terminal “{ $terminal }” is not one of those offered ({ $list })
installer-invalid-package = “{ $package }” is not a valid package name
installer-invalid-shell = the shell “{ $shell }” is not one of those offered (bash, zsh, fish)
installer-invalid-prompt = the prompt “{ $prompt }” is not one of those offered (foo, starship)
installer-invalid-agent = the agent “{ $agent }” is not one of those offered ({ $list })
installer-root-password-invalid = root's password is empty or has control characters
installer-user-password-invalid = the user's password is empty or has control characters
installer-yes-needs-password-stdin = with --yes, --password-stdin is required
installer-ask-root-password = Root password
installer-ask-user-password = User password

## fooos install: the plan and the end

installer-plan-title = fooos install: { $distro } on { $disk }
installer-plan-contents = holds today: { $contents }
installer-plan-partitions = partitions:  { $esp } boot (1 GiB, FAT32, /boot) · { $root } root (ext4, the rest of the disk)
installer-plan-user-sudo = user:        { $user } (with sudo; the root account is locked)
installer-plan-user-no-sudo = user:        { $user } (NO sudo; root stays active with its own password)
installer-plan-terminal-starship = terminal:    { $terminal } · shell { $shell } (with oh-my-{ $shell }) · Starship prompt
installer-plan-terminal-foo-prompt = terminal:    { $terminal } · shell { $shell } (with oh-my-{ $shell }) · foo's prompt
installer-plan-agents = AI agents:   { $agents }
installer-plan-agents-engram = AI agents:   { $agents } + Engram
installer-plan-sddm = login:       SDDM login screen with foo's theme
installer-plan-apps-minimal =
    apps:        only what foo needs + { $count ->
        [0] none
       *[other] { $apps }
    }
installer-plan-apps-recommended =
    apps:        the recommended ones + { $count ->
        [0] none
       *[other] { $apps }
    }
installer-plan-language = language:    { $language }
installer-plan-machine = machine:     { $hostname } · { $locale } · keyboard { $keymap } · zone { $timezone }
installer-plan-desktop-niri = desktop:     foo with niri
installer-plan-desktop-hyprland = desktop:     foo with hyprland (not set up: you're told what to add)
installer-plan-desktop-none = desktop:     foo with none
installer-not-live = this doesn't look like an Arch Linux or CachyOS live ISO: `fooos install` erases a whole disk and only runs from the installation ISO (boot from the USB stick made by `fooos usb`)
installer-not-uefi = this machine didn't boot in UEFI mode: for now `fooos install` only installs on UEFI (pick the “UEFI” option in the boot menu)
installer-needs-root = you need to be root (on the live ISO you already are)
installer-wipe-warning = EVERYTHING on the disk { $disk } will be ERASED
installer-disk-changed = the disk changed while you were confirming: start over
installer-install-done = Done: { $distro } is installed on { $disk }.
installer-install-reboot-niri = Remove the USB stick and reboot. Log in as “{ $user }” on console 1 and niri starts with foo.
installer-install-reboot = Remove the USB stick and reboot. Log in as “{ $user }” on console 1.
installer-install-no-sudo = That user has no sudo: to manage the system, log in as root.

## Disks and distributions

installer-disk-unnamed = unnamed
installer-lsblk-failed = lsblk failed (code { $code })
installer-lsblk-cannot-run = I couldn't run lsblk: { $error }
installer-disk-system = { $disk } has { $mount } mounted: it is a system disk
installer-usb-not-a-disk = { $path } is not a disk I can see (did you type the partition instead of the disk? use /dev/sdb, not /dev/sdb1)
installer-disk-read-only = { $path } is read-only
installer-usb-not-removable = { $path } is not a removable or USB disk: for safety `fooos usb` only writes to USB sticks (to install on a fixed disk there is `fooos install`)
installer-usb-too-small = { $path } holds { $size } and the ISO needs { $needed }
installer-disk-via-removable = ({ $transport }, removable)
installer-disk-empty = no partitions or file systems found
installer-disk-contents = holds: { $list }
installer-disk-mounted = { $device } is mounted on { $mount }
installer-disk-active-volume = { $disk } has an active volume ({ $kind } { $name }): deactivate it first
installer-disk-fs-label = { $fstype } “{ $label }”
installer-install-not-a-disk = { $path } is not a disk I can see (name the whole disk, like /dev/sda or /dev/nvme0n1, not a partition)
installer-disk-in-use = { $reason }: nothing gets installed on a disk in use (is it the USB stick you booted from?)
installer-disk-too-small = { $path } holds { $size } and at least { $needed } is needed
installer-distro-arch-based = { $id } (Arch derivative)
installer-distro-unknown = unknown
installer-distro-unsupported = { $name } is not Arch Linux, CachyOS or a derivative: for now `fooos` only installs there

## fooos usb: the ISO, the checksum and the signature

installer-iso-arch-not-found = I didn't find an Arch ISO in sha256sums.txt
installer-iso-arch-no-sum = sha256sums.txt doesn't have the ISO's checksum
installer-iso-cachyos-no-sum = the CachyOS .sha256 file doesn't have the ISO's checksum
installer-iso-download-failed = I couldn't download { $url } (curl ended with code { $code })
installer-curl-cannot-run = I couldn't run curl: { $error }
installer-iso-cachyos-not-found = I didn't find the CachyOS ISO on the downloads page
installer-sha256-unexpected = sha256sum gave an answer I don't understand
installer-sha256-failed = sha256sum failed (code { $code }) with { $file }
installer-sha256-cannot-run = I couldn't run sha256sum: { $error }
installer-signature-invalid = the signature is not valid ({ $status })
installer-signature-unconfirmed = gpg didn't confirm the signature
installer-signature-no-fingerprint = gpg didn't give the signer's fingerprint
installer-signature-other-key = the signature is from another key ({ $signer }), not the expected one ({ $expected })
installer-cannot-write-key = I couldn't write the key: { $error }
installer-gpg-import-failed = gpg couldn't import the key (code { $code })
installer-gpg-missing = I couldn't run gpg (is it installed? on Arch: pacman -S gnupg): { $error }
installer-gpg-cannot-run = I couldn't run gpg: { $error }

## fooos usb: the USB stick

installer-usb-input-closed = there is nobody to talk to (the input was closed): pass the options on the command line
installer-usb-choose-distro = What do you want to install?
installer-usb-choose-device = USB sticks I can see (EVERYTHING on the one you choose is erased):
installer-usb-cached = There is already a download at { $path }: checking the checksum…
installer-usb-sum-ok-cached = the checksum matches: I won't download it again
installer-usb-downloading = Downloading { $url } (resumes if interrupted)…
installer-usb-step-download = Download the ISO
installer-usb-verifying = Verifying the checksum…
installer-usb-sum-mismatch = the SHA-256 checksum doesn't match (expected { $expected }, the download gives { $got }); I deleted the file. Try again
installer-usb-sum-ok = the checksum matches
installer-usb-no-signature = I couldn't download the signature ({ $url }): without a signature I write nothing
installer-usb-signature-failed = the ISO's signature couldn't be verified: { $error }. Nothing was written
installer-usb-signature-ok = signature verified: made by the key { $fingerprint }
installer-usb-writing = Writing to { $target } (don't unplug it)…
installer-usb-step-write = Write the ISO
installer-usb-checking = Checking that the copy is identical…
installer-usb-copy-mismatch = the copy on { $target } does NOT match the ISO: don't use that USB stick (try again or with another one)
installer-usb-step-check = Check the copy
installer-usb-plan-iso = ISO:       { $url }
installer-usb-plan-sum = checksum:  { $sum }
installer-usb-plan-signature = signature: { $fingerprint } (fingerprint pinned in fooos)
installer-usb-plan-target = target:    { $target }
installer-usb-plan-no-target = target:    (not chosen)
installer-usb-plan-steps = Steps: download the ISO · verify the checksum · verify the signature · confirm with you · unmount the USB stick · write · check the copy
installer-usb-yes-needs-device = with --yes, --device is required: `fooos` never picks the disk to erase on its own
installer-usb-searching = Looking for the latest { $distro } ISO…
installer-usb-no-pendrive = I don't see any USB stick (a USB or removable disk that isn't a system disk): plug it in and try again
installer-usb-pendrives-none = USB sticks I can see: none
installer-usb-pendrives-seen = USB sticks I can see:
installer-usb-pick-with-device = (pick one with --device)
installer-usb-dry-run-done = (dry run: nothing was downloaded or written)
installer-usb-wipe-warning = EVERYTHING on this will be ERASED:
installer-usb-will-unmount = ({ $mount } gets unmounted)
installer-usb-device-changed = the device changed while you were confirming: start over
installer-usb-unmounting = Unmounting { $mount }…
installer-usb-step-unmount = Unmount { $mount }
installer-usb-done =
    Done: { $distro } { $version } is on { $path } ({ $size }).
    Boot the computer from that USB stick. When you finish installing the system, `fooos setup` installs foo.

## The fooos install wizard: the options

installer-agent-opencode-note = with the foodies plugin
installer-agent-desktop-app-note = desktop app
installer-agent-unofficial-note = unofficial (AUR)
installer-keymap-us = English (United States)
installer-keymap-la-latin1 = Latin American Spanish
installer-keymap-es = Spanish (Spain)
installer-keymap-br-abnt2 = Portuguese (Brazil)
installer-keymap-pt-latin9 = Portuguese (Portugal)
installer-keymap-de = German
installer-keymap-fr = French
installer-keymap-it = Italian
installer-keymap-uk = English (United Kingdom)
installer-keymap-other = Other…
installer-keymap-other-note = type its name
# @dynamic
installer-browser-zen-note = from the AUR: built with makepkg during the install
# @dynamic
installer-browser-qutebrowser-note = driven by the keyboard
# @dynamic
installer-browser-epiphany-note = lightweight
installer-editor-terminal-note = editor in the terminal
# @dynamic
installer-files-thunar-note = graphical file manager, lightweight
# @dynamic
installer-files-nautilus-note = GNOME's file manager
# @dynamic
installer-files-nemo-note = Cinnamon's file manager
# @dynamic
installer-files-yazi-note = file manager in the terminal
installer-editor-micro-note = editor in the terminal, easy
installer-extra-service-note = the service gets enabled
installer-extra-sound = Sound
installer-extra-sound-note = PipeWire with WirePlumber and PulseAudio
installer-extra-clipboard = Clipboard and emoji
installer-extra-clipboard-note = copy, paste and type emoji
installer-extra-tmux-note = terminal sessions that survive closing the window (Super + Enter)
installer-extra-fonts = Fonts
installer-extra-fonts-note = emoji and foo's font (Roboto Flex, from the AUR)
installer-extra-wallpaper-colors = Wallpaper colors
installer-extra-wallpaper-colors-note = the theme comes from the wallpaper image
installer-extra-video-wallpapers = Video wallpapers
installer-extra-test-notifications = Test notifications
installer-extra-printers = Printers
installer-extra-bluetooth-tools = Bluetooth tools
installer-compositor-niri-note = set up with foo (recommended)
installer-compositor-hyprland-note = not set up: you're told what to add
installer-compositor-none = None
installer-compositor-none-note = you already have one or will install it later
installer-sudo-yes = Yes, with sudo
installer-sudo-yes-note = the root account is locked (recommended)
installer-sudo-no-note = root stays active with its own password
installer-sddm-no-note = you keep your current way of logging in (the console, if there is no other)
installer-sddm-yes = Yes, with foo's theme
installer-sddm-yes-note = installs sddm and gives it the theme; then enable it with `sudo systemctl enable sddm`
installer-shell-note = with { $framework }
installer-prompt-foo = foo's prompt
installer-prompt-foo-note = in the «ys» style, like Taurus's, with foo's colors (they change with the wallpaper)
installer-prompt-starship-note = with the same foo colors

## The fooos install wizard: the screens

installer-wizard-help-single = ↑↓ move · Enter choose · Esc back
installer-wizard-help-multi = ↑↓ move · Space mark · Enter continue · Esc back
installer-wizard-help-text = Enter continue · Esc back
installer-wizard-language-title = Language
installer-wizard-language-help = foo's and this installer's: as you move, everything changes language. ↑↓ move · Enter choose · Esc quit
installer-wizard-keymap-title = Keyboard
installer-wizard-keymap-help = First of all, so that passwords are typed right. ↑↓ move · Enter choose · Esc back
installer-wizard-keymap-other-title = Keyboard: other
installer-wizard-keymap-other-help = The keymap's name (for example dvorak or es-cp850). Enter continue · Esc back
installer-wizard-compositor-title = Desktop (compositor)
installer-wizard-terminal-title = Terminal
installer-wizard-shell-title = Shell (the command line)
installer-wizard-shell-help = oh-my-bash, oh-my-zsh or oh-my-fish is installed underneath. ↑↓ move · Enter choose · Esc back
installer-wizard-prompt-title = Prompt
# @dynamic
installer-wizard-browsers-title = Browsers
# @dynamic
installer-wizard-browsers-help = ↑↓ move · Space mark · Enter continue (with none marked, none is installed) · Esc back
# @dynamic
installer-catalog-filemanagers-title = File managers
# @dynamic
installer-catalog-media-title = Multimedia
# @dynamic
installer-catalog-office-title = Office (ArtCraft)
# @dynamic
installer-catalog-office-help = Free apps from getartcraft.com, from the AUR (community packages). Almost all are in development.
# @dynamic
installer-catalog-drivers-gpu-title = Drivers: graphics
# @dynamic
installer-catalog-drivers-gpu-help = Detected hardware comes checked. The 32-bit ones are for Steam and Wine.
# @dynamic
installer-catalog-drivers-cpu-title = Drivers: processor microcode
# @dynamic
installer-catalog-drivers-firmware-title = Drivers: firmware
# @dynamic
installer-catalog-drivers-firmware-help = WiFi, Ethernet, Bluetooth and GPU. Only your hardware's, not the 12 linux-firmware subpackages.
installer-wizard-files-title = Files and editors
installer-wizard-extras-title = Extras
installer-wizard-extras-help = What foo makes use of. ↑↓ move · Space mark · Enter continue · Esc back
installer-wizard-sddm-title = Login screen (SDDM)
installer-wizard-sddm-help = The graphical login with foo's robot waving. ↑↓ move · Enter choose · Esc back
installer-wizard-agents-terminal-title = AI agents · in the terminal
installer-wizard-agents-terminal-help = With any of them, Engram (memory) is installed and set up for them, and foo's skills are linked. Space mark · Enter continue
installer-wizard-agents-desktop-title = AI agents · desktop apps
installer-wizard-agents-desktop-help = Space mark · Enter continue (Gemini has no desktop app for Linux). Esc back
installer-wizard-user-title = User
installer-wizard-user-help = Lowercase letters, numbers, _ and -. Enter continue · Esc back
installer-wizard-sudo-title = Can the user manage the system (sudo)?
installer-wizard-password-title = User password
installer-wizard-password-help = It isn't shown. Enter continue · Esc back
installer-wizard-password-again-title = Repeat the user password
installer-wizard-root-password-title = Root password
installer-wizard-root-password-help = Without sudo, root is the way to manage the system. Enter continue · Esc back
installer-wizard-root-password-again-title = Repeat the root password
installer-wizard-hostname-title = Machine name
installer-wizard-timezone-title = Time zone
installer-wizard-timezone-help = Type to search (for example «buenos») · ↑↓ move · Enter choose · Esc clears the search or goes back
installer-wizard-locale-title = System locale
installer-wizard-locale-help = The locale (dates, numbers, program messages). Type to search (for example «en_us») · ↑↓ move · Enter choose · Esc clears the search or goes back
installer-wizard-disk-title = Disk to install on (EVERYTHING on it is erased)
installer-wizard-disk-help = ↑↓ move · Enter choose · Esc back. Nothing is erased yet.
installer-wizard-summary-title = Summary
installer-wizard-summary-help = Enter goes on with the full plan and asks you to type the disk path · Esc back
installer-wizard-invalid-keymap = it's not a valid keymap
installer-wizard-invalid-user = not valid: lowercase letters, numbers, _ and - (up to 32), and not one that already exists, like root
installer-wizard-invalid-hostname = not valid: lowercase letters, numbers and hyphens, up to 32
installer-wizard-no-match = nothing matches: clear the search (Backspace)
installer-wizard-no-timezone = that time zone doesn't exist
installer-wizard-no-disk = there is no free disk to install on
installer-wizard-password-mismatch = they don't match: type them again
installer-wizard-frame-title = fooos install · step { $current } of { $total }
installer-wizard-no-options = There are no options.
installer-wizard-search = Search: { $filter }_
installer-wizard-search-count = ({ $position } of { $total })
installer-wizard-no-results = Nothing matches what you typed.

## The fooos install wizard: the summary

installer-summary-agents-none = AI agents:   none
installer-summary-agents = AI agents:   { $agents }
installer-summary-disk = Disk:        { $disk }  (EVERYTHING IS ERASED)
installer-summary-user-sudo = User:        { $user } · with sudo
installer-summary-user-no-sudo = User:        { $user } · NO sudo (root with its own password)
installer-summary-language = Language:    { $language }
installer-summary-machine = Machine:     { $hostname } · { $locale } · keyboard { $keymap } · zone { $timezone }
installer-summary-desktop = Desktop:     foo with { $compositor } · terminal { $terminal } · shell { $shell } · prompt { $prompt }
installer-summary-apps-none = Apps:        none
installer-summary-apps = Apps:        { $apps }
installer-summary-login-sddm = Login:       SDDM with foo's theme
installer-summary-login-default = Login:       the usual one
installer-summary-nothing-changed = Nothing has been changed yet. What follows shows all the steps and asks you to type the disk path before starting.
