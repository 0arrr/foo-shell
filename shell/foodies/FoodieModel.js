// Ayudas de los foodies que no dibujan: especies, orden, textos de tiempo y el resumen de la barra.
//
// Un agente (lo que manda food en `agents`, ver docs/foodies.md) es:
//   { id, agent, name, project, species, state, activity: { kind, target }, parent, since }
// `species` lo elige food (el primer agente trae a Robotín); si falta, se elige acá igual.
.pragma library

.import "FoodieDraw.js" as Draw

// La especie de cada agente: la que trae, o la primera libre (Robotín para el primero).
function withSpecies(agents) {
    const used = [];
    agents.forEach(a => { if (Draw.isSpecies(a.species)) used.push(a.species); });
    return agents.map((a, i) => {
        if (Draw.isSpecies(a.species)) return a;
        const free = Draw.SPECIES.find(s => used.indexOf(s) < 0) || Draw.SPECIES[i % Draw.SPECIES.length];
        used.push(free);
        const copy = Object.assign({}, a);
        copy.species = free;
        return copy;
    });
}

// En el orden en que llegaron, como en el artboard (los agentes en el orden en que se crearon y cada
// cría al final, cuando nace). `food` da la especie en ese orden (la primera libre: Robotín para el
// primero), así que el orden de las especies es el de llegada. Sirve para el dock y el panel.
function ordered(agents) {
    const rank = a => {
        const i = Draw.SPECIES.indexOf(a.species);
        return i < 0 ? Draw.SPECIES.length : i;
    };
    return agents.map((a, i) => ({ a: a, i: i }))
        .sort((x, y) => rank(x.a) - rank(y.a) || x.i - y.i)
        .map(x => x.a);
}

// Los de la barra: primero los principales y después las crías (cada grupo en orden de llegada).
function barOrder(agents) {
    const all = ordered(agents);
    return all.filter(a => !a.parent).concat(all.filter(a => a.parent));
}

// Trabajando es todo lo que no está quieto ni dormido (como en el artboard).
function isBusy(a) {
    return ["idle", "sleeping"].indexOf(a.state) < 0;
}

// Cuánto hace, en el idioma de la UI: `tr` es Tr.t. Como el artboard: segundos y después minutos;
// con `hours` (foodies.extras), las horas pasada la hora.
function since(tr, ms, now, hours) {
    const s = Math.max(0, Math.round((now - ms) / 1000));
    if (s < 60) return tr("foodie-since-seconds", { seconds: s });
    if (s < 3600 || !hours) return tr("foodie-since-minutes", { minutes: Math.floor(s / 60) });
    return tr("foodie-since-hours", { hours: Math.floor(s / 3600) });
}

// «Claude Code · foo» o solo el nombre.
function title(tr, a) {
    const name = a.parent && !a.name ? tr("foodie-subagent") : (a.name || a.agent || "");
    return a.project ? tr("foodie-name-project", { name: name, project: a.project }) : name;
}

var ACTIVITIES = ["editing", "reading", "searching", "running", "browsing", "delegating", "permission", "failed"];

// Lo que dice la etiqueta: la actividad que manda el hook (`{ kind, target }`, se traduce acá) o el
// nombre del estado.
function detail(tr, a) {
    const act = a.activity;
    if (act && ACTIVITIES.indexOf(act.kind) >= 0 && act.target)
        return tr("foodie-detail-" + act.kind, { target: act.target });
    return tr("foodie-state-" + (Draw.isState(a.state) ? a.state : "thinking"));
}

// El texto corto de la barra: «1 te necesita» gana sobre «3 trabajando».
function summary(tr, agents) {
    const need = agents.filter(a => a.state === "waiting").length;
    if (need > 0) return tr("foodie-bar-needs-you", { count: need });
    return tr("foodie-bar-working", { count: agents.filter(isBusy).length });
}

// Los nombres de los agentes conocidos (son nombres propios: no se traducen). Uno desconocido se
// muestra con su id.
var AGENT_NAMES = {
    "claude": "Claude Code",
    "claude-code": "Claude Code",
    "codex": "Codex",
    "opencode": "OpenCode",
    "gemini": "Gemini CLI",
    "gemini-cli": "Gemini CLI"
};

// Lo que devuelve food (`{"request":"agent"}`, ver docs/food-protocol.md) pasado a la lista de agentes
// de los foodies. El id es `agente/sesión` porque dos agentes pueden usar la misma sesión.
function fromStatus(status) {
    const sessions = (status && status.sessions) || [];
    return sessions.map(s => ({
        id: s.agent + "/" + s.session,
        agent: s.agent,
        session: s.session,
        name: s.parent ? "" : (AGENT_NAMES[s.agent] || s.agent),
        project: s.project || "",
        species: s.species,
        state: s.state,
        activity: s.activity || null,
        parent: s.parent ? s.agent + "/" + s.parent : null,
        since: s.since_ms || s.updated_ms || 0
    }));
}
