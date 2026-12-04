# Texts of the Settings window and its search (see the foo-i18n skill table).
# Section titles are in sentence case: SectionTitle shows them in capitals.

## The window

settings-window-title = { -brand } · Settings

## The tabs

settings-tab-foodies = Foodies
settings-tab-system = System
settings-tab-animations = Animations
settings-tab-rgb = RGB

## The controls

settings-color-from-theme = from the theme
settings-color-remove = Remove
# @dynamic What a slider shows next to the number (SettingSlider, `unitId`).
settings-unit-percent = { $value } %
# @dynamic
settings-unit-pixels = { $value } px
# @dynamic
settings-unit-seconds = { $value } s
# @dynamic
settings-unit-milliseconds = { $value } ms
# @dynamic
settings-unit-minutes = { $value } min

## Bar

settings-bar-style = Style
settings-bar-style-modular = Modular
settings-bar-style-solid = Solid
settings-bar-position = Position
settings-bar-position-bottom = Bottom
settings-bar-position-top = Top
settings-bar-position-left = Left
settings-bar-position-right = Right
# @dynamic Only in the search (SearchIndex.js): the order editor has no title.
settings-bar-layout = Module order
settings-bar-layout-start = Start
settings-bar-layout-start-hint = left / top
settings-bar-layout-center = Center
settings-bar-layout-end = End
settings-bar-layout-end-hint = right / bottom
settings-bar-layout-hidden = Hidden
settings-bar-layout-hidden-hint = not shown
# The short names of the modules, on the chips of the order editor.
settings-bar-module-launcher = Launcher
settings-bar-module-workspaces = Workspaces
settings-bar-module-title = Window title
settings-bar-module-clock = Clock and calendar
settings-bar-module-foodies = Foodies
settings-bar-module-tray = Tray
settings-bar-module-notifications = Notifications
settings-bar-module-media = Music
settings-bar-module-cpu = Processor
settings-bar-module-memory = Memory
settings-bar-module-network = Network
settings-bar-module-wifi = Wi-Fi
settings-bar-module-bluetooth = Bluetooth
settings-bar-module-volume = Volume
settings-bar-module-battery = Battery
settings-bar-module-settings = Quick settings
settings-bar-module-status = food status

## Theme

# @dynamic Only in the search (SearchIndex.js): the theme grid has no title.
settings-theme-name = Theme
settings-theme-mode-dark = Dark
settings-theme-mode-light = Light
# @dynamic
settings-theme-scheme-hint = How vivid the colors are (tonal-spot is the softest; vibrant, the strongest).

## Wallpaper

# @dynamic Only in the search (SearchIndex.js): it leads to the button below.
settings-wallpaper-pick = Pick from the folder
# @dynamic Only in the search (SearchIndex.js): the rows carry each monitor's name.
settings-wallpaper-monitors = Wallpaper per monitor

## Launcher

settings-launcher-terminal = Terminal

## Notifications


## Foodies

settings-foodies-section-foodies = Foodies
settings-foodies-enabled = Show the foodies
settings-foodies-enabled-hint = One foodie per running AI agent; its subagents are the little ones.
settings-foodies-connect-agents = Connect agents automatically
settings-foodies-connect-agents-hint = On startup, food adds the Claude Code hooks and the OpenCode plugin.
settings-foodies-placement = Where they show
settings-foodies-placement-hint = Floating in a corner, above the dock, or small in the bar (a click opens the list of agents).
settings-foodies-placement-floating = Floating
settings-foodies-placement-bar = In the bar
settings-foodies-placement-both = Both
settings-foodies-section-floating = Floating
settings-foodies-corner = Corner
settings-foodies-corner-top-left = Top left
settings-foodies-corner-top-right = Top right
settings-foodies-corner-bottom-left = Bottom left
settings-foodies-corner-bottom-right = Bottom right
settings-foodies-size = Size
settings-foodies-size-hint = The little ones are a bit smaller.

## System

