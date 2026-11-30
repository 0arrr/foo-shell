//! Los idiomas de foo ([ADR 0002](../../../docs/adr/0002-i18n.md)).
//!
//! En el código no hay textos para personas, solo **ids** de mensajes Fluent (`power-menu-title`).
//! Los textos viven en `i18n/<locale>/*.ftl`, en la raíz del repositorio, y quedan metidos en el
//! binario al compilar. Si un mensaje falta en el idioma elegido se usa el de su idioma base
//! (`es-AR` → `es`), después el de `en` y, si tampoco está, se muestra el id (nunca un texto vacío).
//!
//! ```
//! use foo_i18n::{t, Localizer};
//! let es = Localizer::new("es");
//! assert_eq!(es.format("language-name", &[]), "Español");
//! foo_i18n::set_language("en");
//! assert_eq!(t!("language-name"), "English");
//! ```
//!
//! La UI en QML no puede leer Fluent: [`qml::export`] compila los catálogos a un módulo JS
//! (`shell/i18n/catalogs.js`) con las mismas reglas, y una prueba se fija que esté al día.

use std::{
    borrow::Cow,
    sync::{Arc, RwLock},
};

use fluent_bundle::{concurrent::FluentBundle, FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub mod plural;
pub mod qml;

mod catalogs {
    include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));
}

/// El idioma al que cae todo lo que falta.
pub const FALLBACK: &str = "en";
/// El pseudo-idioma de prueba: el inglés alargado y entre `⟦ ⟧`, para ver cortes y textos sin id.
pub const PSEUDO: &str = "en-XA";
/// Los idiomas que se escriben de derecha a izquierda (por su código base).
pub const RTL: &[&str] = &["ar", "ckb", "dv", "fa", "he", "ps", "sd", "ug", "ur", "yi"];

/// Un juego de catálogos: `(locale, [(archivo, contenido)])`.
pub type Catalogs = &'static [(&'static str, &'static [(&'static str, &'static str)])];

/// Los catálogos que trae el binario.
pub fn catalogs() -> Catalogs {
    catalogs::CATALOGS
}

/// Un argumento de un mensaje: texto o número (los números eligen el plural).
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Str(String),
    Num(f64),
}

impl From<&str> for Arg {
    fn from(v: &str) -> Self {
        Arg::Str(v.to_string())
    }
}
impl From<String> for Arg {
    fn from(v: String) -> Self {
        Arg::Str(v)
    }
}
impl From<&String> for Arg {
    fn from(v: &String) -> Self {
        Arg::Str(v.clone())
    }
}
impl From<Cow<'_, str>> for Arg {
    fn from(v: Cow<'_, str>) -> Self {
        Arg::Str(v.into_owned())
    }
}
macro_rules! num_arg {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg {
            fn from(v: $t) -> Self {
                Arg::Num(v as f64)
            }
        }
    )*};
}
num_arg!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

/// Un idioma disponible, con su nombre en ese mismo idioma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    pub code: String,
    pub name: String,
    pub rtl: bool,
}

/// Traduce mensajes a un idioma ya elegido (ver [`resolve`]).
pub struct Localizer {
    locale: String,
    chain: Vec<FluentBundle<FluentResource>>,
    pseudo: bool,
}

impl std::fmt::Debug for Localizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Localizer").field("locale", &self.locale).finish()
    }
}

impl Localizer {
    /// Para un código ya resuelto (`es`, `en`, `es-AR`, `en-XA`). Uno que no existe usa `en`.
    pub fn new(locale: &str) -> Localizer {
        Localizer::with_catalogs(locale, catalogs())
    }

    /// Lo mismo, con otros catálogos (las pruebas usan unos de ruso, polaco y árabe).
    pub fn with_catalogs(locale: &str, cats: Catalogs) -> Localizer {
        let pseudo = locale == PSEUDO;
        let chain = fallback_chain(locale, cats).iter().filter_map(|l| bundle(cats, l, pseudo)).collect();
        Localizer { locale: locale.to_string(), chain, pseudo }
    }

