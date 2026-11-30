# Los foodies: las mascotas que muestran qué hace cada agente de IA.

# @dynamic: el id se arma con el estado (`foodie-state-` + estado).
foodie-state-hello = ¡Hola!
# @dynamic
foodie-state-idle = Esperando
# @dynamic
foodie-state-sleeping = Durmiendo
# @dynamic
foodie-state-thinking = Pensando
# @dynamic
foodie-state-reading = Leyendo
# @dynamic
foodie-state-building = Construyendo
# @dynamic
foodie-state-running = Ejecutando
# @dynamic
foodie-state-browsing = Buscando en la web
# @dynamic
foodie-state-delegating = Delegando
# @dynamic
foodie-state-waiting = Te necesita
# @dynamic
foodie-state-done = ¡Listo!
# @dynamic
foodie-state-error = Algo falló
# @dynamic
foodie-state-bye = Chau

# @dynamic: el id se arma con la especie (`foodie-species-` + especie).
foodie-species-robot = Robotín
# @dynamic
foodie-species-drop = Gota
# @dynamic
foodie-species-cat = Michi
# @dynamic
foodie-species-owl = Búho
# @dynamic
foodie-species-ghost = Fantasmita
# @dynamic
foodie-species-bunny = Conejo
# @dynamic
foodie-species-octopus = Pulpo
# @dynamic
foodie-species-mushroom = Hongo

foodie-panel-title = Agentes
foodie-panel-count = { $count ->
    [one] 1 agente
   *[other] { $count } agentes
}
foodie-panel-empty = Ningún agente trabajando. Cuando abras uno, aparece acá con su foodie.
foodie-bar-button = Agentes
foodie-bar-working = { $count ->
    [0] Nadie trabajando
    [one] 1 trabajando
   *[other] { $count } trabajando
}
foodie-bar-needs-you = { $count ->
    [one] 1 te necesita
   *[other] { $count } te necesitan
}
foodie-bar-more = +{ $count }
foodie-name-project = { $name } · { $project }
foodie-subagent = Subagente
foodie-since-seconds = { $seconds } s
foodie-since-minutes = { $minutes } min
foodie-since-hours = { $hours } h

# Qué está haciendo, según lo que manda el hook (`activity.kind` y `activity.target`).
# @dynamic
foodie-detail-editing = Editando { $target }
# @dynamic
foodie-detail-reading = Leyendo { $target }
# @dynamic
foodie-detail-searching = Buscando { $target }
# @dynamic
foodie-detail-running = $ { $target }
# @dynamic
foodie-detail-browsing = Buscando: { $target }
# @dynamic
foodie-detail-delegating = Subagente: { $target }
# @dynamic
foodie-detail-permission = Pide permiso: { $target }
# @dynamic
foodie-detail-failed = Falló { $target }
