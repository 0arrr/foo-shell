# Core texts (see the table in the foo-i18n skill).

## foo-config: bar modules (`BAR_MODULES`, the message id is in the table)

# @dynamic
config-bar-module-launcher = Application launcher button
# @dynamic
config-bar-module-workspaces = Workspaces
# @dynamic
config-bar-module-title = Title of the focused window
# @dynamic
config-bar-module-clock = Time and date (opens the calendar)
# @dynamic
config-bar-module-foodies = The foodies, the agents' mascots
# @dynamic
config-bar-module-tray = System tray
# @dynamic
config-bar-module-notifications = Notifications
# @dynamic
config-bar-module-media = Music
# @dynamic
config-bar-module-cpu = Processor usage
# @dynamic
config-bar-module-memory = Memory usage
# @dynamic
config-bar-module-network = Wired network
# @dynamic
config-bar-module-wifi = Wi-Fi
# @dynamic
config-bar-module-bluetooth = Bluetooth
# @dynamic
config-bar-module-volume = Volume
# @dynamic
config-bar-module-battery = Battery
# @dynamic
config-bar-module-settings = Quick settings
# @dynamic
config-bar-module-status = food status and compositor name

## foo-config: configuration errors

config-bar-module-unknown = there is no bar module called “{ $id }” (available: { $modules })
config-bar-layout-not-a-module = bar.layout.{ $part }: “{ $id }” is not a bar module (available: { $modules })
config-bar-layout-repeated = bar.layout: the module “{ $id }” appears more than once (each one goes in a single place)
config-bar-modules-unknown = bar.modules.{ $part }: “{ $id }” is not a bar module (there are: { $modules })
config-bar-modules-repeated = bar.modules: the module “{ $id }” appears more than once (each one goes in a single place)
config-bar-modules-empty-group = bar.modules.{ $part }: there is an empty group (each group needs at least one module)
config-not-a-choice = { $key }: “{ $value }” is not an option (there are: { $options })
config-language-unknown = unknown language: { $code } (available: auto, { $languages })
config-value-invalid = invalid value for { $key }: { $reason }
config-key-unknown = unknown key: { $key }
config-out-of-range = { $key } must be between { $min } and { $max } (got { $value })
config-out-of-range-minutes = { $key } must be between { $min } and { $max } minutes (got { $value })
config-out-of-range-milliseconds = { $key } must be between { $min } and { $max } milliseconds (got { $value })
config-night-coordinate-invalid = { $key } must be between { $min } and { $max } degrees (got { $value })
config-weather-city-invalid = weather.city must have up to { $max } characters, on one line
config-weather-coordinate-invalid = { $key } must be between -{ $max } and { $max } (got { $value })
config-empty-paths = { $key } cannot contain empty paths
config-wallpaper-favorites-invalid = wallpaper.favorites accepts up to { $max } paths, none empty or longer than { $max_length } characters
config-wallpaper-monitors-invalid = wallpaper.monitors: each monitor needs a name (up to { $max_length } characters) and the path of an image
config-default-sound-invalid = notifications.default_sound must be the name of a theme sound (letters, digits, - _ .), got { $value }
config-muted-apps-invalid = notifications.muted_apps is a list of up to { $max } application names, none empty or longer than { $max_length } characters
config-theme-name-invalid = theme.name must be a theme name (lowercase letters, digits, - and _; up to 32 characters), got { $value }
config-theme-font-invalid = theme.font must be the name of a font family (up to 64 characters, no odd symbols), got { $value }
config-theme-mono-font-invalid = theme.mono_font must be empty or the name of a font family (up to 64 characters, no odd symbols), got { $value }
config-theme-scheme-invalid = theme.scheme must be one of: { $schemes } (got { $value })
config-theme-color-invalid = { $key } must be a #rrggbb color (or empty to use the theme's), got { $value }

## foo-config: themes, wallpapers and colors taken from an image

