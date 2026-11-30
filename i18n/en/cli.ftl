# Textos de cli (ver la tabla de la skill foo-i18n).
# Texts for cli (see the foo-i18n skill table).

## Help (`foo help`). Each command: the first line is how to type it; the rest, what it does.
## The code aligns the columns: no need to count spaces.

cli-help-title = foo — Wayland shell for Niri and Hyprland
cli-help-usage-title = USAGE:
cli-help-usage = foo <command> [--json]
cli-help-commands-title = COMMANDS:
cli-help-options-title = OPTIONS:
cli-help-variables-title = VARIABLES:
cli-help-exit-codes-title = EXIT CODES:
cli-help-exit-codes = 0 ok · 1 error · 2 wrong usage · 3 no supported compositor
cli-help-option-json =
    -j, --json
    JSON output (also with FOO_JSON=1)
cli-help-variable-compositor =
    FOO_COMPOSITOR=niri|hyprland|umbriel
    Forces the compositor instead of detecting it
cli-help-status =
    status
    Focused compositor, monitor, workspace and window
cli-help-outputs =
    outputs
    List of monitors
cli-help-workspaces =
    workspaces
    List of workspaces
cli-help-windows =
    windows
    List of windows
cli-help-snapshot =
    snapshot
    Full state (always JSON)
cli-help-events =
    events
    Normalized events, one JSON per line (Ctrl+C to stop)
cli-help-focus-workspace =
    focus workspace <ref>
    Focuses a workspace: 3 | id:17 | name:web
cli-help-focus-window =
    focus window <id>
    Focuses a window (the id comes from `foo windows`); switches workspace if needed
cli-help-config =
    config
    Shows the foo configuration
cli-help-config-get =
    config get <key>
    Value of a key (for example bar.style)
cli-help-config-set =
    config set <key> <value>
    Changes a key and saves the file
cli-help-config-path =
    config path
    Path of the configuration file
cli-help-agent-set =
    agent set <state> [--activity KIND --target WHAT] [--agent NAME] [--session ID] [--parent ID]
    Reports what an agent is doing (hello, idle, thinking, reading, building, running, browsing,
    delegating, waiting, done, error, bye); the foodies show it (needs food)
cli-help-agent-clear =
    agent clear [--agent NAME] [--session ID]
    Clears one session, an agent's sessions or all of them
cli-help-agent-status =
    agent status
    State of the agents and their sessions (needs food)
cli-help-agent-hook =
    agent hook claude
    Translates a Claude Code hook (JSON on stdin); always exits with 0
cli-help-agent-install-hooks =
    agent install-hooks [--dry-run] [--settings PATH]
    Adds the foodies' hooks to Claude Code's settings.json (keeps a backup
    copy in .foo-backup; --dry-run only shows what it would do; needs `foo` on the PATH)
cli-help-notify-list =
    notify list
    The stored notifications, newest first (needs food)
cli-help-notify-send =
    notify send <summary> [body] [options]
    Sends a notification and prints its number (--replace updates it, for example
    to move a progress bar forward). Options: --app NAME, --icon ICON,
    --urgency low|normal|critical, --timeout MS, --action KEY=TEXT (can be repeated),
    --transient, --resident, --progress 0-100, --replace ID, --sound NAME, --action-icons
cli-help-notify-dismiss =
    notify dismiss <id>
    Dismisses a notification (if it doesn't exist, it's not an error)
cli-help-notify-clear =
    notify clear
    Dismisses all of them
cli-help-notify-dnd =
    notify dnd [on|off|toggle]
    Do not disturb: non-critical ones are not shown (without an argument, the state)
cli-help-notify-action =
    notify action <id> <key>
    Presses the <key> button of a notification
cli-help-notify-hold =
    notify hold <id> | release <id>
    Pauses or resumes a card's expiry (what hovering the mouse over it does)
cli-help-system =
    system
    Audio, network, Bluetooth and battery (always JSON)
cli-help-battery =
    battery
    Battery charge, state and time left
cli-help-apps =
    apps [text] [--limit N]
    Installed applications; with text, the matching ones (best first)
cli-help-launch =
    launch <application>
    Launches an application by identifier or name
cli-help-settings =
    settings [tab]
    Opens the settings window (bar, theme, wallpaper, launcher, notifications,
    foodies, system, animations); also settings close|toggle (needs food and the UI)
