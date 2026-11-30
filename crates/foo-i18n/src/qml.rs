//! Compila los catálogos Fluent a un módulo JS para la UI en QML (`shell/i18n/catalogs.js`).
//!
//! Cada mensaje pasa a una función de JS que arma el texto igual que `fluent-bundle`: argumentos,
//! plurales y variantes (`{ $count -> [one] … *[other] … }`), referencias a otros mensajes y a
//! términos (`{ -brand }`), y `NUMBER()`. Lo que el generador no sabe traducir (atributos, otras
//! funciones) es un error, nunca un texto distinto en la UI. La prueba de paridad corre el módulo
//! en `qml6` y lo compara mensaje por mensaje con Rust.

use std::fmt::Write as _;

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey};

use crate::{available_in, plural, pseudo_text, Catalogs, FALLBACK, PSEUDO, RTL};

/// El módulo con los catálogos que trae el binario.
pub fn export() -> Result<String, String> {
    export_from(crate::catalogs())
}

/// El módulo con otros catálogos.
pub fn export_from(cats: Catalogs) -> Result<String, String> {
    let mut js = String::new();
    js.push_str(HEADER);
    let _ = writeln!(js, "var FALLBACK = {};", quote(FALLBACK));
    let _ = writeln!(js, "var PSEUDO = {};", quote(PSEUDO));
    let _ = writeln!(js, "var RTL = {};", serde_json::to_string(RTL).unwrap());
    let _ = writeln!(js, "var available = {};", serde_json::to_string(&available_in(cats)).unwrap());

    js.push_str("var plurals = {\n");
    for (lang, body) in plural::RULES {
        let _ = writeln!(js, "    {}: function (n, i, v) {{ {body} }},", quote(lang));
    }
    js.push_str("};\n");

    js.push_str("var catalogs = {\n");
    for (locale, files) in cats.iter() {
        if plural::rule(locale).is_none() {
            return Err(format!("{locale}: falta su regla de plural en crates/foo-i18n/src/plural.rs"));
        }
        let _ = writeln!(js, "    {}: {{", quote(locale));
        compile_catalog(&mut js, locale, files, false)?;
        js.push_str("    },\n");
    }
    if let Some((_, files)) = cats.iter().find(|(l, _)| *l == FALLBACK) {
        let _ = writeln!(js, "    {}: {{", quote(PSEUDO));
        compile_catalog(&mut js, PSEUDO, files, true)?;
        js.push_str("    },\n");
    }
    js.push_str("};\n");
    js.push_str(RUNTIME);
    Ok(js)
}

fn compile_catalog(
    js: &mut String,
    locale: &str,
    files: &[(&str, &str)],
    pseudo: bool,
) -> Result<(), String> {
    for (file, source) in files {
        let resource = fluent_syntax::parser::parse(*source)
            .map_err(|(_, errors)| format!("{locale}/{file}: no se puede leer: {errors:?}"))?;
        for entry in resource.body {
            let (key, value, attributes) = match entry {
                Entry::Message(m) => (m.id.name.to_string(), m.value, m.attributes.len()),
                Entry::Term(t) => (format!("-{}", t.id.name), Some(t.value), t.attributes.len()),
                _ => continue,
            };
            if attributes > 0 {
                return Err(format!("{locale}/{file}: {key}: la UI no usa atributos de Fluent"));
            }
            let Some(value) = value else { continue };
            let ctx = Ctx { locale, file, key: &key, pseudo };
            let body = pattern(&ctx, &value)?;
            let _ = writeln!(js, "        {}: function (a, L) {{ return {body}; }},", quote(&key));
        }
    }
    Ok(())
}

struct Ctx<'a> {
    locale: &'a str,
    file: &'a str,
    key: &'a str,
    pseudo: bool,
}

impl Ctx<'_> {
    fn err(&self, what: &str) -> String {
        format!("{}/{}: {}: {what}", self.locale, self.file, self.key)
    }
}

