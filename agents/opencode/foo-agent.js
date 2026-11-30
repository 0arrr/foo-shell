// foo: les cuenta a los foodies (las mascotas de los agentes) lo que hace OpenCode.
//
// Traduce eventos de OpenCode a `foo agent set ...` (ver docs/agents.md). No decide nada: solo
// avisa en qué anda cada sesión. Si `foo` o `food` no están, no pasa nada: ni rompe ni frena a
// OpenCode. Hecho para OpenCode 2.x (`setup(ctx)`); instalación y límites en README.md.
//
// De lo que pasa en OpenCode solo se usa el nombre de la herramienta, el nombre del archivo (sin
// carpetas), el programa que corre la terminal (sin argumentos) y el dominio de una página. Nunca el
// texto del pedido, el comando entero ni lo que se busca: pueden tener datos privados.
//
// Con FOO_AGENT_DEBUG=1 anota en `$XDG_RUNTIME_DIR/foo/opencode-events.log` el tipo de cada evento
// y los nombres de sus campos (sin contenido), para comprobar que los eventos son los esperados.

import { spawn, spawnSync } from "node:child_process"
import { appendFileSync, mkdirSync } from "node:fs"
import { join } from "node:path"

const AGENT = "opencode"
const FOO = process.env.FOO_BIN || "foo"
// `food` descarta las sesiones sin novedades a los 10 minutos: se repite un estado igual pasado un rato.
const REFRESH_MS = 2 * 60 * 1000
// Lo más que se espera a que `foo` termine antes de seguir con el siguiente aviso.
const CALL_TIMEOUT_MS = 1500

const READING = new Set(["read", "list", "ls"])
const SEARCHING = new Set(["grep", "glob", "codesearch"])
const BROWSING = new Set(["webfetch", "websearch"])
const BUILDING = new Set(["edit", "write", "patch", "multiedit", "apply_patch", "notebookedit"])
const RUNNING = new Set(["bash", "shell"])
const DELEGATING = new Set(["task", "agent"])

function baseName(path) {
  return typeof path === "string" ? path.replace(/\/+$/, "").split("/").pop() || undefined : undefined
}

// El estado de los foodies para una herramienta, y qué está tocando: [estado, tipo, objetivo].
function forTool(tool, input) {
  const name = String(tool || "").toLowerCase()
  const field = (...keys) => keys.map((k) => input?.[k]).find((v) => typeof v === "string")
  if (READING.has(name)) return ["reading", "reading", baseName(field("filePath", "file_path", "path"))]
  if (SEARCHING.has(name)) return ["reading", "searching", baseName(field("path"))]
  if (BUILDING.has(name)) return ["building", "editing", baseName(field("filePath", "file_path", "path"))]
  if (RUNNING.has(name)) return ["running", "running", program(field("command"))]
  if (BROWSING.has(name)) return ["browsing", "browsing", name === "webfetch" ? host(field("url")) : undefined]
  if (DELEGATING.has(name)) return ["delegating", "delegating", field("subagent_type", "agent")]
  // MCP, todos y lo que no se conozca: el agente está pensando.
  return ["thinking"]
}

// La primera palabra de un comando que no es una variable, sin carpeta; nada de argumentos.
function program(command) {
  if (typeof command !== "string") return undefined
  const word = command.split(/\s+/).find((w) => w && !w.includes("=") && w !== "sudo" && w !== "env")
  const name = baseName(word)
  return name && /^[A-Za-z0-9._+-]+$/.test(name) ? name : undefined
}

function host(url) {
  if (typeof url !== "string") return undefined
  try {
    return new URL(url).hostname || undefined
  } catch {
    return undefined
  }
}

// Los avisos salen de a uno y en orden (un `foo` por vez), sin hacer esperar a OpenCode.
let queue = Promise.resolve()
const sent = new Map() // sesión -> { key, at }

// Los `foo` lanzados que todavía no terminaron, y si OpenCode se está cerrando.
const inflight = new Set()
let closing = false

function run(args) {
  return new Promise((resolve) => {
    if (closing) return resolve()
    let finished = false
    const finish = () => {
      if (finished) return
      finished = true
      clearTimeout(timer)
      resolve()
    }
    const timer = setTimeout(finish, CALL_TIMEOUT_MS)
    try {
      const child = spawn(FOO, args, { stdio: "ignore" })
      inflight.add(child)
      child.on("error", finish)
      child.on("exit", () => {
        inflight.delete(child)
        finish()
      })
    } catch {
      finish()
    }
  })
}

function report(session, state, kind, target) {
  if (typeof session !== "string" || !session) return
  const key = `${state}|${kind ?? ""}|${target ?? ""}`
  const previous = sent.get(session)
  const now = Date.now()
  if (previous && previous.key === key && now - previous.at < REFRESH_MS) return
  sent.set(session, { key, at: now })

  const args = ["agent", "set", state, "--agent", AGENT, "--session", session]
  if (kind && target) args.push("--activity", kind, "--target", target)
  queue = queue.then(() => run(args)).catch(() => {})
}

