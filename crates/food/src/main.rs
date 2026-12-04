//! `food`: el daemon de foo.
//!
//! Se conecta al compositor, mantiene un [`Snapshot`] al día aplicando eventos y
//! lo sirve por un socket Unix con JSON por línea. Protocolo: docs/protocolo-food.md.
//!
//! Si el compositor corta la conexión, `food` termina con error; el servicio de
//! systemd lo vuelve a levantar.

mod agent;
mod dock;
mod lock;
mod media;
mod night;
mod notify;
mod reminders;
mod rgb;
mod slideshow;
mod weather;

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use foo_apps::launcher::{self, Context, FilesState, Mode, Tab, WindowInfo};
use foo_apps::{desktop, files, history, packages, search, App, History, Sources};
use foo_compositor::{connect_or_detached, Event, Snapshot};
use foo_i18n::t;
use foo_system::{audio, battery, bluetooth, brightness, network, System};
use serde_json::{json, Value};

type State = Arc<Mutex<Snapshot>>;
type Subscribers = Arc<Mutex<Vec<UnixStream>>>;
type SystemState = Arc<Mutex<System>>;
type AppsState = Arc<Mutex<Vec<App>>>;
type FilesIndex = Arc<Mutex<FilesCache>>;
type PackageCache = Arc<PackageSearch>;

/// Lo que `food` guarda para buscar paquetes: las búsquedas ya hechas y el índice de los
/// repositorios de pacman en memoria.
#[derive(Default)]
struct PackageSearch {
    results: Mutex<HashMap<String, (Instant, packages::Found)>>,
    index: Mutex<RepoIndexState>,
}

/// El índice de los repositorios (`pacman -Ss .` una vez, en vez de `pacman -Ss <texto>` en cada
/// búsqueda) y si se está armando uno.
#[derive(Default)]
struct RepoIndexState {
    index: Option<Arc<packages::RepoIndex>>,
    building: bool,
}

/// Cuánto se guarda una búsqueda de paquetes (el AUR depende de la red y la interfaz repite la
/// búsqueda al borrar o corregir). Si hubo avisos (el AUR falló) se guarda poco, para reintentar.
const PACKAGES_TTL: Duration = Duration::from_secs(300);
const PACKAGES_TTL_WITH_NOTES: Duration = Duration::from_secs(20);
const PACKAGES_CACHE_MAX: usize = 64;

/// Cuánto vale un índice de archivos antes de armar uno nuevo (segundos).
const FILES_MAX_AGE: u64 = 600;

/// El índice de archivos del lanzador. Se arma la primera vez que se busca un archivo.
#[derive(Default)]
struct FilesCache {
    index: Option<Arc<files::Index>>,
    /// Se está armando uno (en otro hilo).
    building: bool,
    /// Las carpetas con las que se armó, para saber si la configuración cambió.
    roots: Vec<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("food: {e}");
            ExitCode::FAILURE
        }
    }
}