fn quote(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

fn pattern(ctx: &Ctx, p: &Pattern<&str>) -> Result<String, String> {
    if p.elements.is_empty() {
        return Ok("\"\"".into());
    }
    let mut parts = vec![];
    for el in &p.elements {
        parts.push(match el {
            PatternElement::TextElement { value } => {
                if ctx.pseudo {
                    quote(&pseudo_text(value))
                } else {
                    quote(value)
                }
            }
            PatternElement::Placeable { expression } => expression_text(ctx, expression)?,
        });
    }
    Ok(format!("\"\" + {}", parts.join(" + ")))
}

/// Una expresión que se escribe (siempre un texto).
fn expression_text(ctx: &Ctx, e: &Expression<&str>) -> Result<String, String> {
    match e {
        Expression::Inline(inline) => inline_text(ctx, inline),
        Expression::Select { selector, variants } => {
            let sel = inline_raw(ctx, selector)?;
            let mut keys = vec![];
            let mut default = None;
            for (i, v) in variants.iter().enumerate() {
                keys.push(match &v.key {
                    VariantKey::Identifier { name } => format!("s:{name}"),
                    VariantKey::NumberLiteral { value } => format!("n:{value}"),
                });
                if v.default {
                    default = Some(i);
                }
            }
            let default = default.ok_or_else(|| ctx.err("una variante sin `*` por defecto"))?;
            let mut chain = String::from("(function (k) { return ");
            for (i, v) in variants.iter().enumerate() {
                let _ = write!(chain, "k === {i} ? ({}) : ", pattern(ctx, &v.value)?);
            }
            chain.push_str("\"\"; })");
            Ok(format!("{chain}(L.sel({sel}, {}, {default}))", serde_json::to_string(&keys).unwrap()))
        }
    }
}

fn inline_text(ctx: &Ctx, e: &InlineExpression<&str>) -> Result<String, String> {
    Ok(match e {
        InlineExpression::StringLiteral { value } => {
            quote(&fluent_syntax::unicode::unescape_unicode_to_string(value))
        }
        InlineExpression::NumberLiteral { value } => quote(&number_literal(value)),
        InlineExpression::VariableReference { id } => format!("L.v(a, {})", quote(id.name)),
        InlineExpression::FunctionReference { id, .. } => {
            format!("L.show({}, {})", inline_raw(ctx, e)?, quote(&format!("{}()", id.name)))
        }
        InlineExpression::MessageReference { id, attribute } => {
            if attribute.is_some() {
                return Err(ctx.err("la UI no usa atributos de Fluent"));
            }
            format!("L.msg({}, a)", quote(id.name))
        }
        InlineExpression::TermReference { id, attribute, arguments } => {
            if attribute.is_some() {
                return Err(ctx.err("la UI no usa atributos de Fluent"));
            }
            let mut args = vec![];
            if let Some(call) = arguments {
                if !call.positional.is_empty() {
                    return Err(ctx.err("un término solo lleva argumentos con nombre"));
                }
                for named in &call.named {
                    args.push(format!("{}: {}", quote(named.name.name), inline_raw(ctx, &named.value)?));
                }
            }
            format!("L.msg({}, {{{}}})", quote(&format!("-{}", id.name)), args.join(", "))
        }
        InlineExpression::Placeable { expression } => expression_text(ctx, expression)?,
    })
}

/// Una expresión como valor (número o texto), para elegir variantes y para argumentos.
fn inline_raw(ctx: &Ctx, e: &InlineExpression<&str>) -> Result<String, String> {
    Ok(match e {
        InlineExpression::VariableReference { id } => format!("L.raw(a, {})", quote(id.name)),
        InlineExpression::NumberLiteral { value } => {
            value.parse::<f64>().map(|n| format!("{n}")).map_err(|_| ctx.err("número inválido"))?
        }
        InlineExpression::StringLiteral { value } => {
            quote(&fluent_syntax::unicode::unescape_unicode_to_string(value))
        }
        InlineExpression::FunctionReference { id, arguments } => match id.name {
            "NUMBER" => match arguments.positional.first() {
                Some(arg) => format!("L.num({})", inline_raw(ctx, arg)?),
                None => "undefined".into(),
            },
            other => return Err(ctx.err(&format!("la UI no conoce la función {other}()"))),
        },
        other => inline_text(ctx, other)?,
    })
}

/// Cómo escribe `fluent-bundle` un número literal: con los decimales que tenga.
fn number_literal(raw: &str) -> String {
    if raw.contains('.') {
        let n: f64 = raw.parse().unwrap_or(0.0);
        let decimals = raw.split('.').nth(1).map_or(0, str::len);
        format!("{n:.decimals$}")
    } else {
        raw.parse::<f64>().map(|n| n.to_string()).unwrap_or_else(|_| raw.to_string())
    }
}

const HEADER: &str = "\
.pragma library
// GENERADO por crates/foo-i18n (src/qml.rs) a partir de i18n/<locale>/*.ftl. No se edita a mano:
// después de tocar un catálogo, `tools/i18n-export.sh`. La prueba `the_qml_module_is_up_to_date`
// falla si quedó viejo.
";

const RUNTIME: &str = r#"
function base(locale) {
    return String(locale).split(/[-_]/)[0];
}

function isRtl(locale) {
    return RTL.indexOf(base(locale)) >= 0;
}

function pluralOf(locale, n) {
    var rule = plurals[locale === PSEUDO ? FALLBACK : base(locale)];
    if (!rule) return "other";
    var s = String(n);
    var abs = Math.abs(n);
    var dot = s.indexOf(".");
    var v = dot < 0 ? 0 : s.length - dot - 1;
    return rule(abs, Math.floor(abs), v);
}

function context(locale, catalog) {
    return {
        locale: locale,
        raw: function (a, name) {
            return a && a[name] !== undefined && a[name] !== null ? a[name] : undefined;
        },
        v: function (a, name) {
            var x = this.raw(a, name);
            return x === undefined ? "{$" + name + "}" : String(x);
        },
        // NUMBER() devuelve su argumento tal cual (un texto sigue siendo texto, como en Rust).
        num: function (x) {
            return x;
        },
        // Una función sin valor se escribe como en Rust: `NUMBER()`.
        show: function (x, call) {
            return x === undefined ? call : String(x);
        },
        msg: function (id, a) {
            var f = catalog[id];
            return f ? f(a, this) : "{" + id + "}";
        },
        sel: function (value, keys, def) {
            var category = typeof value === "number" ? pluralOf(this.locale, value) : null;
            for (var i = 0; i < keys.length; i++) {
                var kind = keys[i].charAt(0), key = keys[i].slice(2);
                if (typeof value === "number") {
                    if (kind === "n" && Number(key) === value) return i;
                    if (kind === "s" && key === category) return i;
                } else if (typeof value === "string") {
                    if (kind === "s" && key === value) return i;
                }
            }
            return def;
        }
    };
}

// Normaliza un código del sistema (`es_AR.UTF-8`) a BCP 47 (`es-AR`); `C` y `POSIX` no cuentan.
function normalize(raw) {
    var code = String(raw).split(/[.@]/)[0].trim().replace(/_/g, "-");
    if (code === "" || code === "C" || code === "POSIX") return null;
    var parts = code.split("-");
    var out = parts[0].toLowerCase();
    for (var i = 1; i < parts.length; i++)
        out += "-" + (parts[i].length === 2 ? parts[i].toUpperCase() : parts[i]);
    return out;
}

function pick(raw) {
    var code = normalize(raw);
    if (code === null) return null;
    if (available.indexOf(code) >= 0) return code;
    var b = base(code);
    return available.indexOf(b) >= 0 ? b : null;
}

// El idioma: `setting` es la clave `language` (`auto` o un código) y `system` los del sistema.
function resolve(setting, system) {
    setting = String(setting || "").trim();
    if (setting !== "" && setting !== "auto") return pick(setting) || FALLBACK;
    for (var i = 0; i < (system || []).length; i++) {
        var hit = pick(system[i]);
        if (hit) return hit;
    }
    return FALLBACK;
}

function chain(locale) {
    if (locale === PSEUDO) return [PSEUDO];
    var out = [locale];
    if (base(locale) !== locale) out.push(base(locale));
    out.push(FALLBACK);
    return out.filter(function (l, i) { return catalogs[l] && out.indexOf(l) === i; });
}

function has(locale, id) {
    var ch = chain(locale);
    for (var i = 0; i < ch.length; i++)
        if (Object.prototype.hasOwnProperty.call(catalogs[ch[i]], id) && id.charAt(0) !== "-") return true;
    return false;
}

// El texto del mensaje `id` en `locale`, con sus argumentos. Si no existe, el id.
function format(locale, id, args) {
    var ch = chain(locale);
    for (var i = 0; i < ch.length; i++) {
        var catalog = catalogs[ch[i]];
        if (id.charAt(0) !== "-" && Object.prototype.hasOwnProperty.call(catalog, id)) {
            var out = catalog[id](args || {}, context(ch[i], catalog));
            return locale === PSEUDO ? "⟦" + out + "⟧" : out;
        }
    }
    return id;
}

// El nombre de cada idioma en su propio idioma.
function languages() {
    return available.map(function (code) {
        var name = code === PSEUDO ? format(PSEUDO, "language-name", {}) : format(code, "language-name", {});
        return { code: code, name: name, rtl: isRtl(code) };
    });
}
"#;
