# Texts for system (see the foo-i18n skill table).

## External tools

system-tool-missing = { $tool } is missing ({ $what })
system-tool-failed = { $tool } couldn't complete the operation
system-tool-timeout = { $program } didn't respond in time

## Bluetooth

system-bluetooth-no-adapter = no Bluetooth adapter (BlueZ) is responding
system-bluetooth-no-paired-device = there's no paired device named { $name }
system-bluetooth-ambiguous-device = there are several devices named { $name }: use the address

## Brightness

system-brightness-no-device = there's no display with adjustable brightness (/sys/class/backlight is empty)
system-brightness-write-failed = couldn't change the brightness: can't write to { $path } ({ $error })
system-brightness-both-failed = couldn't change the brightness: logind failed ({ $logind_error }); can't write to { $path } either ({ $error })

## External monitors (DDC/CI)

# What's needed to adjust external monitor brightness (goes in parentheses after "ddcutil is missing").
system-ddc-requirement = external monitor brightness over DDC/CI: install it and load the i2c-dev module
system-ddc-no-brightness = monitor { $id } didn't report its brightness

## Calendar events

system-events-create-dir-failed = couldn't create { $path }: { $error }
system-events-serialize-failed = couldn't save the events: { $error }
system-events-write-failed = couldn't write { $path }: { $error }
system-events-save-failed = couldn't save { $path }: { $error }
system-events-place-too-long = the place must be at most { $max } characters, with no control characters
system-events-notes-too-long = the notes must be at most { $max } characters, with no control characters
system-events-invalid-end-time = the end time is HH:MM (got { $value })
system-events-end-without-start = an end time needs a start time
system-events-end-before-start = the event must end after it starts (on the same day)
system-events-invalid-title = the title must be 1 to { $max } characters
system-events-invalid-date = the date is YYYY-MM-DD (got { $value })
system-events-invalid-time = the time is HH:MM (got { $value })
system-events-too-many = { $max ->
    [one] there's already { $max } event of your own (the maximum)
   *[other] there are already { $max } events of your own (the maximum)
}
# The title of an event from an .ics file that has none.
system-events-untitled = (untitled)

## Players (MPRIS)

system-media-empty-player-name = the player name is empty
system-media-player-not-found = there's no player called "{ $name }" (available: { $players })
system-media-player-not-found-none = there's no player called "{ $name }" (none are open)
system-media-player-ambiguous = "{ $name }" is ambiguous: it matches { $players }
system-media-no-session-bus = there's no D-Bus session bus: { $error }
system-media-connect-failed = couldn't connect to { $address }: { $error }
system-media-players-not-responding = the players aren't responding
system-media-no-player = there's no player open
system-media-player-timeout = { $player } didn't respond
system-media-cannot-play-pause = { $player } can't play or pause right now
system-media-cannot-play = { $player } can't play right now
system-media-cannot-pause = { $player } can't pause right now
system-media-cannot-next = { $player } can't skip to the next one right now
system-media-cannot-previous = { $player } can't go back to the previous one right now
system-media-cannot-seek = { $player } can't seek right now
system-media-cannot-shuffle = { $player } can't change shuffle (it doesn't support it)
system-media-cannot-loop = { $player } can't change repeat (it doesn't support it)
system-media-cannot-volume = { $player } can't change the volume (it doesn't support it)
system-media-cannot-raise = { $player } can't bring its window to the front right now
system-media-talk-failed = couldn't talk to { $player }: { $error }
system-media-position-failed = couldn't read the position of { $player }: { $error }
system-media-command-rejected = { $player } rejected the command: { $error }
system-media-property-rejected = { $player } rejected the change to { $property }: { $error }

## Network

system-network-missing-ssid = the network name is missing
system-network-no-active-wifi = there's no active Wi-Fi connection
system-network-saved-not-found = there's no saved network called { $name }
system-network-saved-ambiguous = there are several saved networks called { $name }: use the UUID

## Audio mixer

system-audio-device-not-found = there's no audio output or input { $device }

## Bluetooth pairing

system-pairing-authentication-failed = authentication failed (wrong PIN?)
system-pairing-rejected = the device rejected the pairing
system-pairing-device-timeout = timed out waiting for the device
system-pairing-already-paired = the device is already paired
system-pairing-in-progress = a pairing is already in progress
system-pairing-connection-failed = couldn't connect to the device (is it in pairing mode and nearby?)
system-pairing-adapter-not-ready = the Bluetooth adapter isn't ready
system-pairing-dbus-unavailable = couldn't connect to D-Bus
system-pairing-bluetooth-off = Bluetooth is off: turn it on first
system-pairing-target-already-paired = { $name } is already paired
system-pairing-target-not-seen = I didn't see any device named { $name }: put the device in pairing mode and search again
system-pairing-pin-required = the device is asking for a PIN
system-pairing-timeout = timed out waiting for the pairing

## Weather (Open-Meteo)

# The weather condition for the WMO code Open-Meteo sends (shown on the weather card).
system-weather-clear = Clear sky
system-weather-mainly-clear = Mainly clear
system-weather-partly-cloudy = Partly cloudy
system-weather-overcast = Overcast
system-weather-fog = Fog
system-weather-drizzle = Drizzle
system-weather-freezing-drizzle = Freezing drizzle
system-weather-rain-light = Light rain
system-weather-rain = Rain
system-weather-rain-heavy = Heavy rain
system-weather-freezing-rain = Freezing rain
system-weather-snow = Snow
system-weather-showers = Rain showers
system-weather-snow-showers = Snow showers
system-weather-storm = Thunderstorm
system-weather-storm-hail = Thunderstorm with hail
system-weather-unknown = No data
system-weather-bad-reply = Open-Meteo sent a reply I don't understand: { $reason }
system-weather-no-city = there's no city for the weather: pick one with foo weather set-city <city>
system-weather-city-not-found = Open-Meteo found no place called “{ $text }”
system-weather-search-invalid = type a city name (up to { $max } characters, on one line)

## Power profile

system-power-profile-invalid = the profile is { $valid } (got “{ $value }”)
system-power-profile-unsupported = this machine doesn't offer the { $value } profile

## RGB lighting

system-rgb-requirement = RGB lighting: install the openrgb package
system-rgb-invalid-color = the color must be hexadecimal RRGGBB (got “{ $value }”)
system-rgb-invalid-brightness = brightness is a number from 0 to 100 (got “{ $value }”)
system-rgb-not-found = there is no lighting component “{ $device }” (see `foo rgb`)
system-rgb-not-controllable = “{ $device }” was detected but can't be controlled: OpenRGB doesn't recognize it
system-rgb-unknown-mode = “{ $device }” has no “{ $mode }” mode; it has: { $modes }
system-rgb-no-permission = no permission to write { $path }