cli-help-launcher =
    launcher toggle|open|close
    Opens or closes the launcher (needs food and the UI)
cli-help-launcher-search =
    launcher search <text> [--limit N] [--tab apps|windows|files|emoji|packages]
    Searches like the launcher: applications and windows (or the given tab); with the
    prefix `w ` windows, `f ` files, `e ` emojis, `p ` packages, `>` command (needs food)
cli-help-emoji-search =
    emoji search <text> [--limit N]
    Searches emojis by name or keyword (Spanish and English)
cli-help-emoji-copy =
    emoji copy <emoji>
    Copies an emoji to the clipboard (with wl-copy)
cli-help-emoji-paste =
    emoji paste <emoji>
    Copies an emoji and types it into the focused window (with wtype) after 200 ms,
    so the launcher can give focus back (FOO_PASTE_DELAY_MS changes it). If it can't
    be typed, it stays copied
cli-help-package-search =
    package search <text> [--limit N]
    Searches packages in the distribution's repositories (pacman, apt, dnf or zypper),
    in the AUR (Arch) and in Flatpak, whichever are installed
cli-help-package-install =
    package install [--aur|--flatpak] [--terminal] <name>
    Installs a package in the background, without asking: it asks for the password with
    pkexec and reports with notifications (the log stays in foo's state; from the AUR it
    asks for 2 passwords instead of 5 if foo is installed in a root-owned place; Flatpak
    asks polkit for authorization). Without a flag it's from the distribution's manager;
    --aur and --flatpak are from those sources. With --terminal it runs in a terminal,
    where everything can be seen (with --aur, the PKGBUILD too)
cli-help-package-info =
    package info [--flatpak] <name>
    Information about an installed package, in a terminal
cli-help-open =
    open <path>
    Opens a file or folder with the matching application
cli-help-terminal =
    terminal
    Opens a terminal (the one in launcher.terminal, $TERMINAL or the first one found)
cli-help-files =
    files [folder]
    Opens the file manager in a folder (the home folder by default)
cli-help-run =
    run [--terminal] <command>
    Runs a shell command, detached; with --terminal, inside a terminal
cli-help-volume =
    volume
    Volume and mute of the audio output
cli-help-volume-set =
    volume set <0-150>
    Sets the volume in percent
cli-help-volume-step =
    volume up|down [N]
    Raises or lowers the volume (5 points by default)
cli-help-volume-mute = volume mute|unmute|toggle-mute
cli-help-brightness =
    brightness
    Screen brightness (if the machine has an adjustable one)
