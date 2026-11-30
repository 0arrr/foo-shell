//! Búsqueda de aplicaciones: coincidencia aproximada sobre el nombre, el tipo, las palabras clave
//! y el comando, más un empujón a lo que más se usa.

use crate::desktop::App;
use crate::history::{Entry, History};

/// Busca `query` entre `apps` y devuelve hasta `limit` resultados, de mejor a peor.
///
/// Cada palabra de la búsqueda tiene que coincidir con algo de la aplicación. Sin búsqueda
/// (`query` vacía) se devuelven todas, primero las más usadas. `now` son segundos desde 1970.
pub fn search<'a>(apps: &'a [App], query: &str, history: &History, now: u64, limit: usize) -> Vec<&'a App> {
    search_scored(apps, query, history, now, limit).into_iter().map(|(_, app)| app).collect()
}

/// Como [`search`], pero con el puntaje de cada resultado (para mezclarlos con otros).
pub fn search_scored<'a>(
    apps: &'a [App],
    query: &str,
    history: &History,
    now: u64,
    limit: usize,
) -> Vec<(f64, &'a App)> {
    let tokens: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();

    let mut scored: Vec<(f64, &App)> = apps
        .iter()
        .filter_map(|app| {
            let text = if tokens.is_empty() { 0.0 } else { match_score(app, &tokens)? };
            Some((text + frecency(history.launches.get(&app.id), now), app))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()))
    });
    scored.truncate(limit);
    scored
}

/// Puntaje de una ventana abierta para `query`, o `None` si no coincide. Cada palabra tiene que
/// coincidir con el título o con la aplicación.
pub fn score_window(query: &str, title: &str, app_id: &str) -> Option<WindowScore> {
    let (title, app_id) = (fold(title), fold(app_id));
    let (mut total, mut by_app) = (0.0, true);
    for token in fold(query).split_whitespace() {
        let by_title = text_score(token, &title, false);
        let from_app = 0.8 * text_score(token, &app_id, false);
        let best = by_title.max(from_app);
        if best <= 0.0 {
            return None;
        }
        by_app &= from_app >= by_title;
        total += best;
    }
    Some(WindowScore { score: total, by_app })
}

/// Qué tan bien coincide una ventana con una búsqueda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowScore {
    pub score: f64,
    /// Coincidió por la aplicación a la que pertenece (no por el título): es una ventana de la
    /// aplicación que se está buscando.
    pub by_app: bool,
}

/// Puntaje de coincidencia de todas las palabras, o `None` si alguna no coincide con nada.
fn match_score(app: &App, tokens: &[String]) -> Option<f64> {
    let name = fold(&app.name);
    let generic = app.generic_name.as_deref().map(fold);
    let comment = app.comment.as_deref().map(fold);
    let id = fold(app.id.strip_suffix(".desktop").unwrap_or(&app.id));
    let program = fold(program_name(&app.exec));
    let keywords: Vec<String> = app.keywords.iter().map(|k| fold(k)).collect();

    let mut total = 0.0;
    for token in tokens {
        let mut best = text_score(token, &name, true);
        let mut consider = |weight: f64, text: &str| best = best.max(weight * text_score(token, text, false));
        if let Some(g) = &generic {
            consider(0.7, g);
        }
        for k in &keywords {
            consider(0.6, k);
        }
        consider(0.5, &program);
        consider(0.35, &id);
        if let Some(c) = &comment {
            consider(0.25, c);
        }
        if best <= 0.0 {
            return None;
        }
        total += best;
    }
    Some(total)
}

/// Nombre del programa de un `Exec=` (sin ruta ni argumentos).
fn program_name(exec: &str) -> &str {
    let first = exec.split_whitespace().next().unwrap_or("").trim_matches('"');
    first.rsplit('/').next().unwrap_or(first)
}

/// Qué tan bien coincide `token` con `text` (ambos ya normalizados), de 0 a 100. Con `fuzzy` se
/// aceptan también letras sueltas en orden; eso solo se usa con el nombre, porque en los demás
/// campos (comando, comentario...) da coincidencias sin sentido.
pub(crate) fn text_score(token: &str, text: &str, fuzzy: bool) -> f64 {
    if text.is_empty() || token.is_empty() {
        return 0.0;
    }
    if text == token {
        return 100.0;
    }
    if text.starts_with(token) {
        // Mejor cuanto más corto es el texto: `fire` en `firefox` gana a `fire en un teatro`.
        return 90.0 - (text.len() - token.len()).min(20) as f64 * 0.5;
    }
    if words(text).any(|w| w.starts_with(token)) {
        return 70.0;
    }
    if text.contains(token) {
        return 45.0;
    }
    // Letras en orden, aunque separadas (`ffx` en `firefox`). Solo desde 3 letras, para que no
    // coincida con casi todo.
    if fuzzy && token.chars().count() >= 3 {
        if let Some(gaps) = subsequence_gaps(token, text) {
            return (30.0 - gaps as f64).max(5.0);
        }
    }
    0.0
}

