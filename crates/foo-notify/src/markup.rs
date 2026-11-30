//! Limpieza del cuerpo de una notificación.
//!
//! La especificación deja que el cuerpo traiga un marcado parecido a HTML (`<b>`, `<i>`, `<u>`,
//! `<a href>`, `<img>`), y la UI lo dibuja con el texto con estilo de Qt, que **también** entiende
//! `<img src="...">` y puede ir a buscar esa imagen a internet: una notificación podría rastrear al
//! usuario solo por mostrarse. Por eso acá se deja pasar únicamente lo que foo usa y todo lo demás se
//! descarta (el texto de adentro queda):
//!
//! - `<b>`, `<i>`, `<u>` y `<br>`, sin atributos.
//! - `<a href="...">`, solo si el destino es `http://`, `https://` o `mailto:`.
//!
//! Esto no escapa el texto: un `<` que no abre una etiqueta se convierte en `&lt;`.

/// Lo más largo que se acepta de un enlace.
const MAX_HREF: usize = 500;

/// Devuelve `body` solo con las etiquetas permitidas.
pub fn sanitize(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    // Cuántos `<a>` abiertos se dejaron pasar: un `</a>` suelto no se deja pasar.
    let mut open_links = 0usize;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        rest = &rest[lt..];
        // Un `<` abre una etiqueta solo si lo sigue una letra, `/` o `!`; y la etiqueta tiene que
        // cerrarse. Si no, es texto (`3 < 5`).
        let starts_tag =
            rest[1..].chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '/' || c == '!');
        let Some(gt) = starts_tag.then(|| tag_end(rest)).flatten() else {
            out.push_str("&lt;");
            rest = &rest[1..];
            continue;
        };
        let tag = &rest[1..gt];
        rest = &rest[gt + 1..];

        let (closing, inner) = match tag.strip_prefix('/') {
            Some(inner) => (true, inner),
            None => (false, tag),
        };
        let name =
            inner.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("").to_ascii_lowercase();
        match (name.as_str(), closing) {
            ("b" | "i" | "u", true) => out.push_str(&format!("</{name}>")),
            ("b" | "i" | "u", false) => out.push_str(&format!("<{name}>")),
            ("br", false) => out.push_str("<br>"),
            ("a", true) if open_links > 0 => {
                open_links -= 1;
                out.push_str("</a>");
            }
            ("a", false) => {
                if let Some(href) = href(inner).filter(|h| allowed_link(h)) {
                    open_links += 1;
                    out.push_str(&format!("<a href=\"{href}\">"));
                }
            }
            // Cualquier otra etiqueta (`img`, `font`, `script`...) se descarta.
            _ => {}
        }
    }
    out.push_str(rest);
    // Los enlaces que quedaron abiertos se cierran, así no se estira el subrayado.
    for _ in 0..open_links {
        out.push_str("</a>");
    }
    out
}

/// Dónde termina la etiqueta que empieza en `text` (que empieza con `<`): el primer `>` que no esté
/// entre comillas, así un `>` adentro de un `href="..."` no corta la etiqueta a la mitad.
fn tag_end(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (at, c) in text.char_indices().skip(1) {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(at),
            _ => {}
        }
    }
    None
}

/// El valor de `href` de una etiqueta `a`, entre comillas dobles o simples, sin las comillas ni
/// nada que pueda cerrar el atributo o la etiqueta.
fn href(tag: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let at = lower.find("href")?;
    let value = tag[at + 4..].trim_start().strip_prefix('=')?.trim_start();
    let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let end = value[1..].find(quote)?;
    let url: String =
        value[1..1 + end].trim().chars().filter(|c| !matches!(c, '"' | '\'' | '<' | '>')).collect();
    (!url.is_empty() && url.chars().count() <= MAX_HREF).then_some(url)
}