settings-system-section-language = Language
settings-system-language = Language
settings-system-language-hint = The language of { -brand }'s interface. “System” follows the session language.
settings-system-language-auto = System
settings-system-section-osd = Volume and brightness popup
settings-system-osd = Show the popup
settings-system-osd-position = Where
settings-system-osd-position-bottom = Bottom
settings-system-osd-position-top = Top
settings-system-osd-timeout = Duration
settings-system-osd-timeout-hint = Milliseconds it stays visible.
settings-system-section-tray = System tray
settings-system-tray = Show the tray
settings-system-tray-hint = The icons of open applications. Turn it off if you already use another tray.
settings-system-section-calendar = Calendar
settings-system-week-start = The week starts on
settings-system-week-start-monday = Monday
settings-system-week-start-sunday = Sunday
settings-system-week-numbers = Week numbers
settings-system-remind = Notify before an event
settings-system-remind-hint = Minutes before the time of each timed event. At 0 it does not notify.
settings-system-ics = Calendar files (.ics)
settings-system-ics-hint = Files or folders with .ics, separated by commas (the ones khal, vdirsyncer or Thunderbird sync). They are read, never modified.
settings-system-section-stats = Processor and memory
settings-system-stats = Show usage
settings-system-stats-hint = The CPU and memory pills. When off, nothing is measured.
settings-system-stats-warn = Alert from
settings-system-stats-warn-hint = Percentage from which the pill turns red.

## Animations

settings-animations-soon = soon
settings-animations-try = Try it
settings-animations-section-general = General
settings-animations-enabled = Animations
settings-animations-enabled-hint = The transitions when opening and closing menus, the launcher and notifications. When off, everything appears at once.
settings-animations-speed = Speed
settings-animations-speed-hint = 100 % is normal; higher is faster (200 % is double).
settings-animations-section-animated = What is animated
settings-animations-menus = Bar menus
settings-animations-menus-hint = Calendar, Wi-Fi, Bluetooth, music, notifications, resources and quick settings: they come out of their pill with a fade.
settings-animations-launcher = Launcher
settings-animations-launcher-hint = The card slides down and grows a little when opening; the background darkens gradually.
settings-animations-wallpaper-picker = Wallpaper picker
settings-animations-wallpaper-picker-hint = It enters with a fade and a slight slide.
settings-animations-notifications = Notifications
settings-animations-notifications-hint = Each new card slides in from the edge; the others shift to make room.
settings-animations-notifications-demo-title = This is how a card enters
settings-animations-notifications-demo-body = A test notification.
settings-animations-polkit = Authorization request
settings-animations-polkit-hint = The password dialog (polkit) fades in and shrinks as it closes.
settings-animations-welcome = Welcome
settings-animations-welcome-hint = The first-run guide: each page enters with a fade and a slide.
settings-animations-workspace = Workspace switch
settings-animations-workspace-hint = How the bar's highlight moves from one workspace to the next.
settings-animations-workspace-slide = Slide
settings-animations-workspace-pop = Pop
settings-animations-workspace-explode = Explode
settings-animations-workspace-off = None
settings-animations-section-ideas = Could be added
settings-animations-idea-tabs = Tab switching
settings-animations-idea-tabs-hint = A short fade when switching tabs in the launcher and in settings.
settings-animations-idea-rows = Rows that come and go
settings-animations-idea-rows-hint = Networks, devices and events that enter or leave a list slide instead of jumping.
settings-animations-idea-notifications-exit = Notification exit
settings-animations-idea-notifications-exit-hint = Cards slide off toward the edge instead of just vanishing.
settings-animations-idea-bar-startup = The bar at startup
settings-animations-idea-bar-startup-hint = It rises from the screen edge when the session starts.
settings-animations-idea-theme-change = Theme change
settings-animations-idea-theme-change-hint = Colors cross-fade when the theme or wallpaper changes.

## Search words
## Other words that also find each setting (SearchIndex.js, `words` field). They are searched in
## every language at once, so there is no need to repeat the setting's name.