/// Cuántas letras de `text` sobran entre la primera y la última coincidencia, si todas las de
/// `token` aparecen en orden.
fn subsequence_gaps(token: &str, text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    let mut first = None;
    let mut last = 0;
    let mut matched = 0;
    for want in token.chars() {
        let (i, _) = chars.find(|(_, c)| *c == want)?;
        first.get_or_insert(i);
        last = i;
        matched += 1;
    }
    let span = last - first? + 1;
    Some(span.saturating_sub(matched))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// Empujón por uso: crece con la cantidad de lanzamientos y con lo reciente. Es chico a
/// propósito (máximo 40) para desempatar entre coincidencias parecidas, no para tapar una
/// coincidencia mucho mejor.
pub(crate) fn frecency(entry: Option<&Entry>, now: u64) -> f64 {
    let Some(entry) = entry else { return 0.0 };
    let days = now.saturating_sub(entry.last) as f64 / 86_400.0;
    let recent = if days < 1.0 {
        10.0
    } else if days < 7.0 {
        5.0
    } else if days < 30.0 {
        2.0
    } else {
        0.0
    };
    (12.0 * (1.0 + entry.count as f64).ln() + recent).min(40.0)
}

/// Minúsculas y sin acentos, para que `camara` encuentre `Cámara`.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, generic: &str, keywords: &[&str], exec: &str) -> App {
        App {
            id: format!("{id}.desktop"),
            name: name.into(),
            generic_name: (!generic.is_empty()).then(|| generic.into()),
            keywords: keywords.iter().map(|k| k.to_string()).collect(),
            exec: exec.into(),
            ..App::default()
        }
    }

    fn catalog() -> Vec<App> {
        vec![
            app("firefox", "Firefox", "Navegador web", &["internet", "www"], "firefox %u"),
            app("foot", "Foot", "Terminal", &["shell", "prompt"], "foot"),
            app("camara", "Cámara", "Fotografía", &["foto"], "cheese"),
            app("kitty", "kitty", "Terminal", &["shell"], "kitty"),
            app("file-roller", "Gestor de archivos comprimidos", "", &[], "file-roller %U"),
            app("fire-theater", "Fire en un teatro", "", &[], "fire-theater"),
        ]
    }

    fn names(results: Vec<&App>) -> Vec<&str> {
        results.into_iter().map(|a| a.name.as_str()).collect()
    }

    fn find(query: &str) -> Vec<String> {
        let apps = catalog();
        search(&apps, query, &History::default(), 0, 10).into_iter().map(|a| a.name.clone()).collect()
    }

    #[test]
    fn prefix_beats_contains_and_shorter_wins() {
        // `fire` es prefijo de las dos; gana la de nombre más corto.
        assert_eq!(find("fire"), ["Firefox", "Fire en un teatro"]);
        // `fox` solo está dentro de Firefox.
        assert_eq!(find("fox"), ["Firefox"]);
    }

    #[test]
    fn ignores_case_and_accents() {
        assert_eq!(find("CAMARA"), ["Cámara"]);
        assert_eq!(find("cámara"), ["Cámara"]);
    }

    #[test]
    fn matches_generic_name_keywords_and_program() {
        assert_eq!(find("navegador"), ["Firefox"]);
        assert_eq!(find("internet"), ["Firefox"]);
        // `terminal` está en el tipo de foot y kitty.
        assert_eq!(find("terminal"), ["Foot", "kitty"]);
        // El comando: `cheese` es el programa de Cámara.
        assert_eq!(find("cheese"), ["Cámara"]);
    }

    #[test]
    fn every_word_has_to_match() {
        assert_eq!(find("terminal shell"), ["Foot", "kitty"]);
        assert!(find("terminal internet").is_empty());
        assert!(find("zzzz").is_empty());
    }

    #[test]
    fn letters_in_order_find_things_from_three_letters() {
        assert_eq!(find("ffx"), ["Firefox"]);
        // Con dos letras no se busca por letras sueltas.
        assert!(find("fx").is_empty());
    }

    #[test]
    fn empty_query_lists_everything_by_use_then_name() {
        let apps = catalog();
        let mut history = History::default();
        history.record("kitty.desktop", 1000);
        history.record("kitty.desktop", 1100);
        history.record("foot.desktop", 1000);
        let all = names(search(&apps, "", &history, 1200, 10));
        assert_eq!(&all[..2], ["kitty", "Foot"]);
        assert_eq!(all.len(), apps.len());
        assert_eq!(names(search(&apps, "", &history, 1200, 3)).len(), 3);
    }

    #[test]
    fn use_breaks_ties_but_does_not_beat_a_much_better_match() {
        let apps = catalog();
        let mut history = History::default();
        for _ in 0..50 {
            history.record("kitty.desktop", 1000);
        }
        // `shell` es palabra clave de foot y de kitty: la usada gana.
        assert_eq!(names(search(&apps, "shell", &history, 1000, 10)), ["kitty", "Foot"]);
        // Pero `foot` por nombre exacto le gana a kitty aunque sea mucho más usada.
        assert_eq!(names(search(&apps, "foot", &history, 1000, 10))[0], "Foot");
    }

    #[test]
    fn old_use_counts_less_than_recent_use() {
        let day = 86_400;
        let recent = frecency(Some(&Entry { count: 3, last: 100 * day - 100 }), 100 * day);
        let old = frecency(Some(&Entry { count: 3, last: 10 * day }), 100 * day);
        assert!(recent > old);
        assert_eq!(frecency(None, 0), 0.0);
        assert!(frecency(Some(&Entry { count: u32::MAX, last: 0 }), 0) <= 40.0);
    }
}