fn allowed_link(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|scheme| lower.starts_with(scheme))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_simple_formatting() {
        assert_eq!(
            sanitize("hola <b>mundo</b> y <i>más</i> <u>texto</u><br>fin"),
            "hola <b>mundo</b> y <i>más</i> <u>texto</u><br>fin"
        );
        // Mayúsculas, espacios y la barra del `<br/>` no importan.
        assert_eq!(sanitize("<B>a</B><BR/>b<br />c"), "<b>a</b><br>b<br>c");
        // Los atributos de las etiquetas de formato se descartan.
        assert_eq!(sanitize("<b onclick=\"x()\" style='color:red'>a</b>"), "<b>a</b>");
    }

    #[test]
    fn images_never_get_through() {
        for body in [
            "<img src=\"https://rastreador.example/pixel.png\">",
            "<IMG SRC='file:///etc/passwd'/>",
            "antes <img src=x width=1 height=1> después",
            "<img\nsrc=\"http://x\">",
        ] {
            let clean = sanitize(body);
            assert!(!clean.to_lowercase().contains("img") && !clean.contains("src"), "{body} -> {clean}");
        }
        assert_eq!(sanitize("antes <img src=x> después"), "antes  después");
    }

    #[test]
    fn other_tags_are_dropped_and_their_text_stays() {
        assert_eq!(sanitize("<script>alert(1)</script>ok"), "alert(1)ok");
        assert_eq!(sanitize("<font size=40 color=red>grande</font>"), "grande");
        assert_eq!(sanitize("<h1>título</h1><p>párrafo</p><table><td>x</td></table>"), "títulopárrafox");
        assert_eq!(sanitize("<!-- comentario -->visible"), "visible");
    }

    #[test]
    fn links_only_with_safe_destinations() {
        assert_eq!(
            sanitize("<a href=\"https://foo.example/x?a=1\">link</a>"),
            "<a href=\"https://foo.example/x?a=1\">link</a>"
        );
        assert_eq!(sanitize("<a href='mailto:a@b.c'>mail</a>"), "<a href=\"mailto:a@b.c\">mail</a>");
        assert_eq!(sanitize("<A HREF = \"HTTP://X.ORG\">x</A>"), "<a href=\"HTTP://X.ORG\">x</a>");
        // Esquemas que ejecutan o leen cosas, o destinos raros: el texto queda, el enlace no.
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,<b>x",
            "ftp://x",
            "//x.org",
            "/ruta/local",
            "",
        ] {
            let clean = sanitize(&format!("<a href=\"{bad}\">texto</a>"));
            assert_eq!(clean, "texto", "{bad:?}");
        }
        // Sin href o con href sin comillas no hay enlace.
        assert_eq!(sanitize("<a>x</a>"), "x");
        assert_eq!(sanitize("<a href=https://x.org>x</a>"), "x");
    }

    #[test]
    fn a_link_cannot_break_out_of_its_attribute() {
        let clean = sanitize("<a href=\"https://x.org/\" onmouseover=\"alert(1)\">x</a>");
        assert_eq!(clean, "<a href=\"https://x.org/\">x</a>");
        // Las comillas y los ángulos de adentro del destino se quitan.
        let clean = sanitize("<a href='https://x.org/\"><img src=y>'>x</a>");
        // El `img` queda como texto inofensivo de la ruta: no hay ninguna etiqueta nueva ni
        // comillas que cierren el atributo.
        assert_eq!(clean, "<a href=\"https://x.org/img src=y\">x</a>");
        assert_eq!(clean.matches('<').count(), 2, "solo <a> y </a>");
        let long = format!("<a href=\"https://x.org/{}\">x</a>", "a".repeat(600));
        assert_eq!(sanitize(&long), "x", "un destino larguísimo no es un enlace");
    }

    #[test]
    fn closing_tags_stay_balanced_for_links() {
        assert_eq!(sanitize("</a>suelto"), "suelto");
        assert_eq!(
            sanitize("<a href=\"https://x.org\">sin cerrar"),
            "<a href=\"https://x.org\">sin cerrar</a>"
        );
        assert_eq!(sanitize("<a href=\"javascript:x\">a</a></a>"), "a");
    }

    #[test]
    fn a_stray_angle_bracket_is_text() {
        assert_eq!(sanitize("3 < 5 y 7 > 2"), "3 &lt; 5 y 7 > 2");
        assert_eq!(sanitize("x <"), "x &lt;");
        assert_eq!(sanitize("a<b"), "a&lt;b");
        // Sin nada raro, el texto pasa igual (incluidas las entidades que ya vienen escapadas).
        assert_eq!(sanitize("Tom &amp; Jerry"), "Tom &amp; Jerry");
        assert_eq!(sanitize(""), "");
    }

    #[test]
    fn hostile_input_does_not_panic() {
        for body in [
            "<",
            ">",
            "<<<>>>",
            "<a href=",
            "<a href=\"",
            "<a href=\"x",
            "</",
            "<//>",
            "<\u{0}>",
            "<a href='\u{1F525}'>",
            "<b",
            "<é>ñ</é>",
        ] {
            let _ = sanitize(body);
        }
    }
}