fn socket_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("foo")
        .join("food.sock")
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Los avisos y los errores de `food` salen en el idioma de la configuración; `watch_config` lo
    // vuelve a fijar cuando la configuración cambia.
    foo_i18n::set_language(foo_config::load().unwrap_or_default().language.as_str());
    let compositor = connect_or_detached()?;
    let state: State = Arc::new(Mutex::new(compositor.snapshot()?));
    let subscribers: Subscribers = Arc::default();
    let system: SystemState = Arc::new(Mutex::new(System::read()));
    let sources = Sources::from_env();
    let apps: AppsState = Arc::new(Mutex::new(desktop::load(&sources)));
    let files_cache: FilesIndex = Arc::default();
    let packages_cache: PackageCache = Arc::default();
    // El índice de los repositorios se arma ahora, en otro hilo: la primera búsqueda ya lo encuentra.
    let _ = repo_index(&packages_cache, &search_path());

    // Las skills y subagentes de foo en los agentes que ya se usan: así los que llegan con una actualización
    // aparecen solos (ADR 0049). En otro hilo y sin importar si falla: no frena el arranque.
    std::thread::spawn(|| {
        let _ = foo_agent::skills::sync(&foo_agent::skills::Env::system(), &[]);
    });

    // Los agentes que ya se usan (Claude Code, OpenCode) quedan conectados con los foodies. Se apaga
    // con `foo config set foodies.connect_agents false`.
    std::thread::spawn(|| {
        if foo_config::load().map(|c| c.foodies.connect_agents).unwrap_or(true) {
            let _ = foo_agent::connect::connect(&foo_agent::skills::Env::system());
        }
    });

    // Las luces RGB: el servidor de OpenRGB (así cada cambio es inmediato) y lo que se eligió en
    // Ajustes › RGB, que muchas controladoras olvidan al apagarse (ADR 0040).
    rgb::start();

    // En niri sin config propia (la de sistema de foo, ADR 0022), se crea una que también incluye los
    // colores del tema, así el borde de la ventana activa sigue al fondo (ADR 0026). Antes se escriben
    // los colores: niri no carga un `include` que falta. Una config que ya está no se toca nunca.
    if compositor.name() == "niri" {
        std::thread::spawn(|| {
            let Ok(config) = foo_config::load() else { return };
            let _ = foo_config::export::apply(&config, &foo_config::theme::resolve(&config));
            let env = foo_config::export::Env::system();
            let niri_dir = std::path::Path::new("/usr/share/foo/compositors/niri");
            if let Ok(true) = foo_config::export::ensure_niri_config(&env, niri_dir) {
                let path = env.config_home.join("niri/config.kdl").display().to_string();
                eprintln!("food: {}", t!("food-niri-config-created", path = path));
            }
        });
    }

    let path = socket_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if UnixStream::connect(&path).is_ok() {
        return Err(t!("food-already-running", path = path.display().to_string()).into());
    }
    // Si el socket existe pero nadie responde, quedó de una ejecución anterior.
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    if compositor.name() == "none" {
        eprintln!("food: {}", t!("food-listening-without-compositor", path = path.display().to_string()));
    } else {
        eprintln!(
            "food: {}",
            t!("food-listening", compositor = compositor.name(), path = path.display().to_string())
        );
    }

    {
        let state = Arc::clone(&state);
        let system = Arc::clone(&system);
        let apps = Arc::clone(&apps);
        let files_cache = Arc::clone(&files_cache);
        let packages_cache = Arc::clone(&packages_cache);
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || {
            accept_loop(listener, state, system, apps, files_cache, packages_cache, subscribers)
        });
    }
    {
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || watch_config(&subscribers));
    }
    {
        let system = Arc::clone(&system);
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || watch_system(&system, &subscribers));
    }
    // El clima de Open-Meteo (solo si `weather.enabled` y hay ciudad), dentro del estado del sistema.
    weather::start(Arc::clone(&system), Arc::clone(&subscribers));
    thread::spawn(move || watch_apps(&apps, &sources));
    {
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || agent::watch(&|line| broadcast_line(&subscribers, line)));
    }
    // Cambiar el fondo solo, si `wallpaper.interval` lo pide.
    slideshow::start();
    // La luz nocturna: mantiene corriendo wlsunset (o gammastep, o hyprsunset) si está encendida.
    night::start(compositor.name());
    // Avisar de los eventos del calendario unos minutos antes.
    reminders::start();
    {
        // La pantalla de bloqueo: la señal `Lock` de logind y bloquear antes de suspender.
        let subscribers = Arc::clone(&subscribers);
        lock::start(Arc::new(move |line| broadcast_line(&subscribers, line)));
    }
    {
        // Los reproductores de música (MPRIS): un hilo propio, aparte del del sistema.
        let subscribers = Arc::clone(&subscribers);
        media::start(Arc::new(move |line| broadcast_line(&subscribers, line)));
        // La CPU se mide entre dos lecturas: la primera se hace ya, para que el primer pedido compare.
        let _ = stats_sampler();
    }
    {
        // El servidor de notificaciones: reserva su nombre de D-Bus en un hilo aparte para no
        // demorar el arranque si el bus tarda.
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || notify::start(Arc::new(move |line| broadcast_line(&subscribers, line))));
    }

    compositor.subscribe(&mut |event: Event| {
        let changed = match state.lock() {
            Ok(mut snapshot) => apply_event(&mut snapshot, &event),
            Err(_) => true,
        };
        if changed {
            broadcast(&subscribers, &event);
        }
        true
    })?;
    Ok(())
}

fn accept_loop(
    listener: UnixListener,
    state: State,
    system: SystemState,
    apps: AppsState,
    files_cache: FilesIndex,
    packages_cache: PackageCache,
    subscribers: Subscribers,
) {
    for conn in listener.incoming() {
        let Ok(conn) = conn else { continue };
        let state = Arc::clone(&state);
        let system = Arc::clone(&system);
        let apps = Arc::clone(&apps);
        let files_cache = Arc::clone(&files_cache);
        let packages_cache = Arc::clone(&packages_cache);
        let subscribers = Arc::clone(&subscribers);
        thread::spawn(move || {
            if let Err(e) = handle(conn, &state, &system, &apps, &files_cache, &packages_cache, &subscribers)
            {
                eprintln!("food: {}", t!("food-client-error", reason = e.to_string()));
            }
        });
    }
}

