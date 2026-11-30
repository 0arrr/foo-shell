# Texts of the Settings window and its search (see the foo-i18n skill table).
# Section titles are in sentence case: SectionTitle shows them in capitals.

## The window

settings-window-title = { -brand } · Settings
settings-sidebar-title = Settings
settings-search-placeholder = Search settings…  ( / )
settings-search-no-results = No setting has that name.
# Under each result: the tab and the section the setting is in.
settings-search-result-place = { $tab } › { $section }
settings-footer-hint = Changes apply instantly · Esc closes

## The tabs

settings-tab-bar = Bar
settings-tab-theme = Theme
settings-tab-wallpaper = Wallpaper
settings-tab-launcher = Launcher
settings-tab-notifications = Notifications
settings-tab-foodies = Foodies
settings-tab-system = System
settings-tab-animations = Animations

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

settings-bar-section-shape = Shape
settings-bar-style = Style
settings-bar-style-hint = A tab centered on the edge, or a strip along the whole edge.
settings-bar-style-notch = Tab
settings-bar-style-fill = Strip
settings-bar-position = Position
settings-bar-position-bottom = Bottom
settings-bar-position-top = Top
settings-bar-position-left = Left
settings-bar-position-right = Right
settings-bar-height = Thickness
settings-bar-height-hint = Height of the bar (or width, if it sits on a side).
settings-bar-width = Length
settings-bar-width-hint = How much of the edge it takes. Only matters with the “tab” style.
settings-bar-section-modules = Modules
# @dynamic Only in the search (SearchIndex.js): the order editor has no title.
settings-bar-layout = Module order
settings-bar-layout-help = Drag each module wherever you want: start, center or end (on a vertical bar: top, middle and bottom). Hidden ones are not shown. With the keyboard: pick a module with a click; ← → move it between parts, ↑ ↓ move it within its part and Del hides it.
settings-bar-layout-reset = Reset the order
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

settings-theme-section-theme = Theme
# @dynamic Only in the search (SearchIndex.js): the theme grid has no title.
settings-theme-name = Theme
settings-theme-auto-on-hint = The colors come from the wallpaper: turn that option off to use one of these themes.
settings-theme-section-wallpaper-colors = Colors from the wallpaper
settings-theme-auto = Take the colors from the wallpaper
settings-theme-auto-hint = Needs matugen. They change on their own when the wallpaper changes (Wallpaper tab).
settings-theme-mode = Light or dark
settings-theme-mode-dark = Dark
settings-theme-mode-light = Light
settings-theme-mode-auto = Based on the image
settings-theme-scheme = Scheme
settings-theme-scheme-hint = How vivid the colors are (tonal-spot is the softest; vibrant, the strongest).
settings-theme-section-windows = Windows
settings-theme-radius = Rounded corners
settings-theme-radius-hint = How round the window corners are (0 keeps them square). Applied by niri: its config has to include { -brand }'s file.
settings-theme-section-typography = Typography
settings-theme-font = Font family
settings-theme-font-hint = The name of an installed family. Default is Adwaita Mono, Taurus's. It applies instantly.
settings-theme-section-colors = Individual colors
settings-theme-colors-help = They override a color of the theme (or of the wallpaper). Written as #rrggbb; empty uses the theme's.
settings-theme-color-base = Background
settings-theme-color-surface = Surface
settings-theme-color-accent = Accent
settings-theme-color-text = Text
settings-theme-color-dim = Dim text
settings-theme-color-danger = Danger
settings-theme-reset = Back to the { -brand } theme

## Wallpaper

settings-wallpaper-section-wallpaper = Wallpaper
settings-wallpaper-enabled = Let { -brand } draw the wallpaper
settings-wallpaper-enabled-hint = When off, it draws nothing (in case you use another wallpaper program).
settings-wallpaper-video-on-battery = Video wallpaper on battery
settings-wallpaper-video-on-battery-hint = When off, a video wallpaper pauses while the computer is unplugged (uses less battery).
settings-wallpaper-no-image = No image
settings-wallpaper-previous = Previous
settings-wallpaper-next = Next
settings-wallpaper-random = Random
# @dynamic Only in the search (SearchIndex.js): it leads to the button below.
settings-wallpaper-pick = Pick from the folder
settings-wallpaper-pick-button = Pick from the folder…
settings-wallpaper-dir = Wallpaper folder
settings-wallpaper-dir-hint = Previous, next and random pick from here.
settings-wallpaper-dir-placeholder = ~/Pictures/Wallpapers
settings-wallpaper-dir-use = Use this folder
settings-wallpaper-section-auto = Change automatically
settings-wallpaper-interval = Change the wallpaper every
settings-wallpaper-interval-hint = Minutes. At 0 it does not change on its own. food does it, even if the shell restarts.
settings-wallpaper-order = In what order
settings-wallpaper-order-sequential = One after another
settings-wallpaper-order-random = Random
settings-wallpaper-section-monitors = Wallpaper per monitor
# @dynamic Only in the search (SearchIndex.js): the rows carry each monitor's name.
settings-wallpaper-monitors = Wallpaper per monitor
settings-wallpaper-monitors-help = Each monitor can have its own wallpaper; the ones that don't use the shared one (the theme colors come from that one).
settings-wallpaper-monitor-shared = uses the shared wallpaper
settings-wallpaper-monitor-unset = Use the shared one
settings-wallpaper-fit = Fit
settings-wallpaper-fit-fill = Fill
settings-wallpaper-fit-fit = Whole
settings-wallpaper-fit-stretch = Stretch
settings-wallpaper-fit-center = Centered