# @dynamic
settings-search-bar-style = tab strip notch fill bar
# @dynamic
settings-search-bar-position = bottom top left right edge place bar
# @dynamic
settings-search-bar-height = height width size bar
# @dynamic
settings-search-bar-width = width percentage bar
# @dynamic
settings-search-bar-layout = move drag reorder start center end hide hidden clock tray pills keyboard
# @dynamic
settings-search-theme-name = colors palette nord gruvbox catppuccin tokyo rose-pine light dark
# @dynamic
settings-search-theme-auto = matugen automatic wallpaper material you
# @dynamic
settings-search-theme-mode = mode dark light theme
# @dynamic
settings-search-theme-scheme = vibrant tonal-spot expressive fidelity matugen vivid
# @dynamic
settings-search-theme-radius = radius rounded corners windows niri border
# @dynamic
settings-search-theme-font = font typeface typography text
# @dynamic
settings-search-theme-color-base = color base background
# @dynamic
settings-search-theme-color-surface = color surface
# @dynamic
settings-search-theme-color-accent = color accent
# @dynamic
settings-search-theme-color-text = color text
# @dynamic
settings-search-theme-color-dim = color dim text
# @dynamic
settings-search-theme-color-danger = color red error danger
# @dynamic
settings-search-wallpaper-enabled = wallpaper image enable
# @dynamic
settings-search-wallpaper-video-on-battery = pause energy video animated laptop gif
# @dynamic
settings-search-wallpaper-pick = picker thumbnails previous next random wallpaper
# @dynamic
settings-search-wallpaper-dir = directory wallpapers images pictures
# @dynamic
settings-search-wallpaper-fit = fill fit stretch center whole centered
# @dynamic
settings-search-wallpaper-interval = automatic slideshow rotate interval minutes wallpaper
# @dynamic
settings-search-wallpaper-order = random shuffle sequential slideshow wallpaper
# @dynamic
settings-search-wallpaper-monitors = screen monitor own different wallpaper
# @dynamic
settings-search-launcher-terminal = kitty foot alacritty command applications
# @dynamic
settings-search-launcher-results = amount count list
# @dynamic
settings-search-launcher-files = files folders search
# @dynamic
settings-search-launcher-files-roots = files roots paths directories
# @dynamic
settings-search-notifications-position = position top bottom left right corner notifications
# @dynamic
settings-search-notifications-monitors = screens focused all notifications
# @dynamic
settings-search-notifications-group = groups cards notifications
# @dynamic
settings-search-notifications-timeout = seconds time timeout notifications
# @dynamic
settings-search-notifications-max-visible = amount visible notifications
# @dynamic
settings-search-notifications-history = saved notifications
# @dynamic
settings-search-notifications-sound = audio alerts notifications
# @dynamic
settings-search-notifications-sound-volume = audio alerts notifications
# @dynamic
settings-search-notifications-default-sound = audio alerts notifications message-new-instant
# @dynamic
settings-search-foodies-enabled = mascots pets agents robot ai claude codex show
# @dynamic
settings-search-foodies-connect-agents = claude opencode hooks plugin automatic agents
# @dynamic
settings-search-foodies-dock = dock corner floating mascots pets screen
# @dynamic
settings-search-foodies-corner = position top bottom left right dock mascots pets
# @dynamic
settings-search-foodies-size = size big small pixels mascots pets
# @dynamic
settings-search-foodies-bar = bar panel agents mini mascots pets summary
# @dynamic
settings-search-animations-enabled = transitions motion effects fade disable turn off reduce
# @dynamic
settings-search-animations-speed = fast slow duration transitions percentage
# @dynamic
settings-search-animations-menus = calendar wifi bluetooth music popup menu pill transition
# @dynamic
settings-search-animations-launcher = applications open transition launcher
# @dynamic
settings-search-animations-wallpaper-picker = wallpaper picker thumbnails transition
# @dynamic
settings-search-animations-notifications = cards alerts entrance transition
# @dynamic
settings-search-animations-welcome = welcome guide first run tutorial get started transition
# @dynamic
settings-search-animations-polkit = polkit password dialog permission transition
# @dynamic
settings-search-animations-workspace = workspaces desktops bar pill slide pop bounce explode explosion sparks transition
# @dynamic
settings-search-animations-idea-tabs = ideas soon future fade launcher settings tabs
# @dynamic
settings-search-animations-idea-rows = ideas soon future lists networks devices events
# @dynamic
settings-search-animations-idea-notifications-exit = ideas soon future cards exit
# @dynamic
settings-search-animations-idea-bar-startup = ideas soon future startup login rise
# @dynamic
settings-search-animations-idea-theme-change = ideas soon future colors fade wallpaper
# @dynamic
settings-search-system-language = language locale english spanish español translation
# @dynamic
settings-search-system-osd = osd volume brightness popup
# @dynamic
settings-search-system-osd-position = osd top bottom position
# @dynamic
settings-search-system-osd-timeout = osd milliseconds
# @dynamic
settings-search-system-tray = tray icons applications
# @dynamic
settings-search-system-week-start = monday sunday calendar
# @dynamic
settings-search-system-week-numbers = calendar iso
# @dynamic
settings-search-system-remind = reminder notification minutes events agenda calendar
# @dynamic
settings-search-system-ics = events agenda khal vdirsyncer thunderbird google calendar
# @dynamic
settings-search-system-stats = cpu memory resources pills
# @dynamic
settings-search-system-stats-warn = cpu memory percentage red resources