    /// Para un valor de la clave `language` (`auto`, `es`, `en`…), mirando el entorno si es `auto`.
    pub fn for_setting(setting: &str) -> Localizer {
        Localizer::new(&resolve(setting, &env_languages()))
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Si el idioma se escribe de derecha a izquierda.
    pub fn rtl(&self) -> bool {
        is_rtl(&self.locale)
    }

    /// Si el mensaje existe en el idioma elegido o en alguno de su cadena (sin contar el id).
    pub fn has(&self, id: &str) -> bool {
        self.chain.iter().any(|b| b.get_message(id).is_some_and(|m| m.value().is_some()))
    }

    /// El texto del mensaje `id` con sus argumentos. Si no existe, el id.
    pub fn format(&self, id: &str, args: &[(&str, Arg)]) -> String {
        let mut fargs = FluentArgs::new();
        for (name, value) in args {
            match value {
                Arg::Str(s) => fargs.set(*name, FluentValue::from(s.clone())),
                Arg::Num(n) => fargs.set(*name, FluentValue::from(*n)),
            }
        }
        for b in &self.chain {
            if let Some(pattern) = b.get_message(id).and_then(|m| m.value()) {
                let mut errors = vec![];
                let text = b.format_pattern(pattern, Some(&fargs), &mut errors).into_owned();
                return if self.pseudo { format!("⟦{text}⟧") } else { text };
            }
        }
        id.to_string()
    }
}

/// Los idiomas por probar para `locale`, en orden: él, su base y `en`.
pub fn fallback_chain(locale: &str, cats: Catalogs) -> Vec<String> {
    if locale == PSEUDO {
        return vec![FALLBACK.to_string()];
    }
    let mut chain = vec![locale.to_string()];
    if let Some((base, _)) = locale.split_once('-') {
        chain.push(base.to_string());
    }
    chain.push(FALLBACK.to_string());
    chain.dedup();
    chain.retain(|l| catalog(cats, l).is_some());
    let mut seen = vec![];
    chain.retain(|l| {
        let fresh = !seen.contains(l);
        seen.push(l.clone());
        fresh
    });
    chain
}

fn catalog(cats: Catalogs, locale: &str) -> Option<&'static [(&'static str, &'static str)]> {
    cats.iter().find(|(l, _)| *l == locale).map(|(_, files)| *files)
}

fn bundle(cats: Catalogs, locale: &str, pseudo: bool) -> Option<FluentBundle<FluentResource>> {
    let files = catalog(cats, locale)?;
    let langid: LanguageIdentifier = locale.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    bundle.set_use_isolating(false);
    if pseudo {
        bundle.set_transform(Some(pseudo_text));
    }
    bundle
        .add_function("NUMBER", |positional, _named| {
            positional.first().cloned().unwrap_or(FluentValue::Error)
        })
        .expect("NUMBER se registra una sola vez");
    for (_, source) in files {
        // Un catálogo con errores de sintaxis igual se usa en lo que se pudo leer; la prueba
        // `catalogs_parse_without_errors` es la que avisa.
        let resource = FluentResource::try_new(source.to_string()).unwrap_or_else(|(r, _)| r);
        bundle.add_resource_overriding(resource);
    }
    Some(bundle)
}

/// Los idiomas que hay, con el pseudo-idioma al final.
pub fn available() -> Vec<String> {
    available_in(catalogs())
}

/// Los idiomas de un juego de catálogos, con el pseudo-idioma al final.
pub fn available_in(cats: Catalogs) -> Vec<String> {
    let mut list: Vec<String> = cats.iter().map(|(l, _)| l.to_string()).collect();
    list.push(PSEUDO.to_string());
    list
}

/// Los idiomas con su nombre en su propio idioma (para el selector de Ajustes y `foo`).
pub fn languages() -> Vec<Language> {
    available()
        .into_iter()
        .map(|code| {
            let name = Localizer::new(&code).format("language-name", &[]);
            let rtl = is_rtl(&code);
            Language { code, name, rtl }
        })
        .collect()
}

pub fn is_rtl(locale: &str) -> bool {
    let base = locale.split(['-', '_']).next().unwrap_or(locale);
    RTL.contains(&base)
}

/// Normaliza un código del sistema (`es_AR.UTF-8@euro`) a BCP 47 (`es-AR`). `C` y `POSIX` no son
/// idiomas: devuelve `None`.
pub fn normalize(raw: &str) -> Option<String> {
    let code = raw.split(['.', '@']).next()?.trim().replace('_', "-");
    if code.is_empty() || code == "C" || code == "POSIX" {
        return None;
    }
    let mut parts = code.split('-');
    let lang = parts.next()?.to_ascii_lowercase();
    let mut out = lang;
    for part in parts {
        out.push('-');
        if part.len() == 2 {
            out.push_str(&part.to_ascii_uppercase());
        } else {
            out.push_str(part);
        }
    }
    Some(out)
}

