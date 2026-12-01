# Texts for shell (see the foo-i18n skill table).

## Bar

bar-status-offline = food offline
# The workspace's full name and how many windows it has (pill tooltip).
bar-workspace-tooltip = { $name } · { $count ->
    [one] 1 window
   *[other] { $count } windows
}
# Remaining battery time.
bar-duration-hours = { $hours } h { $minutes } min
bar-duration-minutes = { $minutes } min
# The battery pill: the percentage and the remaining time (bar-duration-*).
bar-battery-with-time = { $percent }% · { $time }
bar-network-none = No network
bar-network-ethernet = Ethernet
bar-wifi-name = Wi-Fi

## Music

media-untitled = (untitled)
# The player and its state (state: playing, paused or stopped).
media-player-status = { $player } · { $state ->
    [playing] playing
    [paused] paused
   *[other] stopped
}

## Volume and brightness popup

osd-muted = muted
# The active layout, for example “Spanish (ES)”.
osd-keyboard = Keyboard: { $layout }
osd-caps-on = Caps Lock on
osd-caps-off = Caps Lock off

## Power menu

power-title = Power menu
power-subtitle = { $user }@{ $host } · up { $uptime }
power-uptime-minutes = { $minutes } min
power-uptime-hours = { $hours } h { $minutes } min
power-uptime-days = { $days } d { $hours } h
power-lock = Lock
power-suspend = Suspend
power-hibernate = Hibernate
power-hibernate-unavailable = This computer can't hibernate
power-logout = Log out
power-reboot = Restart
power-off = Shut down
# Each action's key: one letter, its initial in this language. They have to match `power-hints`.
power-key-lock = L
power-key-suspend = S
power-key-hibernate = H
power-key-logout = O
power-key-reboot = R
power-key-off = P
power-hints = Shortcuts: L · S · H · O · R · P — Esc to close
power-confirm-title-hibernate = Hibernate the computer?
power-confirm-body-hibernate = Everything is saved to disk and it powers off automatically in { $seconds } s.
power-confirm-cta-hibernate = Hibernate
power-confirm-title-logout = Log out?
power-confirm-body-logout = All your apps will close automatically in { $seconds } s.
power-confirm-cta-logout = Log out
power-confirm-title-reboot = Restart the computer?
power-confirm-body-reboot = The computer will restart automatically in { $seconds } s.
power-confirm-cta-reboot = Restart
power-confirm-title-off = Shut down the computer?
power-confirm-body-off = The computer will shut down automatically in { $seconds } s.
power-confirm-cta-off = Shut down now
power-running-lock = Locking the session…
power-running-suspend = Suspending…
power-running-hibernate = Hibernating…
power-running-logout = Logging out…
power-running-reboot = Restarting…
power-running-off = Shutting down…
power-back = Back to the menu

## Notifications (cards)

notifications-group-collapse = Show less from { $app }
notifications-group-more = { $count ->
    [one] and 1 more from { $app }
   *[other] and { $count } more from { $app }
}
notifications-group-dismiss-all = Dismiss all
notifications-close = Close

## Authorization request (polkit)

polkit-title = Authorization required
polkit-password-prompt = Password:
polkit-wrong-password = Wrong password. Try again.
polkit-authorize = Authorize

## Notifications menu

notifications-title = Notifications
notifications-dnd = Do not disturb
notifications-center-empty = No notifications
notifications-dismiss = Dismiss
notifications-clear-all = Clear all
# How long ago a notification arrived.
notifications-time-now = now
notifications-time-minutes = { $minutes } min ago
notifications-time-hours = { $hours } h ago
notifications-time-days = { $days ->
    [one] yesterday
   *[other] { $days } days ago
}

## Quick settings, Wi-Fi and Bluetooth