## The design's settings window (artboard “Configuración”)

settings-title = Settings
settings-sections = Sections
settings-applies-instantly = Changes apply instantly
settings-less = Less
settings-more = More
settings-never = Never
settings-unit-px = { $value } px
settings-unit-s = { $value } s
settings-unit-min = { $value } min
settings-unit-k = { $value } K
settings-unit-gb = { $value } GB
settings-unit-pct = { $value }%
settings-page-bar = Bar
settings-page-bar-subtitle = Overall layout, where each module goes and its style
settings-page-display = Display
settings-page-display-subtitle = Monitors, resolution, scale and night light
settings-page-theme = Themes
settings-page-theme-subtitle = Mode, Material 3 colors and typography for every module
settings-page-wallpaper = Wallpaper
settings-page-wallpaper-subtitle = Pick a wallpaper; the theme can take its colors
settings-page-dock = Dock
settings-page-dock-subtitle = Pinned and open apps along the bottom
settings-page-network = Network
settings-page-network-subtitle = Wi-Fi, wired connection and saved networks
settings-page-bluetooth = Bluetooth
settings-page-bluetooth-subtitle = Pair, connect and remove devices
settings-page-sound = Sound
settings-page-sound-subtitle = Output and input devices, per-app volume
settings-page-notifications = Notifications
settings-page-notifications-subtitle = Pop-ups, history and Do not disturb
settings-page-launcher = Launcher
settings-page-launcher-subtitle = Apps, emoji and packages
settings-page-power = Power
settings-page-power-subtitle = Power profile and shutdown menu
settings-page-lock = Lock
settings-page-lock-subtitle = Lock screen, idle and login screen
settings-page-keys = Shortcuts
settings-page-keys-subtitle = Key combinations for every module
settings-page-about = About
settings-page-about-subtitle = About this computer
settings-page-rgb-subtitle = The lighting of this computer's components
settings-bar-general = Overall layout
settings-bar-enabled = Show the bar
settings-bar-enabled-desc = When off, there is no bar and windows use the whole screen
settings-bar-position-desc = The screen edge it sits on; on a side, icons only
settings-bar-shape = Layout
settings-bar-shape-desc = Pills on the sides with a center notch, or everything inside one notch
settings-bar-shape-split = Full bar
settings-bar-shape-island = Single notch
settings-bar-style-desc = Each group in its own pill, or a background strip
settings-bar-notch = Center notch
settings-bar-notch-desc = Panels unfold from the notch
settings-bar-expand = Expand on hover
settings-bar-expand-desc = Shows the full date and the weather
settings-bar-bar-height = Bar height
settings-bar-monitors = Monitors
settings-bar-monitors-desc = Where the bar is shown
settings-bar-monitors-all = All
settings-bar-preview = Preview
settings-bar-modules = Module placement
settings-bar-modules-hint = Tap a module to move it · modules side by side share a pill
settings-bar-left = Left
settings-bar-center = Center · notch
settings-bar-center-island = Center (everything goes in the notch)
settings-bar-right = Right
settings-bar-selected = Selected: { $module }
settings-bar-pick-module = Pick a module
settings-bar-tool-left = ◀ Left
settings-bar-tool-right = Right ▶
settings-bar-tool-up = ▲ Before
settings-bar-tool-down = ▼ After
settings-bar-tool-split = Take out of the pill
settings-bar-tool-join = Join the previous one
settings-bar-tool-remove = Remove
settings-bar-add = Add:
settings-bar-add-module = + { $module }
settings-bar-designs = Each module's design
settings-bar-mod-launcher = Launcher
settings-bar-mod-workspaces = Workspaces
settings-bar-mod-media = Media
settings-bar-mod-clock = Clock
settings-bar-mod-weather = Weather
settings-bar-mod-tray = Tray
settings-bar-mod-sysmon = System
settings-bar-mod-keyboard = Keyboard
settings-bar-mod-network = Network
settings-bar-mod-bluetooth = Bluetooth
settings-bar-mod-volume = Volume
settings-bar-mod-battery = Battery
settings-bar-mod-layout = Switch layout
settings-bar-mod-power = Power
settings-bar-weather-temp = { $temp }°
settings-bar-temp = { $temp }°
# @dynamic
settings-bar-ws-pills = Pills
# @dynamic
settings-bar-ws-pills-desc = The active one stretches
# @dynamic
settings-bar-ws-numbers = Numbers
# @dynamic
settings-bar-ws-numbers-desc = Each workspace with its number
# @dynamic
settings-bar-ws-dots = Dots
# @dynamic
settings-bar-ws-dots-desc = All the same, the active one in color
# @dynamic
settings-bar-clock-classic = Classic
# @dynamic
settings-bar-clock-classic-desc = Short date and time
# @dynamic
settings-bar-clock-stacked = Compact
# @dynamic
settings-bar-clock-stacked-desc = Time and numeric date
# @dynamic
settings-bar-clock-time = Time only
# @dynamic
settings-bar-clock-time-desc = The bare minimum
# @dynamic
settings-bar-media-classic = Classic
# @dynamic
settings-bar-media-classic-desc = Cover, title and controls
# @dynamic
settings-bar-media-compact = Compact
# @dynamic
settings-bar-media-compact-desc = Cover and title
# @dynamic
settings-bar-media-hidden = Hidden without music
# @dynamic
settings-bar-media-hidden-desc = Disappears when nothing is playing
# @dynamic
settings-bar-sys-text = Text
# @dynamic
settings-bar-sys-text-desc = Label and value
# @dynamic
settings-bar-sys-minimal = Minimal
# @dynamic
settings-bar-sys-minimal-desc = Only the values
# @dynamic
settings-bar-sys-bars = Bars
# @dynamic
settings-bar-sys-bars-desc = Small meters
# @dynamic
settings-bar-net-both = Icon and name
# @dynamic
settings-bar-net-both-desc = Shows the network
# @dynamic
settings-bar-net-icon = Icon only
# @dynamic
settings-bar-net-icon-desc = More compact
# @dynamic
settings-bar-net-text = Text only
# @dynamic
settings-bar-net-text-desc = No icon
# @dynamic
settings-bar-vol-both = Icon and percentage
# @dynamic
settings-bar-vol-both-desc = Default
# @dynamic
settings-bar-vol-icon = Icon only
# @dynamic
settings-bar-vol-icon-desc = More compact
# @dynamic
settings-bar-vol-text = Percentage only
# @dynamic
settings-bar-vol-text-desc = No icon
settings-display-layout = Arrangement
settings-display-layout-hint = Drag to arrange · tap to select
settings-display-mode-short = { $width }×{ $height } · { $hz } Hz
settings-display-off = Off
settings-display-monitor-title = { $name } · { $role }
settings-display-primary = Main monitor
settings-display-secondary = Secondary monitor
settings-display-enabled = Enabled
settings-display-resolution = Resolution
settings-display-refresh = Refresh rate
settings-display-hz = { $hz } Hz
settings-display-scale = Scale
settings-display-rotation = Rotation
settings-display-rotation-flipped = Flipped
settings-display-rotation-flipped-deg = Flipped and { $deg }°
settings-display-rotation-normal = Normal
settings-display-keep = Keep this configuration? Reverting in { $seconds } s
settings-display-revert = Revert
settings-display-keep-button = Keep
settings-night-section = Night light
settings-night = Night light
settings-night-desc = Reduces blue light to rest your eyes
settings-night-missing = Needs wlsunset, hyprsunset or gammastep
settings-night-temperature = Temperature
settings-night-auto = Automatic
settings-night-auto-desc = Turns on at sunset and off at sunrise
settings-theme-colors = Colors
settings-theme-violet = Violet
settings-theme-blue = Blue
settings-theme-green = Green
settings-theme-pink = Pink
settings-theme-orange = Orange
settings-theme-teal = Teal
settings-theme-wallpaper = From wallpaper
settings-theme-preview = Preview
settings-theme-preview-button = Button
settings-theme-preview-tonal = Tonal
settings-theme-appearance = Appearance
settings-theme-style = Style
settings-theme-style-desc = Shapes, edges, transparency and font; the colors come from the theme
settings-theme-style-material = Material
settings-theme-style-glass = Glass
settings-theme-style-pixel = Pixel art
settings-theme-style-pixel-font-missing = The { $font } font is missing: the usual one is used until it's installed
settings-theme-mode-label = Mode
settings-theme-mode-automatic = Automatic
settings-theme-scheme-type = Scheme type
settings-theme-scheme-desc = How the tones are generated from the base color
# @dynamic
settings-theme-scheme-tonal-spot = Tonal spot
# @dynamic
settings-theme-scheme-content = Content
# @dynamic
settings-theme-scheme-expressive = Expressive
# @dynamic
settings-theme-scheme-fidelity = Fidelity
# @dynamic
settings-theme-scheme-fruit-salad = Fruit salad
# @dynamic
settings-theme-scheme-monochrome = Monochrome
# @dynamic
settings-theme-scheme-neutral = Neutral
# @dynamic
settings-theme-scheme-rainbow = Rainbow
settings-theme-typeface = Typeface
settings-theme-mono-typeface = Terminal and code font
settings-theme-mono-typeface-desc = Used by kitty and neovim; other apps keep their own
settings-theme-mono-typeface-default = Not chosen
settings-theme-apps = Apply to GTK, Qt and terminal
settings-theme-apps-desc = Exports the colors to each app's files
settings-theme-other-apps = Other apps
settings-theme-gtk = GTK 3 and 4 (libadwaita)
settings-theme-gtk-desc = Files, GNOME Settings, GTK apps
settings-theme-qt = Qt 5 and 6
settings-theme-qt-desc = Needs qt5ct / qt6ct
settings-theme-kitty = Kitty
settings-theme-kitty-desc = Reloads by itself
settings-theme-foot = Foot
settings-theme-nvim = Neovim
settings-theme-nvim-desc = Font for Neovide and nvim-qt; load the file from your init.lua
settings-theme-borders = { $compositor } window borders
settings-theme-borders-desc = Active window in the primary color
settings-wallpaper-change-dir = Change folder
settings-wallpaper-options = Options
settings-wallpaper-colors = Take colors from the wallpaper
settings-wallpaper-colors-desc = Generates the Material 3 theme from the image
settings-wallpaper-tool = Tool
settings-wallpaper-tool-desc = Detected automatically
settings-wallpaper-tool-foo = { -brand }
settings-wallpaper-transition = Transition
settings-wallpaper-transition-grow = Grow from the cursor
settings-wallpaper-transition-fade = Fade
settings-wallpaper-transition-none = None
settings-dock-general = General
settings-dock-enabled = Show the dock
settings-dock-autohide = Hide automatically
settings-dock-autohide-desc = Appears when you move the mouse to the bottom
settings-dock-exclusive = Reserve space
settings-dock-exclusive-desc = Windows don't cover it
settings-dock-running = Show open apps that aren't pinned
settings-dock-size = Icon size
settings-dock-pinned = Pinned
settings-dock-unpin = Remove
settings-network-connections = Connections
settings-network-wifi = Wi-Fi
settings-network-airplane = Airplane mode
settings-network-airplane-desc = Turns off Wi-Fi and Bluetooth
settings-network-wired = Wired · { $device }
settings-network-connected = Connected
settings-network-connected-f = Connected
settings-network-disconnected = Disconnected
settings-network-no-cable = No cable
settings-network-gbps = { $value } Gb/s
settings-network-mbps = { $value } Mb/s
settings-network-ip = IP { $ip }
settings-network-details = Details
settings-network-available = Available networks
settings-network-open = Open
settings-network-signal-excellent = excellent
settings-network-signal-good = good
settings-network-signal-fair = fair
settings-network-signal-weak = weak
settings-network-connect = Connect
settings-network-disconnect = Disconnect
settings-network-password = Password
settings-network-saved = Saved networks
settings-network-autoconnect = Connects automatically
settings-network-saved-one = Saved
settings-network-forget = Forget
settings-bt-adapter = Adapter
settings-bt-power = Bluetooth
settings-bt-visible = Visible to other devices
settings-bt-scan = Search for devices
settings-bt-scan-desc = For 15 seconds
settings-bt-scanning = Searching… keep the device in pairing mode
settings-bt-scan-button = Search
settings-bt-stop = Stop
settings-bt-mine = My devices
settings-bt-connected = Connected
settings-bt-connected-battery = Connected · battery { $battery }%
settings-bt-paired = Paired
settings-bt-connect = Connect
settings-bt-disconnect = Disconnect
settings-bt-nearby = Nearby devices
settings-bt-available = Available
settings-bt-pair = Pair
settings-sound-volume = Overall volume
settings-sound-output = Output
settings-sound-mic = Microphone
settings-sound-outputs = Output devices
settings-sound-default = Default
settings-sound-in-use = In use
settings-sound-use = Use
settings-sound-apps = Applications
settings-sound-playing = Playing
settings-sound-muted = Muted
settings-sound-mute = Mute
settings-sound-unmute = Unmute
settings-notify-general = General
settings-notify-dnd = Do not disturb
settings-notify-dnd-desc = Notifications go straight to the history
settings-notify-critical = Still show critical ones
settings-notify-critical-desc = Low battery, system errors
settings-notify-sound = Sound
settings-notify-position = Position
settings-notify-top-left = Top left
settings-notify-top-center = Top
settings-notify-top-right = Top right
settings-notify-timeout = Duration
settings-notify-apps = Apps that sent notifications
settings-notify-app-count = { $count ->
        [one] One notification
       *[other] { $count } notifications
    }
