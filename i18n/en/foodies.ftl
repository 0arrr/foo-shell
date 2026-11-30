# The foodies: the mascots that show what each AI agent is doing.

# @dynamic: the id is built from the state (`foodie-state-` + state).
foodie-state-hello = Hi!
# @dynamic
foodie-state-idle = Waiting
# @dynamic
foodie-state-sleeping = Sleeping
# @dynamic
foodie-state-thinking = Thinking
# @dynamic
foodie-state-reading = Reading
# @dynamic
foodie-state-building = Building
# @dynamic
foodie-state-running = Running
# @dynamic
foodie-state-browsing = Browsing the web
# @dynamic
foodie-state-delegating = Delegating
# @dynamic
foodie-state-waiting = Needs you
# @dynamic
foodie-state-done = Done!
# @dynamic
foodie-state-error = Something broke
# @dynamic
foodie-state-bye = Bye

# @dynamic: the id is built from the species (`foodie-species-` + species).
foodie-species-robot = Robotín
# @dynamic
foodie-species-drop = Drop
# @dynamic
foodie-species-cat = Kitty
# @dynamic
foodie-species-owl = Owl
# @dynamic
foodie-species-ghost = Ghostie
# @dynamic
foodie-species-bunny = Bunny
# @dynamic
foodie-species-octopus = Octopus
# @dynamic
foodie-species-mushroom = Mushroom

foodie-panel-title = Agents
foodie-panel-count = { $count ->
    [one] 1 agent
   *[other] { $count } agents
}
foodie-panel-empty = No agents working. When you open one, it shows up here with its foodie.
foodie-bar-button = Agents
foodie-bar-working = { $count ->
    [0] Nobody working
    [one] 1 working
   *[other] { $count } working
}
foodie-bar-needs-you = { $count ->
    [one] 1 needs you
   *[other] { $count } need you
}
foodie-bar-more = +{ $count }
foodie-name-project = { $name } · { $project }
foodie-subagent = Subagent
foodie-since-seconds = { $seconds } s
foodie-since-minutes = { $minutes } min
foodie-since-hours = { $hours } h

# What it is doing, from what the hook sends (`activity.kind` and `activity.target`).
# @dynamic
foodie-detail-editing = Editing { $target }
# @dynamic
foodie-detail-reading = Reading { $target }
# @dynamic
foodie-detail-searching = Searching { $target }
# @dynamic
foodie-detail-running = $ { $target }
# @dynamic
foodie-detail-browsing = Searching: { $target }
# @dynamic
foodie-detail-delegating = Subagent: { $target }
# @dynamic
foodie-detail-permission = Needs permission: { $target }
# @dynamic
foodie-detail-failed = { $target } failed