config-theme-file-invalid = theme { $origin }: { $reason }
config-theme-file-color-invalid = theme { $origin }: { $key } must be a #rrggbb color (got { $value })
config-theme-name-rules = a theme name must be lowercase letters, digits, - and _ (up to 32), got { $value }
config-theme-not-found = there is no theme called “{ $name }” (try `foo theme list`)
config-theme-no-wallpaper = there is no wallpaper to take the colors from (try `foo wallpaper set <image>`)
config-matugen-bad-json = matugen did not return valid JSON: { $reason }
config-matugen-missing-color = matugen did not return the color “{ $name }”
config-matugen-not-installed = `matugen` is missing; it takes the colors from the image (on Arch: pacman -S matugen)
config-matugen-run-failed = could not run matugen: { $reason }
config-matugen-not-started = could not run matugen
config-matugen-timeout = { $seconds ->
    [one] matugen took more than 1 second
   *[other] matugen took more than { $seconds } seconds
}
config-matugen-no-details = no details
config-matugen-failed = matugen could not take colors from the image: { $reason }
config-wallpaper-unreadable = could not read the wallpaper { $path }: { $reason }
config-not-a-file = { $path } is not a file
config-video-unreadable = could not read the video { $path }: { $reason }
config-dir-create-failed = could not create { $path }: { $reason }
config-ffmpeg-not-installed = `ffmpeg` is missing; it takes a frame from the video for the colors and the thumbnail (on Arch: pacman -S ffmpeg)
config-ffmpeg-run-failed = could not run ffmpeg: { $reason }
config-ffmpeg-no-frame = ffmpeg could not take a frame from { $path }

## foo-agent: agent state, hooks and skills

agent-state-unknown = unknown state: { $state } (valid ones: { $valid })
agent-activity-unknown = unknown activity: { $kind } (valid ones: { $valid })
agent-name-empty = { $what } cannot be empty
agent-name-too-long = { $what } cannot be longer than { $max } characters
agent-name-control-chars = { $what } cannot contain control characters
agent-hook-invalid-json = the hook is not valid JSON: { $reason }
agent-hook-missing-field = { $field } is missing
agent-settings-not-an-object = the settings are not a JSON object
agent-hooks-not-an-object = `hooks` is not a JSON object
agent-hooks-event-not-a-list = `hooks.{ $event }` is not a list
agent-settings-invalid-json = not valid JSON: { $reason }
agent-unknown = { $agent }: unknown agent
agent-connect-hooks = claude-code: hooks in { $path }
agent-connect-plugin = opencode: plugin in { $path }
agent-connect-link-not-ours = { $path } already exists and does not belong to foo
agent-connect-file-not-a-link = { $path } already exists and is not a foo link

## foo-compositor: compositor layer errors

compositor-none-detected = no supported compositor was detected (Niri, Hyprland or Umbriel); try FOO_COMPOSITOR=niri|hyprland|umbriel
compositor-unsupported = foo was built without support for { $name }
compositor-invalid-argument = invalid argument: { $reason }
compositor-io-error = I/O error: { $reason }
compositor-json-error = JSON error: { $reason }
compositor-hyprland-no-socket = could not find the Hyprland socket for instance { $instance }
compositor-events-closed = { $name } closed the event connection
compositor-workspace-empty = empty workspace
compositor-workspace-id-invalid = invalid workspace id: { $id }
compositor-workspace-not-found = there is no workspace with id { $id }
compositor-window-not-found = there is no window with id { $id }
compositor-niri-missing-reply = niri did not return { $name }
compositor-niri-unexpected-reply = unexpected reply from niri: { $reply }
compositor-niri-event-without-id = { $event } without an id
compositor-umbriel-no-output = umbriel gave no output
compositor-keyboard-unsupported = { $name } does not let foo switch the keyboard layout
compositor-window-mode-unsupported = { $name } does not let foo change the window mode
compositor-place-beside-unsupported = { $name } does not let foo place a window next to another one
compositor-no-focused-window = there is no focused window
compositor-display-unsupported = { $name } does not let foo change the monitors
compositor-power-outputs-unsupported = { $name } does not let foo turn the monitors off
compositor-screenshot-tool-missing = { $program } is missing to take screenshots (packages grim, slurp and wl-clipboard)
compositor-screenshot-cancelled = Screenshot cancelled
compositor-screenshot-failed = { $program } could not take the screenshot: { $reason }
compositor-screenshot-no-window = This compositor does not tell where the focused window is: capture a region instead
compositor-display-setting-unknown = unknown setting “{ $setting }” (they are: { $settings })
compositor-display-enabled-invalid = enabled is on or off, got “{ $value }”
compositor-display-scale-invalid = the scale is a number from 0.5 to 4 or a percentage (125%), got “{ $value }”
compositor-display-mode-invalid = the mode is WIDTHxHEIGHT or WIDTHxHEIGHT@HZ (1920x1080@60), got “{ $value }”
compositor-display-transform-invalid = the rotation is normal, 90, 180, 270, flipped, flipped-90, flipped-180 or flipped-270; got “{ $value }”
compositor-display-position-invalid = the position is two integers, X and Y (1920 0); got “{ $value }”
compositor-display-output-unknown = there is no monitor “{ $output }” (there are: { $outputs })
compositor-display-last-output = cannot turn off { $output }: it is the only monitor that is on
compositor-display-output-disabled = { $output } is off: turn it on first (foo display set { $output } enabled on)
compositor-display-mode-unavailable = { $output } has no { $mode } mode (it has: { $modes })
compositor-display-command-failed = “{ $command }” failed: { $reason }