bar-quick-all-settings = All settings…
bar-quick-off = Off
bar-quick-on = On
bar-quick-enabled = On
bar-quick-disabled = Off
bar-quick-disconnected = Not connected
bar-quick-nothing = There is nothing to adjust on this machine.
# The scan button for networks or devices while it scans.
bar-scan-busy = Searching…
bar-wifi-connected-to = Connected to { $network }
bar-wifi-turn-on = Turn Wi-Fi on to see the networks.
bar-wifi-connecting = connecting…
bar-wifi-status-connected = connected
bar-wifi-status-saved = saved
# A password-protected network that has not been used yet.
bar-wifi-status-secured = secured
bar-wifi-scanning = Searching for networks…
bar-wifi-none-found = No networks found.
bar-wifi-password-for = Password for { $network }
bar-wifi-password-hints = Enter to connect · Esc to cancel
bar-wifi-scan = Scan for networks
bar-bluetooth-name = Bluetooth
bar-bluetooth-connected-count = { $count ->
    [one] 1 connected
   *[other] { $count } connected
}
bar-bluetooth-turn-on = Turn Bluetooth on to see your devices.
bar-bluetooth-forget = forget?
bar-bluetooth-connecting = connecting…
bar-bluetooth-disconnecting = disconnecting…
bar-bluetooth-status-connected = connected
bar-bluetooth-no-paired = No paired devices.
bar-bluetooth-nearby = Nearby
bar-bluetooth-pairing = pairing…
# How close a device is (from its signal).
bar-bluetooth-near = near
bar-bluetooth-midway = midway
bar-bluetooth-far = far
bar-bluetooth-pin-hint = This device asks for a PIN. It is usually 0000 or 1234.
bar-bluetooth-pin-hints = Enter to pair · Esc to cancel
bar-bluetooth-scanning-hint = Searching… Put the device in pairing mode.
bar-bluetooth-scan = Scan for devices

## Calendar

# The month title: the month name (already in the chosen language) and the year.
calendar-month-title = { $month } { $year }
calendar-today = Today
calendar-view-month = Month
calendar-view-agenda = Agenda
calendar-agenda-empty = No events in the next 30 days
# An event with no time (lasts all day). It goes in a narrow column.
calendar-all-day = all day
calendar-day-no-events = { $day } · no events
calendar-more-events = { $count ->
    [one] and 1 more (foo calendar events)
   *[other] and { $count } more (foo calendar events)
}
calendar-input-editing = Editing… (Esc cancels)
calendar-input-placeholder = Add… (18:30-19:30 Meeting @ place)

## Resources (CPU, memory and temperature)

stats-cpu-title = Processor
stats-cpu-total = Total
# The cores and the load average (load: three numbers, already formatted).
stats-cpu-summary = { $cores ->
    [one] 1 core
   *[other] { $cores } cores
} · load { $load }
stats-memory-title = Memory
stats-memory-used = In use
stats-swap = Swap
# used and total already come with the language's decimals.
stats-gib-of = { $used } of { $total } GiB
stats-history-title = Last few minutes
stats-history-cpu = CPU
stats-history-memory = Memory
stats-history-temperature = Temp.
stats-temperature-title = Temperature
stats-temperature-cpu = Processor
stats-temperature-gpu = Graphics card
stats-top-cpu = Top processes by CPU
stats-top-memory = Top processes by memory
stats-size-gib = { $size } GiB
stats-size-mib = { $size } MiB

## Launcher

# The launcher ("Launcher" and "LauncherInstall" artboards, ADR 0016).
# @dynamic
launcher-tab-apps = Applications
# @dynamic
launcher-tab-emoji = Emojis
# @dynamic
launcher-tab-packages = Packages
# @dynamic
launcher-tab-clipboard = Clipboard
# Windows and Files: only with launcher.extras.
# @dynamic
launcher-tab-windows = Windows
# @dynamic
launcher-tab-files = Files
# @dynamic
launcher-search-apps = Search applications
# @dynamic
launcher-search-emoji = Search emojis (in English or Spanish)
# @dynamic
launcher-search-packages = Search packages
# @dynamic
launcher-search-clipboard = Search the clipboard
# @dynamic
launcher-search-windows = Search open windows
# @dynamic
launcher-search-files = Search files and folders
# The small tag at the right of the field: the prefixes that lead to another tab.
# @dynamic
launcher-prefix-apps = : emojis · ! packages
# @dynamic
launcher-prefix-emoji = :
# @dynamic
launcher-prefix-packages = !
# @dynamic
launcher-prefix-clipboard = ;
# @dynamic
launcher-prefix-windows = w
# @dynamic
launcher-prefix-files = f
# Next to the chosen application: the key that opens it (the key's name).
launcher-enter = Enter
launcher-no-apps-match = No applications match
launcher-footer-apps = { $count ->
    [one] 1 application · Enter opens
   *[other] { $count } applications · Enter opens
}
# $emoji is the chosen emoji and $name its name.
# @dynamic
launcher-footer-emoji-copy = { $emoji }  { $name } · Enter copies
# @dynamic
launcher-footer-emoji-type = { $emoji }  { $name } · Enter types it
launcher-footer-emoji-none = No results
# @dynamic
launcher-footer-packages = Enter installs · authorized with polkit
# @dynamic
launcher-footer-packages-busy = Installing with pkexec · polkit asks for the password
launcher-footer-clipboard = Enter copies · Del deletes · cliphist history
launcher-footer-windows = Enter focuses the window
launcher-footer-files = Enter opens
# $keys are the tab numbers: 1/2/3.
launcher-footer-keys = Ctrl+{ $keys } switches tabs · Esc closes
launcher-package-installed = Installed
launcher-package-remove = Remove
launcher-package-install = Install
launcher-package-busy = In progress…
# @dynamic
launcher-job-install-title = Installing { $name }
# @dynamic
launcher-job-remove-title = Removing { $name }
# @dynamic
launcher-job-installed-title = { $name } installed
# @dynamic
launcher-job-removed-title = { $name } removed
# @dynamic
launcher-job-install-failed-title = Couldn't install { $name }
# @dynamic
launcher-job-remove-failed-title = Couldn't remove { $name }
launcher-job-waiting = Waiting for authorization…
launcher-job-auth = Enter your password to continue
# @dynamic
launcher-job-installing = Downloading and installing · { $percent }%
# @dynamic
launcher-job-removing = Removing · { $percent }%
# @dynamic
launcher-job-installed = Done. You can open it from Applications now.
# @dynamic
launcher-job-removed = Done. It is no longer installed.
launcher-job-failed = Something went wrong. Check the log: { $path }
launcher-job-done = Done
# @dynamic
launcher-job-success-install = { $name } was installed successfully
# @dynamic
launcher-job-success-remove = { $name } was removed successfully
# $user is the user who authorizes.
# @dynamic
launcher-auth-install = To install { $name } as administrator · user “{ $user }”
# @dynamic
launcher-auth-remove = To remove { $name } as administrator · user “{ $user }”
launcher-auth-password = Password
launcher-auth-empty = Enter your password.