fn handle(
    conn: UnixStream,
    state: &State,
    system: &SystemState,
    apps: &AppsState,
    files_cache: &FilesIndex,
    packages_cache: &PackageCache,
    subscribers: &Subscribers,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(conn.try_clone()?);
    let mut writer = conn;
    let mut line = String::new();

    while reader.read_line(&mut line)? > 0 {
        let reply = match serde_json::from_str::<Value>(line.trim()) {
            Ok(request) => match request.get("request").and_then(Value::as_str) {
                Some("ping") => json!({ "ok": "pong" }),
                // Se relee del disco en cada pedido: es un archivo chico y así siempre es el actual.
                Some("config") => match foo_config::load() {
                    Ok(config) => json!({ "ok": config }),
                    Err(e) => json!({ "error": e.to_string() }),
                },
                // El tema de colores ya resuelto (el elegido con los colores sueltos aplicados).
                Some("theme") => match foo_config::load() {
                    Ok(config) => {
                        let resolved = foo_config::theme::resolve(&config);
                        // Los mismos colores para niri y Zen (solo escribe si cambiaron).
                        let _ = foo_config::export::apply(&config, &resolved);
                        json!({ "ok": resolved })
                    }
                    Err(e) => json!({ "error": e.to_string() }),
                },
                // Con `"fresh": true` se lee el sistema en el momento, en vez de usar lo último
                // que sondeó `food`: la UI lo pide después de una acción para ver el resultado ya.
                // Los eventos del calendario entre dos fechas (propios y de los `.ics`).
                Some("calendar_events") => calendar_events(&request),
                // `foo calendar add|remove` avisa que cambiaron los eventos: la UI los vuelve a pedir.
                // `foo weather set-city`: pedir el clima ya, sin esperar la próxima vuelta.
                Some("weather_refresh") => {
                    weather::request_refresh();
                    json!({ "ok": "sent" })
                }
                Some("calendar_refresh") => {
                    broadcast_line(subscribers, r#"{"event":"calendar_changed"}"#);
                    json!({ "ok": "sent" })
                }
                // Uso de CPU y memoria: se mide cuando se pide (ver foo_system::stats).
                // Con `"processes": true` suma los procesos que más usan (recorrer /proc cuesta: solo
                // cuando se pide, por ejemplo con el panel de recursos abierto).
                Some("stats") => {
                    let stats = stats_sampler().lock().map(|mut s| s.sample()).unwrap_or_default();
                    let mut value = serde_json::to_value(&stats).unwrap_or(Value::Null);
                    if request.get("processes").and_then(Value::as_bool) == Some(true) {
                        let top = processes_sampler().lock().map(|mut s| s.sample()).unwrap_or_default();
                        value["processes"] = serde_json::to_value(top).unwrap_or(Value::Null);
                    }
                    json!({ "ok": value })
                }
                Some("system") => {
                    if request.get("fresh").and_then(Value::as_bool) == Some(true) {
                        // El clima no se relee acá (lo pide su propio hilo): se conserva.
                        let mut next = System::read();
                        if let Ok(current) = system.lock() {
                            next.weather = current.weather.clone();
                        }
                        store_system(system, subscribers, next);
                    } else if request.get("levels").and_then(Value::as_bool) == Some(true) {
                        // Solo el volumen, el micrófono y el brillo: rápido. Lo usan `foo volume`,
                        // `foo mic` y `foo brightness` al terminar, para que el OSD no espere al
                        // próximo ciclo.
                        if let Ok(mut next) = system.lock().map(|s| s.clone()) {
                            read_levels(&mut next, false);
                            next.audio.mic = audio::read_mic();
                            store_system(system, subscribers, next);
                        }
                    }
                    match system.lock() {
                        Ok(system) => json!({ "ok": &*system }),
                        Err(_) => json!({ "error": t!("food-state-unavailable") }),
                    }
                }
                // Las redes Wi-Fi a la vista. Con `"rescan": true` pide un escaneo nuevo, que
                // tarda unos segundos: la UI abre una conexión aparte para no frenar las demás.
                Some("wifi_list") => {
                    let rescan = request.get("rescan").and_then(Value::as_bool) == Some(true);
                    match network::wifi_list(rescan) {
                        Ok(list) => json!({ "ok": list }),
                        Err(e) => json!({ "error": e.to_string() }),
                    }
                }
                // Aplicaciones que coinciden con `query` (todas, por uso, si está vacía).
                Some("apps") => {
                    let query = request.get("query").and_then(Value::as_str).unwrap_or("");
                    let limit =
                        request.get("limit").and_then(Value::as_u64).unwrap_or(8).clamp(1, 50) as usize;
                    match apps.lock() {
                        Ok(apps) => {
                            let found = search::search(&apps, query, &History::load(), history::now(), limit);
                            json!({ "ok": found })
                        }
                        Err(_) => json!({ "error": t!("food-state-unavailable") }),
                    }
                }
                // Búsqueda del lanzador: aplicaciones, ventanas, archivos y comandos.
                Some("launcher_search") => {
                    let query = request.get("query").and_then(Value::as_str).unwrap_or("");
                    // Hasta 200: la cuadrícula de emojis muestra bastantes más que la lista.
                    let limit =
                        request.get("limit").and_then(Value::as_u64).map(|n| n.clamp(1, 200) as usize);
                    // La pestaña activa de la UI; sin ella (el CLI) se mezclan aplicaciones y ventanas.
                    let tab = request.get("tab").and_then(Value::as_str).and_then(Tab::from_name);
                    // `fast`: los paquetes solo de los repositorios, sin esperar la red (el AUR y Flatpak
                    // tardan más de un segundo). La UI lo pide primero y después pide la búsqueda completa.
                    let fast = request.get("fast").and_then(Value::as_bool).unwrap_or(false);
                    json!({ "ok": launcher_search(&LauncherQuery { query, limit, tab, fast }, state, apps, files_cache, packages_cache) })
                }
                // Abrir, cerrar o alternar el lanzador: `food` solo lo reenvía a la UI.
                // Con `tab` (`emoji`, `clipboard`…) se abre en esa pestaña.
                Some("launcher") => {
                    let tab =
                        request.get("tab").and_then(Value::as_str).filter(|t| Tab::from_name(t).is_some());
                    match request.get("action").and_then(Value::as_str) {
                        Some(action @ ("toggle" | "open" | "close")) => {
                            let mut event = json!({ "event": "launcher", "action": action });
                            if let Some(tab) = tab {
                                event["tab"] = json!(tab);
                            }
                            // `foo launcher open --beside`: la aplicación elegida se abre al lado de la
                            // ventana con foco.
                            if request.get("beside").and_then(Value::as_bool) == Some(true) {
                                event["beside"] = json!(true);
                            }
                            broadcast_line(subscribers, &event.to_string());
                            json!({ "ok": "sent" })
                        }
                        _ => json!({ "error": t!("food-launcher-action-invalid") }),
                    }
                }
                // Abrir, cerrar o alternar el visor de fondos de pantalla: solo se reenvía a la UI.
                Some("wallpaper_picker") => match request.get("action").and_then(Value::as_str) {
                    Some(action @ ("toggle" | "open" | "close")) => {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "wallpaper_picker", "action": action }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                    _ => {
                        json!({ "error": t!("food-wallpaper-picker-action-invalid") })
                    }
                },
                // Abrir, cerrar o alternar la ventana de apagar y reiniciar: solo se reenvía a la UI.
                Some("power_menu") => match request.get("action").and_then(Value::as_str) {
                    Some(action @ ("toggle" | "open" | "close")) => {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "power_menu", "action": action }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                    _ => {
                        json!({ "error": t!("food-power-menu-action-invalid") })
                    }
                },
                // Abrir, cerrar o alternar el centro de notificaciones de la barra: solo se reenvía a la UI.
                Some("notify_center") => match request.get("action").and_then(Value::as_str) {
                    Some(action @ ("toggle" | "open" | "close")) => {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "notification_center", "action": action }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                    _ => json!({ "error": t!("food-notify-center-action-invalid") }),
                },
                // Mostrar el OSD (`foo osd show`): solo se reenvía a la UI, no cambia nada del sistema.
                Some("osd") => {
                    let kind = request.get("kind").and_then(Value::as_str).unwrap_or("");
                    let value = request.get("value").and_then(Value::as_u64).filter(|n| *n <= 150);
                    let on = request.get("on").and_then(Value::as_bool);
                    if matches!(kind, "volume" | "brightness" | "mic" | "layout" | "caps") {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "osd", "kind": kind, "value": value, "on": on }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    } else {
                        json!({ "error": t!("food-osd-kind-invalid") })
                    }
                }
                // Abrir, cerrar o alternar la bienvenida: solo se reenvía a la UI.
                Some("welcome") => match request.get("action").and_then(Value::as_str) {
                    Some(action @ ("toggle" | "open" | "close")) => {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "welcome", "action": action }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                    _ => json!({ "error": t!("food-welcome-action-invalid") }),
                },
                // Abrir, cerrar o alternar la ventana de ajustes (con una pestaña): también solo se
                // reenvía a la UI.
                Some("settings") => {
                    let action = request.get("action").and_then(Value::as_str).unwrap_or("open");
                    let tab = request.get("tab").and_then(Value::as_str).unwrap_or("");
                    let valid_tab =
                        tab.is_empty() || (tab.len() <= 24 && tab.chars().all(|c| c.is_ascii_lowercase()));
                    if !matches!(action, "toggle" | "open" | "close") {
                        json!({ "error": t!("food-settings-action-invalid") })
                    } else if !valid_tab {
                        json!({ "error": t!("food-settings-tab-invalid") })
                    } else {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "settings", "action": action, "tab": tab }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                }
                // El dock: las aplicaciones fijadas y las abiertas, ya resueltas (ver dock.rs).
                Some("dock") => dock::reply(state, apps),
                // La barra de capturas (`foo screenshot`): solo se reenvía a la UI.
                Some("screenshot_tool") => match request.get("action").and_then(Value::as_str) {
                    Some(action @ ("toggle" | "open" | "close")) => {
                        broadcast_line(
                            subscribers,
                            &json!({ "event": "screenshot_tool", "action": action }).to_string(),
                        );
                        json!({ "ok": "sent" })
                    }
                    _ => json!({ "error": t!("food-screenshot-tool-action-invalid") }),
                },
                // Bloquear (`foo lock`) y el estado del bloqueo que avisa la UI: ver lock.rs.
                Some(name @ ("lock" | "lock_state")) => {
                    lock::handle(name, &request, &|line| broadcast_line(subscribers, line))
                }
                // Estado de los agentes de código (los foodies): ver agent.rs.
                Some(name @ ("agent" | "agent_set" | "agent_clear")) => {
                    agent::handle(name, &request, &|line| broadcast_line(subscribers, line))
                }
                // Reproductores de música (MPRIS): ver media.rs.
                Some("media") => media::handle(&request, &|line| broadcast_line(subscribers, line)),
                // Notificaciones: ver notify.rs.
                Some(
                    name @ ("notifications" | "notify" | "notify_dismiss" | "notify_hold" | "notify_clear"
                    | "notify_dnd" | "notify_action" | "notify_apps"),
                ) => notify::handle(name, &request),
                Some("snapshot") => match state.lock() {
                    Ok(snapshot) => json!({ "ok": &*snapshot }),
                    Err(_) => json!({ "error": t!("food-state-unavailable") }),
                },
                Some("subscribe") => {
                    writeln!(writer, "{}", json!({ "ok": "subscribed" }))?;
                    let stream = writer.try_clone()?;
                    if let Ok(mut subs) = subscribers.lock() {
                        subs.push(stream);
                    }
                    // A partir de acá la conexión solo recibe eventos.
                    return Ok(());
                }
                Some(other) => json!({ "error": t!("food-request-unknown", request = other) }),
                None => json!({ "error": t!("food-field-missing", field = "request") }),
            },
            Err(e) => json!({ "error": t!("food-json-invalid", reason = e.to_string()) }),
        };
        writeln!(writer, "{reply}")?;
        line.clear();
    }
    Ok(())
}