cli-help-brightness-set =
    brightness set <1-100>
    Sets the brightness in percent (never below 1 %: the screen doesn't turn off)
cli-help-brightness-step =
    brightness up|down [N]
    Raises or lowers the brightness (5 points by default)
cli-help-brightness-displays =
    brightness displays
    External monitors with brightness adjustable over DDC/CI (needs ddcutil; slow)
cli-help-brightness-display =
    brightness set|up|down ... --display <n>
    The same, on an external monitor (the number from `brightness displays`)
cli-help-skills =
    skills [list]
    foo's skills and where each agent reads them (claude-code, opencode, codex, gemini-cli)
cli-help-skills-sync =
    skills sync [--agent a,b]
    Links foo's skills into those agents (without --agent, into the ones already in use)
cli-help-power =
    power
    Opens the power off, restart, suspend and log out window (needs food and the UI)
cli-help-power-menu = power menu [open|close|toggle]
cli-help-power-now =
    power off|reboot|suspend|logout
    Does it right away, without asking (power off and restart with systemctl, log out with loginctl)
cli-help-welcome =
    welcome [open|close|toggle]
    The animated welcome (the UI shows it on its own the first time; needs food and the UI)
cli-help-welcome-check =
    welcome check|reset
    check: says `first-run` the first time and `seen` afterwards; reset: shows it again
cli-help-theme =
    theme
    Color theme in use (and which colors were overridden)
cli-help-theme-list =
    theme list
    The available themes (foo's and the ones in ~/.config/foo/themes)
cli-help-theme-set =
    theme set <name>
    Picks a theme
cli-help-theme-color =
    theme color <color> <#rrggbb|reset>
    Overrides a single color (base, surface, accent, text, dim, danger)
cli-help-theme-auto =
    theme auto [on|off]
    Takes the colors from the wallpaper (with matugen) instead of a theme
cli-help-theme-mode =
    theme mode dark|light|auto
    Light or dark for the colors taken from the wallpaper
cli-help-theme-font =
    theme font [<family>|reset]
    The UI font (Adwaita Mono by default today)
cli-help-theme-reset =
    theme reset
    Goes back to foo's theme with no overridden colors
cli-help-theme-radius =
    theme radius [<px>]
    The rounding of window corners (0 to 32; niri applies it)
cli-help-theme-export =
    theme export
    Writes the colors for niri (active window border) and Zen Browser now
cli-help-bar =
    bar [layout]
    Which modules go in the bar (start, center, end) and which are hidden
cli-help-bar-modules =
    bar modules
    All the bar modules and where each one is
cli-help-bar-move =
    bar move <module> <start|center|end|hidden> [position]
    Moves a module (position from 1; hidden hides it)
cli-help-bar-reset =
    bar reset
    Goes back to the default order
cli-help-calendar =
    calendar [YYYY-MM|MM]
    The month's calendar (today in brackets); week per calendar.week_start
cli-help-calendar-events =
    calendar events [--from DATE] [--to DATE]
    The events (own and from the .ics files); by default, the next 30 days
cli-help-calendar-add =
    calendar add <title> [--date DATE] [--time HH:MM] [--repeat daily|weekly|monthly|yearly]
    Adds an own event and prints its number (DATE: YYYY-MM-DD, today or tomorrow)
cli-help-calendar-edit =
    calendar edit <id> [--title T] [--date D] [--time HH:MM|--allday] [--end HH:MM] [--place P] [--notes N] [--repeat R]
    Changes an own event (an empty value clears the field)
cli-help-calendar-remove =
    calendar remove <id>
    Removes an own event
cli-help-stats =
    stats
    CPU usage (total, per core and load) and memory and swap usage (measures for half a second)
cli-help-wallpaper =
    wallpaper
    State of the wallpaper foo draws
cli-help-wallpaper-set =
    wallpaper set <image or folder>
    Sets that wallpaper (and turns it on)
cli-help-wallpaper-step =
    wallpaper next|previous|random
    Switches to another image in the folder
cli-help-wallpaper-monitor =
    wallpaper set <file or folder> | next | previous | random [--monitor NAME]
    A wallpaper of its own for a monitor (without --monitor, the one for all); unset removes it
cli-help-wallpaper-auto =
    wallpaper auto <minutes|off> [--order sequential|random]
    Changes the wallpaper on its own every so often (food does it)
cli-help-wallpaper-toggle =
    wallpaper on|off
    Turns foo's wallpaper on or off
cli-help-wallpaper-list =
    wallpaper list
    The images in the wallpaper folder, with the current one marked
cli-help-wallpaper-picker =
    wallpaper picker [open|close|toggle]
    The wallpaper picker (thumbnails, search, keyboard; needs food and the UI)
cli-help-media =
    media [players]
    What's playing in the music and video players (MPRIS)
cli-help-media-control =
    media play|pause|play-pause|stop|next|previous [--player NAME]
    Controls the active player (the one playing) or the named one
cli-help-media-seek =
    media seek <seconds> [--player NAME]
    Moves the track forward (or, with a minus sign, back)
cli-help-media-position =
    media position <seconds> [--player NAME]
    Jumps to that point of the track
cli-help-media-modes =
    media shuffle on|off|toggle | repeat none|track|playlist|cycle [--player NAME]
    Shuffle and repeat
cli-help-media-volume =
    media volume <0-100|+N|-N> [--player NAME]
    Player volume (not the system one)
cli-help-media-raise =
    media raise [--player NAME]
    Brings the player window to the front
cli-help-network =
    network
    Connection in use
cli-help-network-wifi-toggle =
    network wifi on|off
    Turns the Wi-Fi radio on or off
cli-help-network-wifi-list =
    network wifi list
    Wi-Fi networks in sight (the ones the system already knows about)
cli-help-network-wifi-scan =
    network wifi scan
    The same, but requests a new scan (takes a few seconds)
cli-help-network-wifi-connect =
    network wifi connect <network> [--password-stdin]
    Connects to a network; the password is read from standard input
cli-help-network-wifi-disconnect =
    network wifi disconnect
    Disconnects from Wi-Fi without turning the radio off
cli-help-bluetooth =
    bluetooth
    Bluetooth state and connected devices
cli-help-bluetooth-toggle =
    bluetooth on|off
    Turns the adapter on or off (turning it off drops the connections)
cli-help-bluetooth-devices =
    bluetooth devices
    Paired devices
cli-help-bluetooth-connect = bluetooth connect|disconnect <name|address>
cli-help-bluetooth-scan =
    bluetooth scan [--seconds N]
    Looks for nearby devices (10 s by default) and lists them
cli-help-bluetooth-pair =
    bluetooth pair <name|address> [--pin <code>]
    Pairs a device seen in a recent scan
cli-help-bluetooth-forget =
    bluetooth forget <name|address>
    Forgets a paired device
cli-help-version =
    version
    foo version
cli-help-help =
    help
    This help

## General errors and notices

cli-try-help = try `foo help`
cli-unknown-command = unknown command: { $command }
cli-unknown-option = unknown option: { $option }
cli-option-missing-value = { $option } needs a value
cli-limit-invalid = --limit needs a number greater than 0
cli-food-not-running = food is not running (there's nothing at { $path })
cli-food-unreachable = couldn't talk to food: { $error }
cli-food-no-reply = food didn't reply: { $error }
cli-food-bad-reply = invalid reply from food: { $error }
cli-file-remove-failed = couldn't delete { $path }: { $error }
cli-dir-create-failed = couldn't create { $path }: { $error }
cli-file-write-failed = couldn't write { $path }: { $error }
cli-auto-colors-failed = the automatic colors couldn't be generated: { $error }

## Compositor: status, workspaces, focus

cli-focus-missing-workspace = missing the workspace: foo focus workspace <ref>
cli-focus-window-id-invalid = the window id has to be a number (got { $value })
cli-focus-missing-window = missing the window: foo focus window <id>
cli-workspaces-windows = { $count ->
    [one] 1 window
   *[other] { $count } windows
}
cli-status-compositor = compositor
cli-status-output = monitor
cli-status-workspace = workspace
cli-status-window = window
cli-status-workspace-value = { $count ->
    [one] { $name } (1 window)
   *[other] { $name } ({ $count } windows)
}

## Configuration

cli-config-unknown-key = unknown key: { $key }
cli-config-usage = usage: foo config [get <key> | set <key> <value> | path]

## Applications, launcher, emojis and packages

cli-launch-usage = usage: foo launch <application>
cli-settings-usage = usage: foo settings [open|close|toggle] [tab]
cli-settings-unknown-tab = there's no «{ $tab }» tab in the settings (there are: { $tabs })
cli-launcher-tab-invalid = --tab has to be apps, windows, files, emoji or packages
cli-launcher-usage = usage: foo launcher toggle|open|close|search <text>
cli-emoji-usage = usage: foo emoji search <text> | copy <emoji> | paste <emoji>
cli-package-installed = [installed]
cli-package-install-usage = usage: foo package install [--aur|--flatpak] [--terminal] <name>
cli-package-info-usage = usage: foo package info [--flatpak] <name>
cli-package-usage = usage: foo package search <text> | install [--aur|--flatpak] [--terminal] <name> | info [--flatpak] <name>
cli-package-invalid-name = { $name } is not a valid package name
cli-package-broker-unreachable = couldn't talk to the helper: { $error }
cli-package-broker-needs-pkexec = the helper is only used through pkexec
cli-package-broker-socket-relative = the socket has to be an absolute path
cli-package-broker-failed = the helper failed: { $error }
cli-pkexec-failed = couldn't run pkexec: { $error }
cli-open-usage = usage: foo open <path>

## System: battery, volume, brightness, network and Bluetooth

cli-battery-none = no battery
cli-battery-usage = usage: foo battery
cli-battery-status = { $percent }% { $state ->
    [charging] charging
    [discharging] discharging
    [full] full
    [idle] plugged in, not charging
   *[unknown] unknown state
}
cli-battery-status-to-full = { $percent }% charging, { $time } until full
cli-battery-status-left = { $percent }% { $state ->
    [charging] charging
    [discharging] discharging
    [full] full
    [idle] plugged in, not charging
   *[unknown] unknown state
}, { $time } left
cli-duration-hours-minutes = { $hours } h { $minutes } min
cli-duration-minutes = { $minutes } min
cli-volume-invalid = the volume has to be a number from 0 to 150 (got { $value })
cli-volume-unavailable = audio not available
cli-volume-status = { $volume }% { $device }
cli-volume-status-muted = { $volume }% (muted) { $device }
cli-volume-usage = usage: foo volume [set <0-150> | up|down [N] | mute | unmute | toggle-mute]
cli-step-invalid = the step has to be a number from 1 to 100 (got { $value })
cli-brightness-invalid = the brightness has to be a number from 1 to 100 (got { $value })
cli-brightness-no-displays = no external monitors with adjustable brightness
cli-brightness-display-invalid = --display needs a monitor number (from `foo brightness displays`), got { $value }
cli-brightness-display-usage = usage: foo brightness set <1-100> | up|down [N]  --display <monitor>
cli-brightness-unavailable = brightness not available
cli-brightness-usage = usage: foo brightness [set <1-100> | up|down [N] | displays] [--display <n>]
cli-wifi-password-unreadable = couldn't read the password
cli-wifi-open = open
cli-wifi-saved = (saved)
cli-network-usage = usage: foo network [wifi on|off|list|scan|connect <network>|disconnect]
cli-network-unavailable = network not available
cli-network-active = { $kind } { $name } ({ $device }) connectivity: { $connectivity }
cli-network-active-signal = { $kind } { $name } ({ $device }) connectivity: { $connectivity }, signal { $signal }%
cli-network-disconnected = { $wifi ->
    [on] not connected (wifi on)
   *[off] not connected (wifi off)
}
cli-bluetooth-seconds-invalid = --seconds has to be a number from 1 to 60
cli-bluetooth-scan-usage = usage: foo bluetooth scan [--seconds N]
cli-bluetooth-scan-none = no new devices found (is it in pairing mode?)
cli-bluetooth-pair-usage = usage: foo bluetooth pair <device> [--pin <code>]
cli-bluetooth-usage = usage: foo bluetooth [on | off | devices | scan | pair | forget | connect <device> | disconnect <device>]
cli-bluetooth-unavailable = bluetooth not available
cli-bluetooth-off = bluetooth off
cli-bluetooth-no-devices = bluetooth on, no devices connected

## Agents (`foo agent`)

cli-agent-usage = usage: foo agent set <state> [--agent NAME] [--session ID] [--activity KIND --target WHAT] [--parent ID] [--project NAME] | clear [--agent NAME] [--session ID] | status | hook claude | install-hooks [--settings PATH] [--dry-run]
cli-agent-activity-needs-target = `--activity` and `--target` go together (for example `--activity editing --target main.rs`)
cli-agent-hook-unknown = unknown hook: { $hook } (the only one is `claude`)
cli-agent-not-on-path = warning: `foo` is not on the PATH, so the hooks won't be able to tell the foodies anything. Put it in a directory on the PATH (for example `ln -s "$(command -v foo || echo PATH/TO/foo)" ~/.local/bin/foo`).
cli-agent-hooks-already-installed = The foodies' hooks were already installed in { $path }.
cli-agent-hooks-dry-run = Hooks would be added to { $events } in { $path } (nothing was written).
cli-agent-hooks-installed = Foodies' hooks installed in { $path }: { $events }.
cli-agent-hooks-backup = Copy of the original file: { $path }

## Bar (`foo bar`)

cli-bar-usage = usage: foo bar [layout | modules | move <module> <start|center|end|hidden> [position] | reset]
cli-bar-position-invalid = the position is a number from 1 (got { $value })
cli-bar-section-start = start
cli-bar-section-center = center
cli-bar-section-end = end
cli-bar-section-hidden = hidden
cli-bar-section-invalid = «{ $section }» is not a part of the bar (start, center, end or hidden)

## Calendar and stats (`foo calendar`, `foo stats`)

cli-calendar-usage = usage: foo calendar [YYYY-MM | MM] | foo calendar events [--from DATE] [--to DATE] | foo calendar add <title> [--date DATE] [--time HH:MM] [--end HH:MM] [--place PLACE] [--notes TEXT] [--repeat daily|weekly|monthly|yearly] | foo calendar edit <id> [--title T] [--date DATE] [--time HH:MM|--allday] [--end HH:MM] [--place P] [--notes N] [--repeat R] | foo calendar remove <id> | foo stats [--processes]   (DATE: YYYY-MM-DD, today or tomorrow)
cli-calendar-month-invalid = the month has to be YYYY-MM or MM (got { $value }); { $usage }
cli-calendar-title = { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
} { $year }
# $day: 1 is Monday and 7 Sunday. Two letters, so the grid stays aligned.
cli-calendar-weekday = { $day ->
    [1] Mo
    [2] Tu
    [3] We
    [4] Th
    [5] Fr
    [6] Sa
   *[7] Su
}
cli-calendar-date-invalid = the date is YYYY-MM-DD, today or tomorrow (got { $value })
cli-calendar-repeat-invalid = --repeat is daily, weekly, monthly or yearly (got { $value })
cli-calendar-repeat-invalid-edit = --repeat is none, daily, weekly, monthly or yearly (got { $value })
cli-calendar-ics-read-only = that event comes from an .ics file and isn't changed here
cli-calendar-ics-read-only-remove = that event comes from an .ics file and isn't changed here: delete it in the program that created it
cli-calendar-event-not-found = there's no own event with number { $id } (check `foo calendar events`)
cli-calendar-range-invalid = the range has to be from 1 to 400 days
cli-calendar-no-events = no events from { $from } to { $to }
cli-calendar-repeat-daily = [every day]
cli-calendar-repeat-weekly = [every week]
cli-calendar-repeat-monthly = [every month]
cli-calendar-repeat-yearly = [every year]
cli-calendar-all-day = all day
cli-stats-proc-unreadable = couldn't read /proc (another platform?)
cli-stats-label-cpu = cpu
cli-stats-label-cores = cores
cli-stats-label-memory = memory
cli-stats-label-swap = swap
cli-stats-label-temperature = temperature
cli-stats-cpu = { $percent }%  (load { $load1 } { $load5 } { $load15 })
cli-stats-memory = { $used } of { $total } GiB  ({ $percent }%)
cli-stats-temperature-cpu = { $celsius } °C (processor)
cli-stats-temperature-gpu = { $celsius } °C (graphics card)
cli-stats-top-cpu = most CPU:
cli-stats-top-memory = most memory:

## Music and video (`foo media`)

cli-media-usage = usage: foo media [players] | play | pause | play-pause | stop | next | previous | seek <seconds> | position <seconds> | shuffle on|off|toggle | repeat none|track|playlist|cycle | volume <0-100|+N|-N> | raise (all accept --player NAME)
cli-media-player-missing = --player needs the name of a player
cli-media-position-negative = the position can't be negative
cli-media-volume-invalid = the volume has to be a number from 0 to 100 (or +N, -N), got { $value }
cli-media-volume-negative = the volume can't be negative
cli-media-seconds-invalid = the seconds have to be a number (for example 10 or -5), got { $value }
cli-media-no-answer = the players don't answer
cli-media-untitled = (untitled)
cli-media-no-players = no players
cli-media-state = { $state ->
    [playing] playing
    [paused] paused
   *[stopped] stopped
}
cli-media-status = { $state ->
    [playing] playing
    [paused] paused
   *[stopped] stopped
}: { $title }  ({ $player })
cli-media-also = also: { $player } ({ $state ->
    [playing] playing
    [paused] paused
   *[stopped] stopped
})
cli-media-shuffle = { $on ->
    [yes] shuffle on
   *[no] shuffle off
}
cli-media-repeat = { $mode ->
    [track] repeat track
    [playlist] repeat playlist
   *[none] repeat off
}
cli-media-volume = volume { $percent }%

## Notifications (`foo notify`)

cli-notify-usage = usage: foo notify list | send <summary> [body] [--app NAME] [--icon ICON] [--urgency low|normal|critical] [--timeout MS] [--action KEY=TEXT]... [--transient] [--resident] [--progress 0-100] [--replace ID] [--sound NAME] [--action-icons] | dismiss <id> | clear | dnd [on|off|toggle] | action <id> <key> | hold <id> | release <id>
cli-notify-id-invalid = { $value } is not a notification identifier (a number)
cli-notify-inactive = (foo's notifications are not active: { $reason })
cli-notify-dnd-on = (do not disturb on)
cli-notify-urgency-critical = [critical]
cli-notify-urgency-low = [low]
cli-notify-on-screen = (on screen)
cli-notify-empty = (no notifications)
cli-notify-timeout-invalid = --timeout needs milliseconds, got { $value }
cli-notify-action-invalid = --action needs KEY=TEXT, got { $value }
cli-notify-progress-invalid = --progress needs a number from 0 to 100, got { $value }
cli-notify-missing-summary = missing the summary: foo notify send <summary> [body]
cli-notify-too-many-words = too many words: the body goes in quotes
cli-notify-dnd-invalid = { $value } is not on, off or toggle

## Power (`foo power`)

cli-power-usage = usage: foo power [menu [open|close|toggle]] | off | reboot | suspend | logout
cli-power-no-session = I don't know which session to close ($XDG_SESSION_ID is missing)
cli-power-run-failed = couldn't run `{ $program }`: { $error }
cli-power-command-failed = `{ $command }` exited with an error ({ $code }): you may not have permission for this
cli-power-command-killed = `{ $command }` was ended by a signal: you may not have permission for this

## Skills (`foo skills`)

cli-skills-usage = usage: foo skills [list] | sync [--agent claude-code,opencode,codex,gemini-cli]
cli-skills-source = skills folder: { $path }
cli-skills-none = (no skills yet)
cli-skills-agent-unused = (not in use yet)
cli-skills-linked = linked { $name }
cli-skills-skipped = left { $name } alone: something with that name already exists
cli-skills-pruned = deleted { $name } (it's no longer in foo)
cli-skills-no-changes = no changes (there are no skills in { $path } or no agent that reads them)
cli-skills-some-failed = not all the skills could be linked

## Themes (`foo theme`)

cli-theme-usage = usage: foo theme [list | set <name> | color <color> <#rrggbb|reset> | auto [on|off] | mode dark|light|auto | font [<family>|reset] | radius [<px>] | export | reset]
cli-theme-color-invalid = «{ $key }» is not a color (there are: { $keys })
cli-theme-export-unchanged = no changes: the files already had these colors
cli-theme-export-written = wrote { $file }
cli-theme-export-write-failed = couldn't write { $error }
cli-theme-export-some-failed = not all the files could be written
cli-theme-from-wallpaper = { $name } (colors from { $image })
cli-theme-font = font { $font }
cli-theme-overridden = (overridden)
cli-theme-fallback = using foo's theme because: { $error }
cli-theme-custom = (custom)

## Wallpaper (`foo wallpaper`)

cli-wallpaper-usage = usage: foo wallpaper [set <file or folder> | next | previous | random | unset] [--monitor NAME] | on | off | auto <minutes|off> [--order sequential|random] | list [--colors] | favorite <image> | unfavorite <image> | favorites | picker [open|close|toggle]
cli-wallpaper-monitor-invalid = --monitor needs the name of a monitor (for example DP-4)
cli-wallpaper-open-failed = couldn't open { $path }: { $error }
cli-wallpaper-folder-empty = { $path } has no images or videos ({ $formats })
cli-wallpaper-not-usable = { $path } is not a wallpaper I can use (formats: { $formats })
cli-wallpaper-no-favorites = no favorites (mark one with `foo wallpaper favorite <image>` or with Ctrl+F in the picker)
cli-wallpaper-unset-needs-monitor = unset needs --monitor NAME
cli-wallpaper-monitor-has-none = the monitor «{ $monitor }» doesn't have a wallpaper of its own
cli-wallpaper-no-folder = there's no wallpaper folder (try `foo wallpaper set <folder>`)
cli-wallpaper-no-images = { $path } has no images
cli-wallpaper-minutes-invalid = the minutes are a number from 1 to 1440 (or off), got { $value }
cli-wallpaper-order-invalid = --order is sequential or random, got { $value }
cli-wallpaper-list-empty = no images or videos (folder: { $path })
cli-wallpaper-list-empty-no-folder = no images or videos (there's no wallpaper folder)
cli-wallpaper-kind-animated = [animated]
cli-wallpaper-kind-video = [video]
cli-wallpaper-enabled = on
cli-wallpaper-disabled = off (foo doesn't draw the wallpaper)
cli-wallpaper-none = (none)
cli-wallpaper-label-image = image
cli-wallpaper-label-folder = folder
cli-wallpaper-label-fit = fit
cli-wallpaper-label-changes = changes
cli-wallpaper-label-colors = colors
cli-wallpaper-interval = { $order ->
    [random] every { $minutes } min, at random
   *[sequential] every { $minutes } min, in order
}
cli-wallpaper-interval-manual = only when asked
cli-wallpaper-colors-auto = taken from the wallpaper
cli-wallpaper-colors-theme = from the theme

## Welcome (`foo welcome`)

cli-welcome-usage = usage: foo welcome [open|close|toggle] | check | reset
cli-welcome-reset-done = the welcome will show again the next time the shell starts
