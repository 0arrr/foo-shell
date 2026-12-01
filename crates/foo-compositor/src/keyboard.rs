//! La distribución del teclado (el «layout» de xkb): cuáles hay configuradas, cuál está activa y
//! un nombre corto para la barra (`ES`, `US`).
//!
//! Cada compositor la da a su manera: niri con nombres largos (`"Spanish"`, `"English (US)"`) y
//! un índice; Hyprland con los códigos de xkb (`"us,es"`) y el nombre largo de la activa
//! (`active_keymap`). El nombre corto sale siempre del nombre largo, con [`short_name`].

use serde::{Deserialize, Serialize};

/// Las distribuciones del teclado. Vacío (sin `layouts`) si el compositor no las informa.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keyboard {
    /// Las distribuciones configuradas, en orden. En niri son nombres largos (`"English (US)"`);
    /// en Hyprland, los códigos de xkb (`"us"`, `"es"`).
    #[serde(default)]
    pub layouts: Vec<String>,
    /// Índice de la activa dentro de `layouts`.
    #[serde(default)]
    pub current: u32,
    /// Nombre largo de la activa (`"Spanish"`, `"English (US)"`); vacío si no hay.
    #[serde(default)]
    pub name: String,
    /// Código corto de la activa, en mayúsculas (`"ES"`, `"US"`); vacío si no hay.
    #[serde(default)]
    pub short: String,
}

impl Keyboard {
    /// A partir de la lista de nombres y el índice de la activa (como lo da niri). Un índice fuera
    /// de la lista queda en 0.
    pub fn new(layouts: Vec<String>, current: u32) -> Keyboard {
        let current = if (current as usize) < layouts.len() { current } else { 0 };
        let mut keyboard = Keyboard { layouts, current, ..Keyboard::default() };
        keyboard.refresh_names();
        keyboard
    }

    /// Cambia la activa (evento «se cambió de distribución»). Un índice fuera de la lista se ignora.
    pub fn switch_to(&mut self, current: u32) {
        if (current as usize) < self.layouts.len() {
            self.current = current;
            self.refresh_names();
        }
    }

    /// Recalcula `name` y `short` a partir de `layouts` y `current`.
    fn refresh_names(&mut self) {
        self.name = self.layouts.get(self.current as usize).cloned().unwrap_or_default();
        self.short = short_name(&self.name);
    }
}

/// Lenguas de xkb y el código que se muestra (el de xkb, en mayúsculas: casi siempre el del país).
const LANGUAGES: &[(&str, &str)] = &[
    ("albanian", "AL"),
    ("arabic", "AR"),
    ("armenian", "AM"),
    ("belarusian", "BY"),
    ("bulgarian", "BG"),
    ("catalan", "ES"),
    ("chinese", "CN"),
    ("croatian", "HR"),
    ("czech", "CZ"),
    ("danish", "DK"),
    ("dutch", "NL"),
    ("english", "US"),
    ("estonian", "EE"),
    ("finnish", "FI"),
    ("french", "FR"),
    ("georgian", "GE"),
    ("german", "DE"),
    ("greek", "GR"),
    ("hebrew", "IL"),
    ("hindi", "IN"),
    ("hungarian", "HU"),
    ("icelandic", "IS"),
    ("irish", "IE"),
    ("italian", "IT"),
    ("japanese", "JP"),
    ("kazakh", "KZ"),
    ("korean", "KR"),
    ("latvian", "LV"),
    ("lithuanian", "LT"),
    ("norwegian", "NO"),
    ("persian", "IR"),
    ("polish", "PL"),
    ("portuguese", "PT"),
    ("romanian", "RO"),
    ("russian", "RU"),
    ("serbian", "RS"),
    ("slovak", "SK"),
    ("slovenian", "SI"),
    ("spanish", "ES"),
    ("swedish", "SE"),
    ("thai", "TH"),
    ("turkish", "TR"),
    ("ukrainian", "UA"),
    ("vietnamese", "VN"),
];

