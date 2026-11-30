#!/usr/bin/env python3
"""Arma el sitio de foo (GitHub Pages) a partir del repositorio.

    pip install -r site/requirements.txt
    python3 site/build.py            # escribe el sitio en _site/
    python3 site/build.py --check    # además, comprueba que no haya enlaces rotos

De dónde sale cada página:

* `site/guide/*.md`  el instructivo (lo escrito para esta página).
* `docs/*.md`       la referencia (los mismos archivos que se leen en el repositorio).
* `docs/adr/*.md`   las decisiones de arquitectura.
* `install/README.md`, `packaging/README.md` y `compositors/README.md`, como referencia.

Los enlaces entre archivos `.md` se reescriben a las páginas del sitio; los que apuntan a otros archivos
del repositorio (código, unidades de systemd...) van a GitHub. Nada se descarga: el sitio es HTML
estático, sin dependencias en el navegador. Lo publica .github/workflows/pages.yml. Decisiones:
docs/adr/0043-pagina-del-proyecto.md.
"""
import html
import posixpath
import re
import shutil
import sys
import types
from pathlib import Path

import markdown
from markdown.extensions.toc import slugify_unicode

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "_site"
REPO_URL = "https://github.com/0x0ar/foo"
SITE_NAME = "foo"

# Qué archivos del repositorio son páginas, y dónde quedan en el sitio.
EXTRA_DOCS = {
    "install/README.md": ("docs/fooos.html", "fooos: el instalador (referencia)"),
    "packaging/README.md": ("docs/empaquetado.html", "Empaquetado para Arch"),
    "compositors/README.md": ("docs/compositores.html", "Fragmentos para los compositores"),
}


class Page:
    def __init__(self, src, url, kind, meta=None):
        self.src = src            # ruta en el repositorio (posix)
        self.url = url            # ruta en el sitio
        self.kind = kind          # guia | doc | adr
        self.meta = meta or {}
        text = (ROOT / src).read_text(encoding="utf-8")
        self.meta.update(front_matter(text)[0])
        self.text = front_matter(text)[1]
        h1 = re.search(r"^#\s+(.+)$", self.text, re.M)
        self.title = self.meta.get("titulo") or (h1.group(1).strip() if h1 else Path(src).stem)
        if "titulo_pagina" in self.meta:
            self.title = self.meta["titulo_pagina"]
        self.summary = self.meta.get("resumen") or first_paragraph(self.text)
        self.body = ""
        self.toc = []


def front_matter(text):
    """Un bloque `---` con `clave: valor` al principio (solo para el instructivo)."""
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    meta = {}
    for line in m.group(1).splitlines():
        if ":" in line:
            k, v = line.split(":", 1)
            meta[k.strip()] = v.strip()
    return meta, text[m.end():]


def first_paragraph(text):
    for block in re.split(r"\n\s*\n", text):
        b = block.strip()
        if b and not b.startswith(("#", "```", "|", "-", "*", ">", "<", "1.")):
            b = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", b)
            b = re.sub(r"[`*_]", "", b).replace("\n", " ")
            return (b[:157] + "…") if len(b) > 160 else b
    return ""


def collect():
    pages = []
    guia = sorted((ROOT / "site/guide").glob("*.md"))
    for p in guia:
        rel = p.relative_to(ROOT).as_posix()
        slug = p.stem
        url = "index.html" if slug == "index" else f"guide/{slug}.html"
        pages.append(Page(rel, url, "guia"))
    for p in sorted((ROOT / "docs").glob("*.md")):
        pages.append(Page(p.relative_to(ROOT).as_posix(), f"docs/{p.stem}.html", "doc"))
    for p in sorted((ROOT / "docs/adr").glob("*.md")):
        pages.append(Page(p.relative_to(ROOT).as_posix(), f"adr/{p.stem}.html", "adr"))
    for src, (url, title) in EXTRA_DOCS.items():
        pg = Page(src, url, "doc")
        pg.title = title
        pages.append(pg)
    pages.sort(key=lambda p: (p.kind != "guia", int(p.meta.get("orden", 99)) if p.kind == "guia" else 0, p.src))
    return pages


def rel_url(from_url, to_url):
    """El enlace relativo de una página del sitio a otra."""
    start = posixpath.dirname(from_url) or "."
    return posixpath.relpath(to_url, start)