## Launcher

settings-launcher-section-launcher = Launcher
settings-launcher-terminal = Terminal
settings-launcher-terminal-hint = For applications that ask for one. Empty: the one in $TERMINAL or the first installed.
settings-launcher-results = Results
settings-launcher-results-hint = How many are shown at once.
settings-launcher-section-files = File search
settings-launcher-files = Search files
settings-launcher-files-hint = With the “f ” prefix in the launcher. When off, no folder is scanned.
settings-launcher-files-roots = Folders
settings-launcher-files-roots-hint = Separated by commas. Empty: your home folder.
settings-launcher-files-roots-placeholder = ~/Documents, /mnt/data

## Notifications

settings-notifications-section-cards = Cards
settings-notifications-position = Corner
settings-notifications-position-top-left = Top left
settings-notifications-position-top-right = Top right
settings-notifications-position-bottom-left = Bottom left
settings-notifications-position-bottom-right = Bottom right
settings-notifications-monitors = Monitors
settings-notifications-monitors-hint = On which ones the cards are shown.
settings-notifications-monitors-focused = The focused one
settings-notifications-monitors-all = All
settings-notifications-group = Group by application
settings-notifications-group-hint = The newest card of each application is shown, plus “N more” to open the rest.
settings-notifications-timeout = Duration
settings-notifications-timeout-hint = Seconds a normal card stays visible.
settings-notifications-max-visible = At once
settings-notifications-max-visible-hint = How many cards are shown together.
settings-notifications-section-history = History and sound
settings-notifications-history = History
settings-notifications-history-hint = How many notifications are kept.
settings-notifications-sound = Sound
settings-notifications-sound-hint = The one the application asks for. Needs pw-play, paplay or canberra-gtk-play.
settings-notifications-sound-volume = Sound volume
settings-notifications-sound-volume-hint = Specific to notifications: it does not change the system volume.
settings-notifications-default-sound = Default sound
settings-notifications-default-sound-hint = A theme sound (for example message-new-instant) for those that ask for none. Empty: none.

## Foodies

settings-foodies-section-foodies = Foodies
settings-foodies-enabled = Show the foodies
settings-foodies-enabled-hint = One foodie per running AI agent; its subagents are the little ones.
settings-foodies-connect-agents = Connect agents automatically
settings-foodies-connect-agents-hint = On startup, food adds the Claude Code hooks and the OpenCode plugin.
settings-foodies-section-dock = Above the dock
settings-foodies-dock = In a screen corner
settings-foodies-dock-hint = Standing above the dock, with a bubble when their state changes.
settings-foodies-corner = Corner
settings-foodies-corner-top-left = Top left
settings-foodies-corner-top-right = Top right
settings-foodies-corner-bottom-left = Bottom left
settings-foodies-corner-bottom-right = Bottom right
settings-foodies-size = Size
settings-foodies-size-hint = The little ones are a bit smaller.
settings-foodies-section-bar = In the bar
settings-foodies-bar = Mini-foodies and agents panel
settings-foodies-bar-hint = The bar's “Foodies” module; a click opens the list of agents.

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
settings-animations-section-ideas = Could be added
settings-animations-idea-tabs = Tab switching
settings-animations-idea-tabs-hint = A short fade when switching tabs in the launcher and in settings.
settings-animations-idea-rows = Rows that come and go
settings-animations-idea-rows-hint = Networks, devices and events that enter or leave a list slide instead of jumping.
settings-animations-idea-workspace = Active workspace
settings-animations-idea-workspace-hint = The colored pill slides from one workspace to the next.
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
settings-search-animations-idea-tabs = ideas soon future fade launcher settings tabs
# @dynamic
settings-search-animations-idea-rows = ideas soon future lists networks devices events
# @dynamic
settings-search-animations-idea-workspace = ideas soon future workspaces pill slide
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
