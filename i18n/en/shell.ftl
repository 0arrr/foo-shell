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

## Power menu

power-title = Power
power-shutdown = Shut down
power-reboot = Restart
power-suspend = Suspend
power-logout = Log out
power-hints = ← → choose · Enter confirm · Esc cancel

## Notifications (cards)

notifications-group-collapse = Show less from { $app }
notifications-group-more = { $count ->
    [one] and 1 more from { $app }
   *[other] and { $count } more from { $app }
}
notifications-group-dismiss-all = dismiss all

## Authorization request (polkit)

polkit-title = Authorization required
polkit-password-prompt = Password:
polkit-wrong-password = Wrong password. Try again.
polkit-authorize = Authorize

## Notifications menu

notifications-dnd = Do not disturb
notifications-empty = No notifications
notifications-saved = { $count ->
    [one] 1 saved
   *[other] { $count } saved
}
notifications-dnd-hint = Notifications arrive silently: they are kept here.
notifications-all-caught-up = All caught up.
# A group's header: the application and how many notifications it has.
notifications-group-header = { $app } · { $count }
notifications-clear-all = Clear all
# How long ago a notification arrived.
notifications-time-now = now
notifications-time-minutes = { $minutes } min ago
notifications-time-hours = { $hours } h ago
notifications-time-days = { $days ->
    [one] 1 day ago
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

launcher-tab-apps = Applications
launcher-tab-windows = Windows
launcher-tab-files = Files
launcher-tab-emoji = Emojis
launcher-tab-packages = Packages
launcher-search-apps = Search applications…
launcher-search-windows = Search open windows…
launcher-search-files = Search files and folders…
launcher-search-emoji = Search emojis (name or keyword)…
launcher-search-packages = Search packages (repositories, AUR and Flatpak)…
# What a result is (applications have no label).
launcher-kind-window = window
launcher-kind-file = file
launcher-kind-folder = folder
launcher-kind-command = command
launcher-hints = Tab: tabs · >: command
launcher-no-apps = No applications.
launcher-no-match = Nothing matches “{ $query }”.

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