function forget(session) {
  if (typeof session !== "string" || !session) return
  sent.delete(session)
  queue = queue.then(() => run(["agent", "clear", "--agent", AGENT, "--session", session])).catch(() => {})
}

// Al cerrar OpenCode no hay tiempo para avisos asíncronos: se borran las sesiones en seco.
function forgetAllNow() {
  // Un aviso ya lanzado podría llegar a `food` después del borrado y dejar la sesión colgada (pasaba
  // cuando OpenCode terminaba a los pocos milisegundos de un `session.execution.succeeded`).
  closing = true
  for (const child of inflight) {
    try {
      child.kill("SIGKILL")
    } catch {
      // Ya terminó.
    }
  }
  inflight.clear()
  for (const session of sent.keys()) {
    try {
      spawnSync(FOO, ["agent", "clear", "--agent", AGENT, "--session", session], {
        stdio: "ignore",
        timeout: 500,
      })
    } catch {
      // Sin `foo` no hay nada que borrar.
    }
  }
  sent.clear()
}

function debug(event) {
  if (process.env.FOO_AGENT_DEBUG !== "1") return
  try {
    const dir = join(process.env.XDG_RUNTIME_DIR || "/tmp", "foo")
    mkdirSync(dir, { recursive: true })
    const data = event?.data && typeof event.data === "object" ? Object.keys(event.data).join(",") : ""
    appendFileSync(join(dir, "opencode-events.log"), `${Date.now()} ${event?.type} data=[${data}]\n`)
  } catch {
    // La depuración nunca rompe nada.
  }
}

// La sesión de un evento. Los eventos de sesión de OpenCode 2.x traen `data.sessionID`.
function sessionOf(event) {
  const data = event?.data
  const id = data?.sessionID ?? data?.session?.id ?? data?.request?.sessionID
  return typeof id === "string" ? id : undefined
}

function onEvent(event) {
  debug(event)
  const session = sessionOf(event)
  switch (event?.type) {
    // Un pedido del usuario (la forma de este evento la confirma el plugin de Engram).
    case "session.inbox.enqueued":
      if (event.data?.item?.type === "user") report(session, "thinking")
      break
    case "session.created":
      report(session, "hello")
      break
    case "session.execution.started":
      report(session, "thinking")
      break
    case "session.execution.succeeded":
      report(session, "done")
      break
    case "session.execution.failed":
      report(session, "error")
      break
    case "session.execution.interrupted":
      report(session, "idle")
      break
    case "permission.asked":
      report(session, "waiting")
      break
    case "permission.replied":
      report(session, "thinking")
      break
    case "session.deleted":
      forget(session)
      break
  }
}

// Si la conexión de eventos se corta (se reinicia el servidor), reconecta con espera creciente.
const RETRY_MIN_MS = 50
const RETRY_MAX_MS = 5000

function pause(ms, signal) {
  return new Promise((resolve) => {
    if (signal.aborted) return resolve()
    const done = () => {
      clearTimeout(timer)
      signal.removeEventListener("abort", done)
      resolve()
    }
    const timer = setTimeout(done, ms)
    signal.addEventListener("abort", done, { once: true })
  })
}

async function setup(ctx) {
  const abort = new AbortController()
  const registrations = []

  // Los avisos de herramientas no hacen esperar a OpenCode ni pueden hacerlo fallar.
  registrations.push(
    await ctx.tool.hook("execute.before", async (call) => {
      try {
        report(call.sessionID, ...forTool(call.tool, call.input))
      } catch {
        // Nunca rompe la herramienta.
      }
    }),
  )
  registrations.push(
    await ctx.tool.hook("execute.after", async (call) => {
      try {
        report(call.sessionID, "thinking")
      } catch {
        // Nunca rompe la herramienta.
      }
    }),
  )

  const listening = (async () => {
    let retry = RETRY_MIN_MS
    while (!abort.signal.aborted) {
      try {
        for await (const event of ctx.event.subscribe({ signal: abort.signal })) {
          if (abort.signal.aborted) break
          if (event?.type !== "server.connected") retry = RETRY_MIN_MS
          try {
            onEvent(event)
          } catch {
            // Un evento que falla no corta el seguimiento.
          }
        }
      } catch {
        // Lo que pasó mientras estaba desconectado se pierde.
      }
      if (abort.signal.aborted) break
      await pause(retry, abort.signal)
      retry = Math.min(retry * 2, RETRY_MAX_MS)
    }
  })()

  process.once("exit", forgetAllNow)

  return async () => {
    abort.abort()
    process.removeListener("exit", forgetAllNow)
    await Promise.all(registrations.map((registration) => registration.dispose()))
    await listening
    forgetAllNow()
  }
}

export default { id: "foo-agent", setup }