/// Aplica el evento al estado y dice si lo cambió.
///
/// Los compositores repiten eventos (por ejemplo Hyprland manda `window_focused` dos
/// veces al abrir una ventana, y `workspaces_changed` antes y después de cada cambio).
/// Un evento que no cambia nada no le sirve a nadie: los suscriptores aplican los
/// eventos sobre su propio snapshot, así que el resultado es el mismo sin ellos.
fn apply_event(snapshot: &mut Snapshot, event: &Event) -> bool {
    let before = snapshot.clone();
    snapshot.apply(event);
    *snapshot != before
}

/// Manda el evento a todos los suscriptores y descarta los que se desconectaron.
fn broadcast(subscribers: &Subscribers, event: &Event) {
    let Ok(line) = serde_json::to_string(event) else { return };
    broadcast_line(subscribers, &line);
}

fn broadcast_line(subscribers: &Subscribers, line: &str) {
    if let Ok(mut subs) = subscribers.lock() {
        subs.retain_mut(|stream| writeln!(stream, "{line}").is_ok());
    }
}

/// Mantiene al día el estado del sistema (audio, red, Bluetooth, batería) y avisa con
/// `{"event":"system_changed"}` cuando cambia algo.
///
/// Sondea: el volumen cada medio segundo (para que se note al instante cuando se cambia desde
/// la UI o con las teclas) y el resto (el micrófono incluido), que cuesta más y cambia menos, cada
/// 3 segundos.
fn watch_system(system: &SystemState, subscribers: &Subscribers) {
    let mut tick: u32 = 0;
    loop {
        thread::sleep(Duration::from_millis(500));
        tick = tick.wrapping_add(1);
        let slow = tick % 6 == 0;

        let Ok(mut next) = system.lock().map(|s| s.clone()) else { return };
        read_levels(&mut next, slow);
        // La batería se lee de `sysfs`: no lanza procesos, así que va en cada ciclo.
        next.battery = battery::read();
        // Bloq Mayús también es `sysfs` (las luces del teclado): en cada ciclo, para el OSD.
        next.caps_lock = foo_system::caps_lock::read();
        if slow {
            next.network = network::read();
            next.bluetooth = bluetooth::read();
            // El micrófono cambia poco y casi siempre con `foo mic`, que avisa al terminar: no hace
            // falta lanzar otro `wpctl` cada medio segundo.
            next.audio.mic = audio::read_mic();
        }

        store_system(system, subscribers, next);
    }
}