settings-notify-app-muted = Muted
settings-notify-mute = Mute
settings-notify-unmute = Unmute
settings-launcher-general = General
settings-launcher-tab = Starting tab
settings-launcher-tab-apps = Apps
settings-launcher-tab-emoji = Emoji
settings-launcher-tab-packages = Packages
settings-launcher-max-results = Maximum results
settings-launcher-emoji = When picking an emoji
settings-launcher-emoji-copy = Copy
settings-launcher-emoji-type = Copy and type
settings-launcher-terminal-desc = For installing packages
settings-launcher-terminal-auto = Automatic
settings-launcher-packages = Packages
settings-launcher-aur = Include AUR
settings-launcher-aur-desc = With paru or yay
settings-launcher-flatpak = Include Flatpak
settings-launcher-min-chars = Minimum letters to search
settings-power-profile-section = Power profile
settings-power-profile = Profile
settings-power-profile-desc = Requires power-profiles-daemon
settings-power-profile-saver = Power saver
settings-power-profile-balanced = Balanced
settings-power-profile-performance = Performance
settings-power-menu-section = Power menu
settings-power-countdown = Countdown
settings-power-confirm-hibernate = Confirm hibernate
settings-power-confirm-logout = Confirm log out
settings-power-confirm-reboot = Confirm restart
settings-power-confirm-poweroff = Confirm shut down
settings-lock-section = Lock screen
settings-lock-theme = Use the { -brand } theme
settings-lock-theme-desc = With your theme's colors
settings-lock-blur = Blurred background
settings-lock-blur-desc = Uses your wallpaper
settings-lock-test = Try the lock screen
settings-lock-now = Lock now
settings-idle-section = Idle
settings-idle-dim = Dim the screen
settings-idle-dim-desc = Lowers the brightness as a warning
settings-idle-lock = Lock
settings-idle-off = Turn off the screen
settings-idle-suspend = Suspend
settings-lock-before-sleep = Lock before suspending
settings-idle-media = Don't suspend while audio plays
settings-idle-media-desc = Music, videos, calls
settings-greeter-section = Login screen
settings-greeter-name = { -brand } SDDM theme
settings-greeter-active = Active in SDDM · uses a copy of your theme
settings-greeter-inactive = Not the theme selected in SDDM
settings-greeter-installed = Installed
settings-greeter-missing = Not installed
settings-greeter-test = Try it without logging out
settings-greeter-test-button = Try
settings-greeter-sync = Colors and wallpaper
settings-greeter-sync-desc = Asks for your password (polkit)
settings-greeter-sync-button = Copy my theme and wallpaper
settings-keys-modules = Modules
settings-keys-screenshots = Screenshots
settings-keys-media = Media
settings-about-hardware = Hardware
settings-about-system = System
settings-about-cpu = Processor
settings-about-gpu = Graphics
settings-about-memory = Memory
settings-about-board = Motherboard
settings-about-distro = Distribution
settings-about-kernel = Kernel
settings-about-compositor = Compositor
settings-about-uptime = Uptime
settings-about-uptime-hm = { $hours } h { $minutes } min
settings-about-uptime-m = { $minutes } min