## Welcome (the first-run guide)

welcome-hello-title = Welcome to foo
welcome-hello-text = A Wayland shell, modular and built to be driven by people and AI agents alike. Here is the basics in a minute.
welcome-bar-title = The bar
welcome-bar-text = At the top you have workspaces, the clock, music, resources, network, volume and notifications. Each pill opens its menu; the order is changed in the settings.
welcome-launcher-title = The launcher
welcome-launcher-text = It searches applications, windows, files, emoji and packages. Type and press Enter; Tab moves between tabs.
welcome-settings-title = The settings
welcome-settings-text = Everything changes live: the bar, theme, wallpaper, notifications, language and animations. A search box gets you to any option fast.
welcome-colors-title = Wallpapers and colors
welcome-colors-text = Pick a wallpaper and foo takes the colors from the image, or use one of its themes. It also paints niri's border and other apps.
welcome-agents-title = The foodies and the agents
welcome-agents-text = The foodies tell you what each coding agent is up to; the main one is Robotín, a robot. And everything the interface does can also be done with the foo command, with JSON output.
welcome-done-title = All set, enjoy it
welcome-done-text = To see this guide again: foo welcome. For everything else, foo help or the manual.
welcome-skip = Skip
welcome-start = Get started

## Wallpaper picker

wallpaper-title = Wallpapers
wallpaper-count = { $count ->
    [one] 1 image
   *[other] { $count } images
}
# With a filter: how many are shown out of how many there are.
wallpaper-count-filtered = { $count ->
    [one] { $shown } of 1 image
   *[other] { $shown } of { $count } images
}
# Set the wallpaper on this monitor only (monitor: its name, like DP-1).
wallpaper-only-monitor = Only { $monitor }
wallpaper-random = Random
wallpaper-favorites = ★ Favorites
wallpaper-filter-placeholder = Filter by name…
wallpaper-color = Color
# The color groups to filter by.
wallpaper-tint-red = Red
wallpaper-tint-orange = Orange
wallpaper-tint-yellow = Yellow
wallpaper-tint-green = Green
wallpaper-tint-cyan = Cyan
wallpaper-tint-blue = Blue
wallpaper-tint-purple = Purple
wallpaper-tint-pink = Pink
wallpaper-tint-dark = Dark
wallpaper-tint-light = Light
wallpaper-tint-gray = Gray
wallpaper-badge-video = ▶ VIDEO
wallpaper-current = Current
wallpaper-empty = There are no images in the wallpaper folder.
wallpaper-empty-folder = There are no images in the wallpaper folder ({ $folder }).
wallpaper-empty-hint = Pick one with “foo wallpaper set <folder>” or in Settings › Wallpaper.
wallpaper-no-tint-match = No image of that color.
wallpaper-no-favorites = You have not marked any favorites yet: click the ☆ on an image or use Ctrl+F.
wallpaper-no-name-match = No image has that name.
wallpaper-hints = ← ↑ ↓ → choose  ·  Enter set and close  ·  Ctrl+Enter set and keep going  ·  Ctrl+R random  ·  Ctrl+F favorite  ·  Esc close
wallpaper-hints-only-monitor = ← ↑ ↓ → choose  ·  Enter set and close  ·  Ctrl+Enter set and keep going  ·  Ctrl+R random  ·  Ctrl+F favorite  ·  Esc close  ·  only on { $monitor }