/// Busca `query` en el lanzador. `limit` por defecto es `launcher.results` de la configuración.
/// Lo que pide una búsqueda del lanzador.
struct LauncherQuery<'a> {
    query: &'a str,
    limit: Option<usize>,
    tab: Option<Tab>,
    /// Paquetes solo de los repositorios, sin esperar la red (el AUR y Flatpak).
    fast: bool,
}

fn launcher_search(
    request: &LauncherQuery,
    state: &State,
    apps: &AppsState,
    files_cache: &FilesIndex,
    packages_cache: &PackageCache,
) -> launcher::Output {
    let LauncherQuery { query, limit, tab, fast } = *request;
    let config = foo_config::load().unwrap_or_default();
    let limit = limit.unwrap_or(config.launcher.results as usize);

    // Las ventanas abiertas, con el workspace donde están.
    let windows: Vec<WindowInfo> = state
        .lock()
        .map(|snapshot| {
            snapshot
                .windows
                .iter()
                .map(|w| WindowInfo {
                    id: w.id,
                    title: w.title.clone().unwrap_or_default(),
                    app_id: w.app_id.clone().unwrap_or_default(),
                    workspace: w.workspace_id.and_then(|id| {
                        snapshot.workspaces.iter().find(|ws| ws.id == id).map(|ws| {
                            ws.name.clone().unwrap_or_else(|| {
                                if ws.idx > 0 {
                                    ws.idx.to_string()
                                } else {
                                    ws.id.to_string()
                                }
                            })
                        })
                    }),
                })
                .collect()
        })
        .unwrap_or_default();

    // Qué se va a buscar: lo dice el prefijo o, sin prefijo, la pestaña. Antes se miraba solo el
    // prefijo, y como la UI lo saca y manda la pestaña, en la pestaña Archivos el índice no se
    // armaba nunca y quedaba «Indexando archivos…» para siempre (ADR 0016).
    let extras = config.launcher.extras;
    let mode = launcher::mode_for(query, tab, extras);
    // El índice de archivos solo se toca si se buscan archivos.
    let index = if mode == Mode::Files { files_index(files_cache, &config) } else { None };
    let files_state = match (&index, config.launcher.files.enabled) {
        (_, false) => FilesState::Disabled,
        (Some(index), true) => FilesState::Ready(index),
        (None, true) => FilesState::Indexing,
    };

    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let history = History::load();
    let Ok(apps) = apps.lock() else { return launcher::Output::default() };
    let path = search_path();
    // `launcher.packages.*`: dónde buscar paquetes y desde cuántas letras.
    let package_options = packages::SearchOptions {
        aur: config.launcher.packages.aur && !fast,
        flatpak: config.launcher.packages.flatpak && !fast,
        min_chars: config.launcher.packages.min_chars as usize,
    };
    let find_packages =
        |text: &str, limit: usize| search_packages(packages_cache, text, limit, &path, &package_options);
    // El historial del portapapeles (`cliphist`), solo si `launcher.clipboard` está prendido.
    let clipboard_enabled = config.launcher.clipboard;
    let find_clips = |text: &str, limit: usize| {
        if !clipboard_enabled {
            return None;
        }
        foo_apps::clipboard::list(&path).map(|clips| foo_apps::clipboard::filter(clips, text, limit))
    };
    // Si hay una fuente de emojis solo se mira cuando se buscan emojis, y una sola vez.
    static EMOJI_FONT: OnceLock<bool> = OnceLock::new();
    let wants_emoji = mode == Mode::Emoji;
    let emoji_font = !wants_emoji || *EMOJI_FONT.get_or_init(|| foo_apps::emoji::font_available(&path));
    let ctx = Context {
        apps: &apps,
        history: &history,
        now: history::now(),
        windows: &windows,
        files: files_state,
        home: home.as_deref(),
        emoji_font,
        packages: Some(&find_packages),
        clipboard: Some(&find_clips),
        extras,
        emoji_types: config.launcher.emoji == "type",
    };
    launcher::search_in(&ctx, query, limit, tab)
}