def fix_links(body, page, by_src, warnings):
    base = posixpath.dirname(page.src)

    def sub(m):
        href = html.unescape(m.group(1))  # Markdown ofusca los correos con entidades HTML
        if re.match(r"^(https?:|mailto:|#|/)", href) or not href:
            return m.group(0)
        path, _, frag = href.partition("#")
        target = posixpath.normpath(posixpath.join(base, path))
        suffix = f"#{frag}" if frag else ""
        if target in by_src:
            return f'href="{rel_url(page.url, by_src[target].url)}{suffix}"'
        full = ROOT / target
        if full.is_dir():
            return f'href="{REPO_URL}/tree/main/{target}{suffix}"'
        if full.exists():
            return f'href="{REPO_URL}/blob/main/{target}{suffix}"'
        warnings.append(f"{page.src}: enlace roto a «{href}»")
        return m.group(0)

    return re.sub(r'href="([^"]*)"', sub, body)


def render(pages):
    by_src = {p.src: p for p in pages}
    # Los índices no tienen un .md propio, pero se pueden enlazar como si lo tuvieran.
    by_src["docs/index.md"] = types.SimpleNamespace(url="docs/index.html")
    by_src["docs/adr/index.md"] = types.SimpleNamespace(url="adr/index.html")
    warnings = []
    md = markdown.Markdown(
        extensions=["tables", "fenced_code", "toc", "sane_lists", "attr_list", "md_in_html"],
        extension_configs={
            "toc": {
                "toc_depth": "2-3",
                "permalink": "#",
                "permalink_title": "Enlace a esta sección",
                # Las anclas conservan las tildes, como en GitHub: así los enlaces de la documentación
                # (`config.md#módulos-de-la-barra`) valen igual en el repositorio y en la página.
                "slugify": slugify_unicode,
            }
        },
    )
    for p in pages:
        md.reset()
        body = md.convert(p.text)
        flat = []

        def walk(tokens):
            for t in tokens:
                flat.append((t["level"], t["id"], t["name"]))
                walk(t.get("children", []))

        walk(md.toc_tokens)
        p.toc = flat
        p.body = fix_links(body, p, by_src, warnings)
    return by_src, warnings


def nav_html(pages, current):
    def link(p, label=None):
        cls = ' class="actual" aria-current="page"' if p.url == current.url else ""
        return f'<li><a href="{rel_url(current.url, p.url)}"{cls}>{html.escape(label or p.title)}</a></li>'

    guia = [p for p in pages if p.kind == "guia"]
    docs = [p for p in pages if p.kind == "doc"]
    out = ['<p class="grupo">Instructivo</p><ul>']
    out += [link(p, p.meta.get("nav")) for p in guia]
    out.append("</ul>")
    open_docs = " open" if current.kind in ("doc",) else ""
    out.append(f'<details{open_docs}><summary class="grupo">Referencia</summary><ul>')
    out.append(f'<li><a href="{rel_url(current.url, "docs/index.html")}">Todas las páginas</a></li>')
    out += [link(p, p.meta.get("nav") or p.title) for p in docs]
    out.append("</ul></details>")
    out.append(f'<p class="grupo"><a href="{rel_url(current.url, "adr/index.html")}">Decisiones (ADR)</a></p>')
    out.append(
        f'<p class="grupo"><a href="{REPO_URL}">Repositorio ↗</a></p>'
    )
    return "\n".join(out)


def toc_html(page):
    items = [(lvl, i, n) for lvl, i, n in page.toc if lvl >= 2]
    if len(items) < 3:
        return ""
    lis = "".join(
        f'<li class="n{lvl}"><a href="#{i}">{html.escape(re.sub(r"<[^>]+>", "", n))}</a></li>' for lvl, i, n in items
    )
    return f'<nav class="toc" aria-label="En esta página"><p>En esta página</p><ul>{lis}</ul></nav>'


def pager_html(pages, page):
    guia = [p for p in pages if p.kind == "guia"]
    if page not in guia:
        return ""
    i = guia.index(page)
    parts = []
    if i > 0:
        p = guia[i - 1]
        parts.append(f'<a class="ant" href="{rel_url(page.url, p.url)}"><small>Anterior</small>{html.escape(p.title)}</a>')
    if i < len(guia) - 1:
        p = guia[i + 1]
        parts.append(f'<a class="sig" href="{rel_url(page.url, p.url)}"><small>Siguiente</small>{html.escape(p.title)}</a>')
    return f'<div class="pager">{"".join(parts)}</div>' if parts else ""


TEMPLATE = """<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="{root}assets/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="{root}assets/style.css">
</head>
<body class="{kind}">
<a class="saltar" href="#contenido">Saltar al contenido</a>
<header class="barra">
  <button id="menu" aria-label="Abrir el menú" aria-expanded="false" aria-controls="nav">☰</button>
  <a class="marca" href="{home}"><span class="logo">福</span> foo</a>
  <span class="lema">shell para Wayland</span>
  <a class="gh" href="{repo}">GitHub ↗</a>
</header>
<div class="cuerpo">
<nav id="nav" aria-label="Navegación">
{nav}
</nav>
<main id="contenido">
<article>
{article}
</article>
{pager}
<footer class="pie">
  <p>foo es software libre (licencia MIT). Esta página se genera desde el
  <a href="{repo}">repositorio</a>; si algo no coincide con lo que hace el programa, manda el código.
  <a href="{repo}/blob/main/{src}">Editar esta página</a>.</p>
</footer>
</main>
{toc}
</div>
<script src="{root}assets/site.js" defer></script>
</body>
</html>
"""