## RGB page (extra: not in the design)

settings-rgb-backend = Lighting control
settings-rgb-openrgb-missing = OpenRGB is missing
settings-rgb-openrgb-missing-desc = Detected components are shown, but changing their lighting needs OpenRGB. After installing it, restart so its permissions apply.
settings-rgb-install = Install
settings-rgb-searching = Looking for components…
settings-rgb-found = { $count ->
    [0] No components with lighting
    [one] 1 component with lighting
   *[other] { $count } components with lighting
}
settings-rgb-rescan = Search again
settings-rgb-rescan-hint = Right after startup, OpenRGB takes a few seconds to find everything
settings-rgb-openrgb-failed = OpenRGB couldn't list them: { $error }
settings-rgb-i2c = No access to RAM or the graphics card
settings-rgb-i2c-desc = Their lighting goes through the I2C bus: load the i2c-dev module so OpenRGB can see it
settings-rgb-applying = Applying…
settings-rgb-mode = Mode
settings-rgb-mode-unknown = Choose
settings-rgb-color = Color
settings-rgb-color-hex = RRGGBB
settings-rgb-brightness = Brightness
settings-rgb-leds = { $count ->
    [one] 1 LED
   *[other] { $count } LEDs
}
settings-rgb-source-openrgb = { $zones ->
    [one] OpenRGB · 1 zone · { $leds }
   *[other] OpenRGB · { $zones } zones · { $leds }
}
settings-rgb-source-kernel = Kernel · { $leds }
settings-rgb-detected-only = Detected, not controllable
settings-rgb-blocked-backend-missing = { $kind } · OpenRGB missing
settings-rgb-blocked-not-listed = { $kind } · OpenRGB doesn't recognize it
settings-rgb-none = No components with RGB lighting were found.
settings-rgb-failed-list = Couldn't look for components: { $error }
settings-rgb-failed = Couldn't change the lighting
settings-rgb-dismiss = Close