/// Los directorios del `PATH`, donde se buscan `pacman`, `paru`, `flatpak`...
fn search_path() -> Vec<PathBuf> {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
}

/// El índice de los repositorios de pacman, si ya hay uno. Si falta o las bases cambiaron (se
/// instaló algo, `pacman -Sy`), arma uno nuevo en otro hilo; mientras tanto sirve el viejo, y si no
/// hay ninguno devuelve `None` y se busca con `pacman -Ss` como siempre. Sin pacman no hace nada.
fn repo_index(cache: &PackageCache, path: &[PathBuf]) -> Option<Arc<packages::RepoIndex>> {
    let mut state = cache.index.lock().ok()?;
    let current = state.index.clone().filter(|index| index.is_current());
    if current.is_none() && !state.building {
        state.building = true;
        let (cache, path) = (Arc::clone(cache), path.to_vec());
        thread::spawn(move || {
            let built = packages::RepoIndex::build(&path).map(Arc::new);
            if let Ok(mut state) = cache.index.lock() {
                state.building = false;
                if built.is_some() {
                    state.index = built;
                }
            }
        });
    }
    current.or_else(|| state.index.clone())
}

/// Busca paquetes, guardando el resultado un rato: repetir la misma búsqueda no vuelve a gastar red.
/// Los repositorios de pacman se buscan en el índice en memoria (milisegundos).
fn search_packages(
    cache: &PackageCache,
    query: &str,
    limit: usize,
    path: &[PathBuf],
    options: &packages::SearchOptions,
) -> packages::Found {
    let index = repo_index(cache, path);
    // Solo repositorios con el índice: es instantáneo, y así «instalado» no queda viejo.
    let bypass = index.is_some() && !options.aur && !options.flatpak;
    // La misma búsqueda con otras mayúsculas o espacios es la misma búsqueda (y con las mismas
    // opciones: cambiar `launcher.packages.*` no tiene que devolver lo de antes).
    let key = format!(
        "{limit}:{}:{}:{}:{}",
        options.aur,
        options.flatpak,
        options.min_chars,
        query.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
    );
    if !bypass {
        if let Ok(cache) = cache.results.lock() {
            if let Some((at, found)) = cache.get(&key) {
                let ttl = if found.notes.is_empty() { PACKAGES_TTL } else { PACKAGES_TTL_WITH_NOTES };
                if at.elapsed() < ttl {
                    return found.clone();
                }
            }
        }
    }
    // La búsqueda va fuera del candado: tarda y no tiene que frenar a las demás.
    let found = packages::search_with_index(query, limit, path, options, index.as_deref());
    if !bypass {
        if let Ok(mut cache) = cache.results.lock() {
            if cache.len() >= PACKAGES_CACHE_MAX {
                // Se tira lo más viejo.
                if let Some(oldest) = cache.iter().min_by_key(|(_, (at, _))| *at).map(|(k, _)| k.clone()) {
                    cache.remove(&oldest);
                }
            }
            cache.insert(key, (Instant::now(), found.clone()));
        }
    }
    found
}

/// El índice de archivos vigente, si ya hay uno. Si falta, está viejo o cambiaron las carpetas
/// configuradas, arma uno nuevo en otro hilo (mientras tanto sigue sirviendo el viejo).
fn files_index(cache: &FilesIndex, config: &foo_config::Config) -> Option<Arc<files::Index>> {
    if !config.launcher.files.enabled {
        return None;
    }
    let wanted = config.launcher.files.roots.clone();
    let Ok(mut state) = cache.lock() else { return None };
    if state.roots != wanted {
        // Otras carpetas: lo que había ya no vale.
        state.index = None;
        state.roots = wanted.clone();
    }
    let stale =
        state.index.as_ref().map_or(true, |i| history::now().saturating_sub(i.built_at) > FILES_MAX_AGE);
    if stale && !state.building {
        state.building = true;
        let cache = Arc::clone(cache);
        thread::spawn(move || {
            let index = files::build(&files::Options::new(expand_roots(&wanted)));
            if let Ok(mut state) = cache.lock() {
                // Si mientras tanto cambiaron las carpetas, este índice ya no corresponde.
                if state.roots == wanted {
                    state.index = Some(Arc::new(index));
                }
                state.building = false;
            }
        });
    }
    state.index.clone()
}

/// Las carpetas a recorrer: la configuración (con `~` expandido) o, si está vacía, la del usuario.
fn expand_roots(roots: &[String]) -> Vec<std::path::PathBuf> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let mut out: Vec<std::path::PathBuf> = roots
        .iter()
        .filter_map(|r| match (r.strip_prefix('~'), &home) {
            (Some(rest), Some(home)) => Some(home.join(rest.trim_start_matches('/'))),
            (Some(_), None) => None,
            (None, _) => Some(std::path::PathBuf::from(r)),
        })
        .collect();
    if out.is_empty() {
        out.extend(home);
    }
    out
}

/// Recarga las aplicaciones cuando cambian las carpetas de `.desktop` (se instala o se borra una).
fn watch_apps(apps: &AppsState, sources: &Sources) {
    let mut last = desktop::fingerprint(sources);
    loop {
        thread::sleep(Duration::from_secs(2));
        let now = desktop::fingerprint(sources);
        if now != last {
            last = now;
            let fresh = desktop::load(sources);
            if let Ok(mut current) = apps.lock() {
                *current = fresh;
            }
        }
    }
}

