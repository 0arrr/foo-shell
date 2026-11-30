# Texts for apps (see the foo-i18n skill table).

## Applications

apps-app-not-found = there's no application called { $name }
apps-app-ambiguous = there are several applications called { $name }: use the identifier

## Launching

apps-launch-no-command = { $app } has no command to run
apps-launch-app-needs-terminal = { $app } needs a terminal and I couldn't find one
apps-launch-missing-command = the command is missing
apps-launch-needs-terminal = a terminal is needed and I couldn't find one
apps-launch-path-not-found = { $path } doesn't exist
apps-launch-spawn-failed = couldn't launch { $program }: { $error }
apps-launch-no-terminal = I couldn't find any terminal (install one: kitty, foot, alacritty...)

## Emoji

apps-emoji-unknown = { $emoji } isn't a known emoji
apps-emoji-no-wl-copy = I couldn't find wl-copy: install wl-clipboard
apps-emoji-run-failed = couldn't run { $program }: { $error }
apps-emoji-clipboard-write-failed = couldn't write to the clipboard
apps-emoji-clipboard-write-error = couldn't write to the clipboard: { $error }
apps-emoji-copy-failed = { $program } couldn't copy to the clipboard
apps-emoji-typed-not-copied = it was typed into the window, but it couldn't be copied to the clipboard
# $reason is what wtype said (in wtype's own language).
apps-emoji-type-failed-copied = couldn't type the emoji into the window: { $reason }; the emoji was copied: paste it with Ctrl+V
apps-emoji-no-wtype-copied = I couldn't find wtype: install it to paste the emoji straight into the window; the emoji was copied: paste it with Ctrl+V
apps-emoji-wtype-failed = wtype exited with an error
apps-emoji-wtype-timeout = wtype didn't respond

## Privileged AUR helper

apps-broker-empty-request = empty request
apps-broker-request-not-allowed = { $request } isn't an allowed request
apps-broker-invalid-package-names = the package names aren't valid
apps-broker-path-without-folder = path without a folder
apps-broker-unsafe-folder = { $path } must be a folder owned by the user who authorized, with no write permission for others
apps-broker-incomplete-response = the helper didn't finish its response

## Launcher

apps-launcher-no-emoji-font = No emoji font is installed (for example noto-fonts-emoji): they show up as boxes.
apps-launcher-packages-unavailable = Package search isn't available.
apps-launcher-no-windows = No open windows match.
# $key is the configuration key that turns it on.
apps-launcher-files-disabled = File search is turned off ({ $key }).
apps-launcher-files-indexing = Indexing files…
apps-launcher-files-too-short = Type at least two letters to search for files.
apps-launcher-files-none = No files found.
apps-launcher-command-empty = Type a command to run it.
apps-launcher-command-title = Run: { $command }
apps-launcher-command-in-terminal = in a terminal
apps-launcher-command-in-background = in the background
apps-launcher-window-app-workspace = { $app_id } · workspace { $workspace }
apps-launcher-window-workspace = workspace { $workspace }
apps-launcher-tag-installed = installed
apps-launcher-tag-repo = Repo

## Packages: search

apps-packages-query-too-short = Type a package name (at least two letters).
apps-packages-no-manager-or-flatpak = I couldn't find a package manager that foo supports (pacman, apt, dnf, zypper or flatpak).
apps-packages-query-failed = Couldn't query { $manager }.
apps-packages-query-manager-failed = Couldn't query the package manager.
apps-packages-query-aur-failed = Couldn't query the AUR.
apps-packages-query-flatpak-failed = Couldn't query Flatpak.
apps-packages-aur-unavailable = The AUR isn't available (yay or paru is missing).

## Packages: where to install from

apps-packages-aur-and-flatpak = { $aur } and { $flatpak } can't be combined
apps-packages-aur-only-arch = the AUR only exists on Arch Linux and its derivatives
apps-packages-no-flatpak = I couldn't find flatpak
apps-packages-no-manager = I couldn't find a package manager that foo supports (pacman, apt, dnf or zypper)

## Packages: installing (notifications and terminal)

apps-install-installing-title = Installing { $name }…
apps-install-may-ask-password = It may ask for your password.
apps-install-installed-title = { $name } installed
apps-install-done = Done.
apps-install-done-aur = Installed from the AUR (without reviewing the PKGBUILD).
apps-install-failed-title = Couldn't install { $name }
apps-install-see-log = Check the log: { $path }
apps-install-not-authorized = The installation wasn't authorized.
apps-install-authorization-timeout = The authorization timed out.
apps-install-aur-needs-helper = Installing from the AUR needs yay or paru.
apps-install-done-press-enter = Done. Press Enter to close.
apps-install-press-enter = Press Enter to close.