## The designed bar (shell/bar/TopBar.qml, artboard «Topbar»)
topbar-open-launcher = Open launcher
topbar-workspace = Workspace { $n }
topbar-workspace-active = Workspace { $n } (active)
topbar-media = Media
topbar-media-playing = { $artist } · playing
topbar-media-paused = { $artist } · paused
topbar-media-previous = Previous
topbar-media-play = Play
topbar-media-pause = Pause
topbar-media-next = Next
topbar-calendar = Calendar
topbar-weekdays = M T W T F S S
topbar-detail-hint = Click to see the calendar
topbar-system-monitor = System monitor
topbar-cpu = CPU
topbar-ram = RAM
topbar-temp = TEMP
topbar-keyboard-layout = Keyboard layout
topbar-wifi = Wi-Fi
topbar-wifi-off = Off
topbar-wifi-disconnected = Not connected
topbar-ethernet = Wired
topbar-wifi-connected = Connected
topbar-wifi-secured = Secured
topbar-wifi-open = Open
topbar-wifi-is-off = Wi-Fi is off
topbar-network-settings = Network settings
topbar-bluetooth = Bluetooth
topbar-bluetooth-connected = Connected
topbar-bluetooth-connected-battery = Connected · { $battery } %
topbar-bluetooth-paired = Paired
topbar-bluetooth-is-off = Bluetooth is off
topbar-bluetooth-settings = Bluetooth settings
topbar-volume = Volume
topbar-volume-output = Output
topbar-volume-mic = Microphone
topbar-volume-down = Volume down
topbar-volume-up = Volume up
topbar-mic-down = Microphone down
topbar-mic-up = Microphone up
topbar-sound-mixer = Sound mixer
topbar-sys-title = System
topbar-sys-cpu = CPU
topbar-sys-memory = Memory
topbar-sys-temperature = Temperature
topbar-sys-disk = Disk { $path }
topbar-sys-uptime = Up { $uptime }
topbar-sys-load = load { $load }
topbar-to-island = Switch to single notch
topbar-to-split = Switch to full bar
topbar-power-menu = Power menu

topbar-weather-degrees = { $temp }°
topbar-weather-range = { $high }° / { $low }°
topbar-today = Today
# La fecha numérica debajo de la hora (bar.styles.clock = stacked).
topbar-day-month = { $month }/{ $day }
topbar-battery = Battery: { $percent }%
topbar-detail-hint-weather = { $weather } · feels like { $feels }° · click to see the calendar

## Dock, screenshots and lock (shell/dock/, shell/screenshot/, shell/lock/, artboard «Dock, capturas y bloqueo»)

# The name of a dock icon on hover, with how many windows it has open.
dock-item-windows = { $name } · { $count ->
        [one] 1 window
       *[other] { $count } windows
    }
dock-item-open = { $name } · open
# El menú del clic derecho en el dock y en el launcher.
dock-menu-pin = Pin to dock
dock-menu-unpin = Unpin from dock
dock-menu-new-window = New window
screenshot-what = What to capture
screenshot-mode-region = Region
screenshot-mode-window = Window
screenshot-mode-screen = Screen
screenshot-delay-now = Now
screenshot-delay-seconds = { $seconds } s
screenshot-output-both = Copy and save
screenshot-output-copy = Copy only
screenshot-shoot = Capture
screenshot-close = Close
# The notice when capturing. $target: region, window or screen; $folder: the folder (~/Pictures/Screenshots).
screenshot-toast-pick-save = Pick { $target ->
        [region] the region
        [window] the window
       *[screen] the screen
    } · it is copied and saved to { $folder }
screenshot-toast-pick-copy = Pick { $target ->
        [region] the region
        [window] the window
       *[screen] the screen
    } · it is copied to the clipboard
screenshot-toast-delay-save = In { $delay } s { $target ->
        [region] the region
        [window] the window
       *[screen] the screen
    } is captured · it is copied and saved to { $folder }
screenshot-toast-delay-copy = In { $delay } s { $target ->
        [region] the region
        [window] the window
       *[screen] the screen
    } is captured · it is copied to the clipboard
# The lock screen date: «Monday, November 30».
lock-date = { $weekday }, { $month } { $day }
lock-password = Password
lock-hint = Type your password
lock-wrong-password = Wrong password
lock-unlock = Unlock