/// Guarda el estado nuevo y, si cambió algo, avisa a los suscriptores.
/// Actualiza el volumen, el silencio y el brillo: lo que cambia seguido y se lee rápido (un proceso
/// y un archivo). `with_device` vuelve a leer también el nombre de la salida de audio.
fn read_levels(next: &mut System, with_device: bool) {
    match audio::read_volume() {
        Some((volume, muted)) => {
            if !next.audio.available || with_device {
                next.audio.device = audio::read_device();
            }
            next.audio.available = true;
            next.audio.volume = volume;
            next.audio.muted = muted;
        }
        // Sin salida de audio el micrófono puede seguir andando: se conserva lo que había.
        None => next.audio = audio::Audio { mic: next.audio.mic.clone(), ..audio::Audio::default() },
    }
    next.brightness = brightness::read();
}

fn store_system(system: &SystemState, subscribers: &Subscribers, next: System) {
    let changed = match system.lock() {
        Ok(mut current) if *current != next => {
            *current = next;
            true
        }
        _ => false,
    };
    if changed {
        broadcast_line(subscribers, r#"{"event":"system_changed"}"#);
    }
}

/// El que mide la CPU entre un pedido y el siguiente. Se crea (y se lee una vez) la primera vez, así
/// que el primer pedido ya compara contra algo.
fn stats_sampler() -> &'static Mutex<foo_system::stats::Sampler> {
    static SAMPLER: OnceLock<Mutex<foo_system::stats::Sampler>> = OnceLock::new();
    SAMPLER.get_or_init(|| {
        let mut sampler = foo_system::stats::Sampler::new();
        sampler.sample();
        Mutex::new(sampler)
    })
}

/// Los eventos del calendario entre `from` y `to` (`AAAA-MM-DD`; por defecto, hoy y los 41 días que
/// siguen: lo que cubre un mes en pantalla). Se acota a 400 días.
fn calendar_events(request: &Value) -> Value {
    use foo_system::dates::{add_days, format_ymd, parse_ymd, today};
    // `None` si no se pidió; `Some(Err(()))` si se pidió mal.
    let date = |key: &str| request.get(key).and_then(Value::as_str).map(|s| parse_ymd(s).ok_or(()));
    let from = match date("from") {
        Some(Ok(d)) => d,
        Some(Err(_)) => return json!({ "error": t!("food-date-invalid", field = "from") }),
        None => today(),
    };
    let to = match date("to") {
        Some(Ok(d)) => d,
        Some(Err(_)) => return json!({ "error": t!("food-date-invalid", field = "to") }),
        None => add_days(from, 41),
    };
    let span = foo_system::events::span_days(from, to);
    if !(1..=400).contains(&span) {
        return json!({ "error": t!("food-range-invalid", max = 400) });
    }
    let ics = foo_config::load().map(|c| c.calendar.ics).unwrap_or_default();
    let events = foo_system::events::collect(&foo_system::events::store_path(), &ics, from, to);
    json!({ "ok": { "from": format_ymd(from), "to": format_ymd(to), "events": events } })
}

/// El que mide el uso por proceso (ver `foo_system::processes`).
fn processes_sampler() -> &'static Mutex<foo_system::processes::Sampler> {
    static SAMPLER: OnceLock<Mutex<foo_system::processes::Sampler>> = OnceLock::new();
    SAMPLER.get_or_init(|| Mutex::new(foo_system::processes::Sampler::new()))
}

