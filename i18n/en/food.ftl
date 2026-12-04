# food texts (see the table in the foo-i18n skill).

## What it writes to the log (journal)

food-already-running = food is already running at { $path }
food-listening = connected to { $compositor }, listening at { $path }
food-niri-config-created = there was no niri config: I created { $path } with foo's config and the theme colors (fooos setup rebuilds it from niri's default config)
food-listening-without-compositor = this session is not niri, Hyprland or Umbriel: continuing without workspaces or windows (everything else works); listening at { $path }
food-client-error = client: { $reason }
food-notifications-error = notifications: { $reason }
food-notifications-running = notification server running

## The errors it replies over the socket (the CLI and the UI show them)

food-state-unavailable = state unavailable
food-request-unknown = unknown request: { $request }
food-field-missing = the field "{ $field }" is missing
food-field-missing-number = the field "{ $field }" (a number) is missing
food-json-invalid = invalid JSON: { $reason }
food-launcher-action-invalid = the launcher action must be toggle, open or close
food-wallpaper-picker-action-invalid = the wallpaper picker action must be toggle, open or close
food-power-menu-action-invalid = the power menu action must be toggle, open or close
food-screenshot-tool-action-invalid = the screenshot bar action must be toggle, open or close
food-lock-state-invalid = `locked` must be true or false
food-logind-unavailable = could not listen to logind (locking with loginctl and before sleep will not work): { $reason }
food-lock-inhibit-reason = Lock the screen before sleeping
food-welcome-action-invalid = the welcome screen action must be toggle, open or close
food-notify-center-action-invalid = the notification center action must be toggle, open or close
food-osd-kind-invalid = the OSD must be volume, brightness, mic, layout or caps
food-settings-action-invalid = the settings action must be toggle, open or close
food-settings-tab-invalid = the settings tab is a lowercase name
food-date-invalid = "{ $field }" must be YYYY-MM-DD
food-range-invalid = { $max ->
    [one] the range must be 1 day
   *[other] the range must be from 1 to { $max } days
}
food-notifications-inactive = foo's notifications are not active: { $reason }
food-notifications-not-started = foo's notifications have not started yet
food-notify-timeout-invalid = "timeout" must be a number of milliseconds
food-notify-actions-not-a-list = "actions" must be a list
food-notify-action-incomplete = each action needs "key" and "label"
food-notify-progress-invalid = "progress" must be a number from 0 to 100
food-notify-replaces-id-invalid = "replaces_id" must be the number of a notification
food-notify-sound-invalid = "sound" must be a sound name (letters, digits, - and _)
food-notify-enabled-invalid = "enabled" must be true, false or "toggle"

## Calendar reminders

food-reminder-app = Calendar
food-reminder-now = Today at { $time } (now)
food-reminder-soon = Today at { $time } (in { $minutes } min)
food-reminder-now-at-place = Today at { $time } (now) · { $place }
food-reminder-soon-at-place = Today at { $time } (in { $minutes } min) · { $place }

## Night light

food-night-exited = night light: { $tool } exited ({ $status })
food-night-failed = night light: could not start { $tool }: { $reason }

food-rgb-restore-failed = RGB lighting: could not apply the saved lighting again: { $error }
food-rgb-server-exited = RGB lighting: the OpenRGB server exited
food-rgb-server-failed = RGB lighting: could not start the OpenRGB server: { $reason }