/// Elige el idioma: `setting` es la clave `language` (`auto` o un código) y `env` los idiomas del
/// sistema en orden de preferencia. Lo que no existe cae a su base y después a `en`.
pub fn resolve(setting: &str, env: &[String]) -> String {
    resolve_in(setting, env, catalogs())
}

/// [`resolve`] con otros catálogos.
pub fn resolve_in(setting: &str, env: &[String], cats: Catalogs) -> String {
    let available = available_in(cats);
    let pick = |code: &str| -> Option<String> {
        let code = normalize(code)?;
        if available.contains(&code) {
            return Some(code);
        }
        let base = code.split('-').next()?.to_string();
        available.contains(&base).then_some(base)
    };
    let setting = setting.trim();
    if !setting.is_empty() && setting != "auto" {
        return pick(setting).unwrap_or_else(|| FALLBACK.to_string());
    }
    env.iter().find_map(|l| pick(l)).unwrap_or_else(|| FALLBACK.to_string())
}

/// Los idiomas del sistema, en el orden en que los mira gettext: `LANGUAGE` (lista con `:`) y
/// después el primero de `LC_ALL`, `LC_MESSAGES` y `LANG`.
pub fn env_languages() -> Vec<String> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let main = var("LC_ALL").or_else(|| var("LC_MESSAGES")).or_else(|| var("LANG"));
    let mut out = vec![];
    // gettext ignora LANGUAGE si el idioma principal es C.
    if main.as_deref().and_then(normalize).is_some() || main.is_none() {
        if let Some(list) = var("LANGUAGE") {
            out.extend(list.split(':').filter(|s| !s.is_empty()).map(str::to_string));
        }
    }
    out.extend(main);
    out
}

/// El texto del pseudo-idioma: letras con tilde y vocales repetidas (≈ 40 % más largo).
pub fn pseudo_text(text: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len() * 2);
    for c in text.chars() {
        let mapped = match c {
            'a' => "åå",
            'e' => "éé",
            'i' => "îî",
            'o' => "öö",
            'u' => "ûû",
            'A' => "ÅÅ",
            'E' => "ÉÉ",
            'I' => "ÎÎ",
            'O' => "ÖÖ",
            'U' => "ÛÛ",
            'c' => "ç",
            'C' => "Ç",
            'n' => "ñ",
            'N' => "Ñ",
            's' => "š",
            'S' => "Š",
            'y' => "ý",
            'Y' => "Ý",
            'z' => "ž",
            'Z' => "Ž",
            'd' => "ď",
            'g' => "ğ",
            'h' => "ĥ",
            'l' => "ļ",
            'r' => "ŕ",
            't' => "ţ",
            'w' => "ŵ",
            _ => {
                out.push(c);
                continue;
            }
        };
        out.push_str(mapped);
    }
    Cow::Owned(out)
}

static CURRENT: RwLock<Option<Arc<Localizer>>> = RwLock::new(None);

/// Elige el idioma de todo el programa (lo que usan [`t!`] y [`tr`]). Devuelve el código elegido.
pub fn set_language(setting: &str) -> String {
    let localizer = Localizer::for_setting(setting);
    let code = localizer.locale().to_string();
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(localizer));
    code
}

/// El traductor del programa. Si nadie llamó a [`set_language`], sigue al sistema.
pub fn current() -> Arc<Localizer> {
    if let Some(l) = CURRENT.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return l.clone();
    }
    // Se sigue al sistema solo si nadie eligió un idioma mientras tanto (otro hilo pudo llamar a
    // `set_language` entre la lectura de arriba y esta escritura).
    let auto = Arc::new(Localizer::for_setting("auto"));
    let mut slot = CURRENT.write().unwrap_or_else(|e| e.into_inner());
    slot.get_or_insert(auto).clone()
}

/// Traduce con el idioma del programa. Mejor usar [`t!`].
pub fn tr(id: &str, args: &[(&str, Arg)]) -> String {
    current().format(id, args)
}

/// `t!("power-menu-title")` o `t!("bar-working", count = 3, name = agent)`.
#[macro_export]
macro_rules! t {
    ($id:expr $(,)?) => {
        $crate::tr($id, &[])
    };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::tr($id, &[$((stringify!($name), $crate::Arg::from($value))),+])
    };
}

#[cfg(test)]
mod tests;