# @dynamic: the id is built from the kind (`settings-rgb-kind-` + kind from `foo rgb`).
# @dynamic
settings-rgb-kind-motherboard = Motherboard
# @dynamic
settings-rgb-kind-dram = RAM
# @dynamic
settings-rgb-kind-gpu = Graphics card
# @dynamic
settings-rgb-kind-cooler = Cooling
# @dynamic
settings-rgb-kind-led-strip = LED strip
# @dynamic
settings-rgb-kind-keyboard = Keyboard
# @dynamic
settings-rgb-kind-keypad = Keypad
# @dynamic
settings-rgb-kind-mouse = Mouse
# @dynamic
settings-rgb-kind-mouse-mat = Mouse pad
# @dynamic
settings-rgb-kind-headset = Headset
# @dynamic
settings-rgb-kind-headset-stand = Headset stand
# @dynamic
settings-rgb-kind-gamepad = Gamepad
# @dynamic
settings-rgb-kind-light = Light
# @dynamic
settings-rgb-kind-speaker = Speaker
# @dynamic
settings-rgb-kind-case = Case
# @dynamic
settings-rgb-kind-storage = Storage
# @dynamic
settings-rgb-kind-microphone = Microphone
# @dynamic
settings-rgb-kind-accessory = Accessory
# @dynamic
settings-rgb-kind-other = Other component