## foo-notify: the notification server

notify-dir-create-failed = could not create { $path }: { $reason }
notify-name-taken = another program is already the notification server ({ $name }): close it to use foo's
notify-register-failed = could not register the notification server: { $reason }
notify-urgency-unknown = unknown urgency: { $urgency } (valid ones: { $valid })
notify-not-found = notification { $id } does not exist
notify-action-not-found = notification { $id } has no action "{ $key }"

## foo shortcuts (foo keys): the action and the keys in words

compositor-keys-launcher = App launcher
compositor-keys-launcher-beside = Open an app next to the window
compositor-keys-launcher-packages = Search packages to install
compositor-keys-browser = Web browser
compositor-keys-emoji = Emoji
compositor-keys-clipboard = Clipboard
compositor-keys-terminal = Terminal
compositor-keys-files = File manager
compositor-keys-wallpaper = Wallpapers
compositor-keys-settings = Settings
compositor-keys-power-menu = Power menu
compositor-keys-lock = Lock the session
compositor-keys-agent-focus = Go to the agent that needs you
compositor-keys-agent-claude = Open Claude Code
compositor-keys-agent-opencode = Open OpenCode
compositor-keys-bar-layout = Switch the bar style
compositor-keys-notification-center = Notification center
compositor-keys-screenshot-region = Screenshot of a region
compositor-keys-screenshot-screen = Screenshot of the whole screen
compositor-keys-screenshot-window = Screenshot of a window
compositor-keys-screenshot-tool = Screenshot tool
compositor-keys-volume-up = Volume up
compositor-keys-volume-down = Volume down
compositor-keys-volume-mute = Mute
compositor-keys-mic-mute = Mute the microphone
compositor-keys-brightness-up = Brightness up
compositor-keys-brightness-down = Brightness down
compositor-keys-media-play-pause = Play or pause
compositor-keys-media-play = Play
compositor-keys-media-pause = Pause
compositor-keys-media-stop = Stop
compositor-keys-media-next = Next track
compositor-keys-media-previous = Previous track
compositor-key-space = Space
compositor-key-enter = Enter
compositor-key-escape = Esc
compositor-key-print = Print Screen
compositor-key-tab = Tab
compositor-key-delete = Delete
compositor-key-backspace = Backspace
compositor-key-home = Home
compositor-key-end = End
compositor-key-page-up = Page Up
compositor-key-page-down = Page Down
compositor-key-volume-up = Volume up key
compositor-key-volume-down = Volume down key
compositor-key-mute = Mute key
compositor-key-mic-mute = Mic mute key
compositor-key-brightness-up = Brightness up key
compositor-key-brightness-down = Brightness down key
compositor-key-play = Play key
compositor-key-pause = Pause key
compositor-key-stop = Stop key
compositor-key-next = Next track key
compositor-key-previous = Previous track key