/// Lo que va entre paréntesis y cambia el código (la variante es de otro país).
const REGIONS: &[(&str, &str)] = &[
    ("brazil", "BR"),
    ("latin american", "LA"),
    ("canada", "CA"),
    ("switzerland", "CH"),
    ("belgium", "BE"),
    ("austria", "AT"),
    ("australia", "AU"),
    ("south africa", "ZA"),
    ("new zealand", "NZ"),
    ("india", "IN"),
];

/// El código corto de una distribución a partir de su nombre de xkb.
///
/// - Lo primero entre paréntesis, si es un código de dos letras: `"English (US)"` → `US`,
///   `"English (UK, Dvorak)"` → `UK`.
/// - Una región conocida entre paréntesis: `"Portuguese (Brazil)"` → `BR`, `"Spanish (Latin
///   American)"` → `LA`.
/// - La lengua: `"Spanish"` → `ES`, `"German (Dvorak)"` → `DE`, `"English (Dvorak)"` → `US`.
/// - Si no, las dos primeras letras en mayúsculas (`"us"` → `US`, `"Esperanto"` → `ES`... que es
///   lo mejor que se puede adivinar).
pub fn short_name(name: &str) -> String {
    let name = name.trim();
    let (language, region) = match name.split_once('(') {
        Some((language, rest)) => (language.trim(), rest.split(')').next().unwrap_or("").trim()),
        None => (name, ""),
    };
    let first = region.split(',').next().unwrap_or("").trim();
    if first.len() == 2 && first.chars().all(|c| c.is_ascii_uppercase()) {
        return first.to_string();
    }
    let region = region.to_lowercase();
    if let Some((_, code)) = REGIONS.iter().find(|(r, _)| region.starts_with(r)) {
        return (*code).to_string();
    }
    let language = language.to_lowercase();
    if let Some((_, code)) = LANGUAGES.iter().find(|(l, _)| language == *l) {
        return (*code).to_string();
    }
    name.chars().filter(|c| c.is_alphabetic()).take(2).flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_from_xkb_names() {
        assert_eq!(short_name("Spanish"), "ES");
        assert_eq!(short_name("English (US)"), "US");
        assert_eq!(short_name("English (UK)"), "UK");
        assert_eq!(short_name("English (US, intl., with dead keys)"), "US");
        assert_eq!(short_name("English (Dvorak)"), "US");
        assert_eq!(short_name("German (Dvorak)"), "DE");
        assert_eq!(short_name("Spanish (Latin American)"), "LA");
        assert_eq!(short_name("Portuguese (Brazil)"), "BR");
        assert_eq!(short_name("Portuguese"), "PT");
        assert_eq!(short_name("French (Canada)"), "CA");
        assert_eq!(short_name("Russian"), "RU");
    }

    #[test]
    fn unknown_names_fall_back_to_the_first_two_letters() {
        assert_eq!(short_name("us"), "US");
        assert_eq!(short_name("latam"), "LA");
        assert_eq!(short_name("Esperanto"), "ES");
        assert_eq!(short_name("Ñandú"), "ÑA");
        assert_eq!(short_name("  "), "");
        assert_eq!(short_name(""), "");
    }

    #[test]
    fn new_and_switch_keep_the_index_in_range() {
        let k = Keyboard::new(vec!["English (US)".into(), "Spanish".into()], 1);
        assert_eq!((k.current, k.name.as_str(), k.short.as_str()), (1, "Spanish", "ES"));
        let k = Keyboard::new(vec!["Spanish".into()], 7);
        assert_eq!((k.current, k.short.as_str()), (0, "ES"));
        let mut k = Keyboard::new(vec!["Spanish".into(), "English (US)".into()], 0);
        k.switch_to(1);
        assert_eq!(k.short, "US");
        k.switch_to(9);
        assert_eq!(k.short, "US", "un índice que no existe no cambia nada");
        assert_eq!(Keyboard::new(Vec::new(), 0), Keyboard::default());
    }

    #[test]
    fn json_shape() {
        let k = Keyboard::new(vec!["English (US)".into(), "Spanish".into()], 1);
        assert_eq!(
            serde_json::to_string(&k).unwrap(),
            r#"{"layouts":["English (US)","Spanish"],"current":1,"name":"Spanish","short":"ES"}"#
        );
    }
}