/// Avisa con `{"event":"config_changed"}` cuando cambia el archivo de configuración.
///
/// Mira la fecha de modificación cada 100 ms (así un ajuste que se arrastra se ve casi en vivo; es
/// una consulta de metadatos del archivo). No manda la configuración nueva:
/// el suscriptor la pide con `{"request":"config"}`.
fn watch_config(subscribers: &Subscribers) {
    let path = foo_config::path();
    let stamp = || std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut last = stamp();
    let mut language = foo_config::load().unwrap_or_default().language;
    // Al arrancar, y cada vez que cambia lo que copia, el inicio de sesión (SDDM) se pone al día.
    let mut greeter = greeter_inputs(&foo_config::load().unwrap_or_default());
    request_greeter_sync();
    let mut files: HashMap<PathBuf, SystemTime> = HashMap::new();
    let mut tick = 0u32;
    loop {
        thread::sleep(Duration::from_millis(100));
        let now = stamp();
        if now != last {
            last = now;
            if let Ok(config) = foo_config::load() {
                // Lo que copia el inicio de sesión (SDDM): si cambió, se vuelve a copiar.
                let inputs = greeter_inputs(&config);
                if inputs != greeter {
                    greeter = inputs;
                    request_greeter_sync();
                }
                // Un cambio de idioma vale también para lo que dice `food` (los avisos del calendario, los
                // errores que contesta). Se fija solo si cambió: armar el traductor lee los catálogos.
                if config.language != language {
                    foo_i18n::set_language(config.language.as_str());
                    language = config.language;
                }
            }
            broadcast_line(subscribers, r#"{"event":"config_changed"}"#);
        }
        // Cada segundo: si cambió el contenido de una imagen de fondo sin cambiarle el nombre (un
        // editor que la guarda de nuevo, un video que se reemplaza), la UI la vuelve a cargar.
        tick = tick.wrapping_add(1);
        if tick % 10 == 0 {
            if let Ok(config) = foo_config::load() {
                let wall = &config.wallpaper;
                let stamps: Vec<(PathBuf, Option<SystemTime>)> = std::iter::once(&wall.image)
                    .chain(wall.monitors.values())
                    .filter(|p| wall.enabled && !p.is_empty())
                    .map(|p| (PathBuf::from(p), std::fs::metadata(p).and_then(|m| m.modified()).ok()))
                    .collect();
                if wallpaper_files_changed(&mut files, stamps) {
                    broadcast_line(subscribers, r#"{"event":"wallpaper_reload"}"#);
                    request_greeter_sync();
                }
            }
        }
    }
}

/// Lo de la configuración que copia `foo greeter sync` al inicio de sesión (el fondo y cómo se acomoda, el
/// tema, la tipografía y las animaciones), como texto para ver si cambió.
fn greeter_inputs(config: &foo_config::Config) -> String {
    let wall = &config.wallpaper;
    format!("{:?}", (wall.enabled, &wall.image, wall.fit, &config.theme, config.animations.enabled))
}

/// (corriendo, pendiente): hay una copia en curso y llegó otro pedido mientras tanto.
static GREETER_SYNC: Mutex<(bool, bool)> = Mutex::new((false, false));

/// Pide que SDDM copie el fondo y el tema de ahora (`foo greeter sync --auto`: sin ventanas ni
/// contraseñas; si hace falta root, no hace nada). Corre de a una y apartada de lo que vigila la
/// configuración, porque copiar un video puede tardar; varios pedidos juntos hacen una sola copia más.
fn request_greeter_sync() {
    {
        let mut state = GREETER_SYNC.lock().unwrap_or_else(|e| e.into_inner());
        state.1 = true;
        if state.0 {
            return;
        }
        state.0 = true;
    }
    thread::spawn(greeter_sync_worker);
}

fn greeter_sync_worker() {
    loop {
        {
            let mut state = GREETER_SYNC.lock().unwrap_or_else(|e| e.into_inner());
            if !state.1 {
                state.0 = false;
                return;
            }
            state.1 = false;
        }
        let _ = Command::new("foo")
            .args(["greeter", "sync", "--auto"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Compara la fecha de modificación de los fondos con la de la vez anterior (`seen`, que queda
/// actualizada). Es verdadero solo si un archivo que ya estaba cambió: uno nuevo en la lista (porque
/// se eligió otro fondo) no cuenta, de eso se ocupa el aviso de configuración.
fn wallpaper_files_changed(
    seen: &mut HashMap<PathBuf, SystemTime>,
    now: Vec<(PathBuf, Option<SystemTime>)>,
) -> bool {
    let mut changed = false;
    let mut next = HashMap::new();
    for (path, stamp) in now {
        let Some(stamp) = stamp else { continue };
        if seen.get(&path).is_some_and(|before| *before != stamp) {
            changed = true;
        }
        next.insert(path, stamp);
    }
    *seen = next;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_compositor::{Window, Workspace};

    #[test]
    fn a_wallpaper_that_changes_under_the_same_name_is_noticed_but_a_new_one_is_not() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        let t1 = t0 + Duration::from_secs(5);
        let (a, b) = (PathBuf::from("/x/a.png"), PathBuf::from("/x/b.png"));
        let mut seen = HashMap::new();
        // La primera vez solo se aprende.
        assert!(!wallpaper_files_changed(&mut seen, vec![(a.clone(), Some(t0))]));
        assert!(!wallpaper_files_changed(&mut seen, vec![(a.clone(), Some(t0))]));
        // El mismo archivo con otra fecha: avisa una sola vez.
        assert!(wallpaper_files_changed(&mut seen, vec![(a.clone(), Some(t1))]));
        assert!(!wallpaper_files_changed(&mut seen, vec![(a.clone(), Some(t1))]));
        // Se eligió otro fondo (nuevo en la lista): no es una recarga.
        assert!(!wallpaper_files_changed(&mut seen, vec![(b.clone(), Some(t0))]));
        // Un archivo que no se puede leer un momento se ignora y no rompe.
        assert!(!wallpaper_files_changed(&mut seen, vec![(b, None)]));
        assert!(!wallpaper_files_changed(&mut seen, vec![]));
    }

    fn window(title: &str) -> Window {
        Window {
            id: 7,
            title: Some(title.into()),
            app_id: Some("foot".into()),
            workspace_id: Some(1),
            focused: true,
            floating: false,
            pid: None,
        }
    }

    fn workspace(id: i64) -> Workspace {
        Workspace {
            id,
            idx: id as u32,
            name: None,
            output: Some("DP-1".into()),
            active: true,
            focused: true,
            windows: 0,
            urgent: false,
        }
    }

    #[test]
    fn repeated_events_are_dropped() {
        let mut snap = Snapshot::default();
        let ws = Event::WorkspacesChanged { workspaces: vec![workspace(1)] };
        assert!(apply_event(&mut snap, &ws));
        assert!(!apply_event(&mut snap, &ws));

        let open = Event::WindowChanged { window: window("foot") };
        assert!(apply_event(&mut snap, &open));
        assert!(!apply_event(&mut snap, &open));
        assert!(!apply_event(&mut snap, &Event::WindowFocused { id: Some(7) }));
    }

    #[test]
    fn real_changes_pass_through() {
        let mut snap = Snapshot::default();
        apply_event(&mut snap, &Event::WorkspacesChanged { workspaces: vec![workspace(1)] });
        apply_event(&mut snap, &Event::WindowChanged { window: window("foot") });
        // El título cambia: es un evento real aunque la ventana sea la misma.
        assert!(apply_event(&mut snap, &Event::WindowChanged { window: window("foo@host:~") }));
        assert!(apply_event(&mut snap, &Event::WindowClosed { id: 7 }));
        assert!(!apply_event(&mut snap, &Event::WindowClosed { id: 7 }));
    }
}