def write(page, pages):
    root = rel_url(page.url, "x")[:-1]  # «» o «../»
    root = "" if root in ("", ".") else root
    if root and not root.endswith("/"):
        root += "/"
    toc = toc_html(page)
    article = page.body
    if page.kind == "doc":
        article = f'<p class="migas">Referencia · <a href="{repo_rel(page)}">ver el archivo en GitHub</a></p>' + article
    html_text = TEMPLATE.format(
        title=html.escape(f"{page.title} · {SITE_NAME}" if page.url != "index.html" else f"{SITE_NAME}: shell para Wayland"),
        description=html.escape(page.summary or "Instructivo y documentación de foo, una shell para escritorios Wayland."),
        root=root,
        home=rel_url(page.url, "index.html"),
        repo=REPO_URL,
        nav=nav_html(pages, page),
        article=article,
        pager=pager_html(pages, page),
        toc=toc,
        src=page.src,
        kind=page.kind,
    )
    target = OUT / page.url
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(html_text, encoding="utf-8")


def repo_rel(page):
    return f"{REPO_URL}/blob/main/{page.src}"


def synthetic(pages):
    """Los índices de la referencia y de las decisiones, y la página de error."""
    docs = [p for p in pages if p.kind == "doc"]
    adrs = [p for p in pages if p.kind == "adr"]
    out = []

    rows = "".join(
        f'<li><a href="{rel_url("docs/index.html", p.url)}">{html.escape(p.title)}</a><span>{html.escape(p.summary)}</span></li>'
        for p in docs
    )
    out.append(("docs/index.html", "Referencia", "referencia", f"<h1>Referencia</h1><p>Lo que está en la carpeta <code>docs/</code> del repositorio, página por página. Para empezar, el <a href=\"../index.html\">instructivo</a>.</p><ul class=\"lista\">{rows}</ul>"))

    def adr_meta(p):
        estado = re.search(r"^-\s*Estado:\s*(.+)$", p.text, re.M)
        fecha = re.search(r"^-\s*Fecha:\s*(.+)$", p.text, re.M)
        return (estado.group(1).strip() if estado else ""), (fecha.group(1).strip() if fecha else "")

    rows = ""
    for p in adrs:
        estado, fecha = adr_meta(p)
        rows += (
            f'<li><a href="{rel_url("adr/index.html", p.url)}">{html.escape(p.title)}</a>'
            f'<span>{html.escape(estado)}{" · " if estado and fecha else ""}{html.escape(fecha)}</span></li>'
        )
    out.append(("adr/index.html", "Decisiones de arquitectura", "adr", f"<h1>Decisiones de arquitectura</h1><p>Cada decisión importante de foo tiene un ADR: el contexto, qué se decidió, qué consecuencias tiene y cómo se probó (incluido lo que <strong>no</strong> se probó).</p><ul class=\"lista\">{rows}</ul>"))
    out.append(("404.html", "Página no encontrada", "doc", "<h1>No encontré esa página</h1><p>Probá desde el <a href=\"/foo/index.html\">inicio</a>.</p>"))
    return out


def main():
    check = "--check" in sys.argv
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir()
    shutil.copytree(ROOT / "site/assets", OUT / "assets")
    (OUT / ".nojekyll").write_text("")
    # El instalador de una línea: https://0x0ar.github.io/foo/install.sh (es install/get.sh, sin cambios).
    shutil.copyfile(ROOT / "install/get.sh", OUT / "install.sh")

    pages = collect()
    by_src, warnings = render(pages)

    # Las páginas sintéticas se tratan como páginas más (con su navegación).
    extra = []
    for url, title, kind, body in synthetic(pages):
        pg = Page.__new__(Page)
        pg.src, pg.url, pg.kind, pg.meta = "site/build.py", url, "doc" if kind != "adr" else "adr", {}
        pg.title, pg.summary, pg.body, pg.toc, pg.text = title, "", body, [], body
        extra.append(pg)
    for p in pages + extra:
        write(p, pages)

    print(f"{len(pages) + len(extra)} páginas en {OUT.relative_to(ROOT)}/")
    for w in warnings:
        print("AVISO:", w)
    if check and warnings:
        sys.exit(1)


if __name__ == "__main__":
    main()
