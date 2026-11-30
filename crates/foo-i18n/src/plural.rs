//! Las reglas de plural (CLDR, cardinales) para la UI en QML.
//!
//! En Rust las pone `fluent-bundle` (con `intl_pluralrules`). El motor de JS de QML no tiene
//! `Intl.PluralRules`, así que el módulo generado trae estas funciones. Cada idioma que tenga
//! catálogo necesita su regla acá: la prueba `every_locale_has_a_js_plural_rule` lo exige, y la de
//! paridad compara cada regla con la de Rust.
//!
//! Variables de CLDR: `n` el valor absoluto, `i` la parte entera, `v` cuántos decimales se ven.

/// `(idioma base, cuerpo de una función JS de n, i, v que devuelve la categoría)`.
pub const RULES: &[(&str, &str)] = &[
    ("en", "return (i === 1 && v === 0) ? 'one' : 'other';"),
    (
        "es",
        "if (n === 1) return 'one'; \
         if (v === 0 && i !== 0 && i % 1000000 === 0) return 'many'; \
         return 'other';",
    ),
    (
        "ru",
        "if (v !== 0) return 'other'; \
         if (i % 10 === 1 && i % 100 !== 11) return 'one'; \
         if (i % 10 >= 2 && i % 10 <= 4 && (i % 100 < 12 || i % 100 > 14)) return 'few'; \
         return 'many';",
    ),
    (
        "pl",
        "if (v !== 0) return 'other'; \
         if (i === 1) return 'one'; \
         if (i % 10 >= 2 && i % 10 <= 4 && (i % 100 < 12 || i % 100 > 14)) return 'few'; \
         return 'many';",
    ),
    (
        "ar",
        "var m = n % 100; \
         if (n === 0) return 'zero'; \
         if (n === 1) return 'one'; \
         if (n === 2) return 'two'; \
         if (m >= 3 && m <= 10 && n === Math.floor(n)) return 'few'; \
         if (m >= 11 && m <= 99 && n === Math.floor(n)) return 'many'; \
         return 'other';",
    ),
];

/// La regla de un idioma (por su base: `es-AR` usa la de `es`).
pub fn rule(locale: &str) -> Option<&'static str> {
    let base = locale.split(['-', '_']).next().unwrap_or(locale);
    RULES.iter().find(|(l, _)| *l == base).map(|(_, body)| *body)
}
