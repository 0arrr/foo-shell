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
docs/adr/0038-rebrand-logo-and-site.md.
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
REPO_URL = "https://github.com/oarvyn/foo-shell"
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
        url = f"guide/{slug}.html"   # la portada (index.html) no sale de un .md: ver home()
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


def header_html(current_url, menu=True):
    """La barra de arriba, igual en todas las páginas: la manito, el nombre y los caminos principales."""
    r = lambda u: rel_url(current_url, u)
    def enlace(url, texto, prefijo):
        cls = ' class="actual"' if current_url.startswith(prefijo) else ""
        return f'<a href="{r(url)}"{cls}>{texto}</a>'
    boton = '<button id="menu" aria-label="Abrir el menú" aria-expanded="false" aria-controls="nav">☰</button>' if menu else ""
    return (
        '<header class="barra">'
        f'{boton}<a class="marca" href="{r("index.html")}"><img src="{r("assets/favicon.svg")}" alt="" width="30" height="30"> foo</a>'
        '<nav class="enlaces" aria-label="Principal">'
        f'{enlace("guide/index.html", "Guía", "guide/")}{enlace("docs/index.html", "Referencia", "docs/")}{enlace("adr/index.html", "Decisiones", "adr/")}'
        '</nav>'
        f'<div class="derecha"><a href="{REPO_URL}">GitHub ↗</a><a class="instalar" href="{r("guide/install.html")}">Instalar</a></div>'
        '</header>'
    )


TEMPLATE = """<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="color-scheme" content="dark">
<link rel="icon" href="{root}assets/favicon.svg" type="image/svg+xml">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<link rel="stylesheet" href="{root}assets/style.css">
</head>
<body class="{kind}">
<a class="saltar" href="#contenido">Saltar al contenido</a>
{header}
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
        title=html.escape(f"{page.title} · {SITE_NAME}"),
        description=html.escape(page.summary or "Instructivo y documentación de foo, una shell para escritorios Wayland."),
        root=root,
        repo=REPO_URL,
        header=header_html(page.url),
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

# Capturas de la portada: (archivo del repositorio, nombre en el sitio).
SHOTS = {
    "docs/media/foodies-demo-es-14s.png": "foodies.png",
    "docs/media/settings/settings-bar.png": "settings.png",
    "docs/media/ui-current/launcher-apps.png": "launcher.png",
    "docs/media/dock-lock/sheet-lock-full.png": "lock.png",
}

HOME = """<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>foo: shell para Wayland</title>
<meta name="description" content="foo es una shell para escritorios Wayland: barra, lanzador, notificaciones, calendario, fondos y temas. Pensada para personas y para agentes de IA.">
<meta name="color-scheme" content="dark">
<meta property="og:title" content="foo: shell para Wayland">
<meta property="og:description" content="Una shell para Wayland, hecha para personas y agentes de IA.">
<meta property="og:image" content="{repo_pages}assets/logo.svg">
<link rel="icon" href="assets/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="assets/style.css">
</head>
<body class="portada">
<a class="saltar" href="#contenido">Saltar al contenido</a>
{header}
<div class="fondo-pixeles" aria-hidden="true"></div>
<main id="contenido">

<section class="heroe"><div class="contenedor">
  <a class="pastilla" href="adr/0037-bar-toggle-and-edges.html">Nuevo: la barra se puede apagar y pegar a cualquier borde →</a>
  <img class="logo-grande" src="assets/logo.svg" alt="foo" width="480" height="206">
  <h1>Una shell para Wayland, hecha para personas y para agentes.</h1>
  <p class="sub">Barra, lanzador, notificaciones, calendario, fondos y temas. Todo lo que hace la interfaz lo hace también <code>foo</code> en la terminal, siempre con salida JSON.</p>
  <div class="botones">
    <a class="boton" href="guide/install.html">Instalar foo</a>
    <a class="boton sec" href="guide/index.html">Leer la guía</a>
    <a class="boton sec" href="{repo}">Código en GitHub ↗</a>
  </div>
  <div class="instalador">
<pre><code>curl -fsSL https://oarvyn.github.io/foo-shell/install.sh | sh</code></pre>
    <small>Sobre un Arch o CachyOS que ya tenés. Pregunta antes de instalar; con <code>-- --dry-run</code> solo muestra qué haría.</small>
  </div>
</div></section>

<section class="seccion"><div class="contenedor">
  <p class="manifiesto">Tres capas siempre separadas: la interfaz <strong>solo dibuja</strong>, el núcleo en Rust <strong>hace</strong>, y lo propio de cada compositor vive en su <strong>adaptador</strong>.
  Por eso un script o un agente de IA maneja el escritorio igual que vos, y por eso foo no pisa la configuración de tu compositor.</p>
</div></section>

<section class="seccion"><div class="contenedor">
  <h2>Un escritorio entero, de una</h2>
  <p class="intro">Capturas reales de la shell, no maquetas.</p>
  <div class="muestras">
    <figure class="muestra" style="margin:0"><img src="assets/shots/foodies.png" alt="Los foodies y el panel de agentes" loading="lazy"><div><h3>Foodies</h3><p>Una mascota animada por cada agente de IA: ves quién escribe, piensa o te está esperando.</p></div></figure>
    <figure class="muestra" style="margin:0"><img src="assets/shots/settings.png" alt="La página Barra de los ajustes" loading="lazy"><div><h3>Ajustes</h3><p>Barra modular o sólida, en el borde que quieras, con los módulos que quieras.</p></div></figure>
    <figure class="muestra" style="margin:0"><img src="assets/shots/launcher.png" alt="El lanzador de aplicaciones" loading="lazy"><div><h3>Lanzador</h3><p>Aplicaciones, emoji y paquetes, con instalación por polkit y portapapeles.</p></div></figure>
    <figure class="muestra" style="margin:0"><img src="assets/shots/lock.png" alt="La pantalla de bloqueo" loading="lazy"><div><h3>Bloqueo y sesión</h3><p>Pantalla de bloqueo, notificaciones, dock y capturas, todo con el mismo lenguaje visual.</p></div></figure>
  </div>
</div></section>

<section class="seccion"><div class="contenedor agentes">
  <div>
    <h2>Todo pasa por <code>foo</code></h2>
    <p>Si algo existe en la interfaz, existe como comando. La salida <code>--json</code> es un contrato: se pueden sumar campos, nunca quitarlos o cambiarlos sin una decisión escrita.</p>
    <p><a href="guide/cli-and-agents.html">La terminal y los agentes →</a></p>
  </div>
<pre><code>foo windows --json
foo focus workspace 3
foo config set foodies.corner top-left
foo agent set building --agent claude \\
    --task "Editar main.rs"
foo calendar events --json</code></pre>
</div></section>

<section class="seccion"><div class="contenedor">
  <h2>Instalalo como quieras</h2>
  <p class="intro">Tres caminos, de menos a más riesgo. Los que borran algo piden confirmación y se ensayan con <code>--dry-run</code>.</p>
  <div class="caminos">
    <div class="camino"><span class="etq">No borra nada</span><h3>Ya tengo Arch o CachyOS</h3><p>Instala foo y todo lo que necesita con los paquetes firmados del repositorio <code>[foo]</code>.</p><code>fooos setup</code><a class="boton sec" href="guide/install.html#ya-tengo-arch-o-cachyos-fooos-setup">Ver cómo</a></div>
    <div class="camino"><span class="etq">Borra el pendrive</span><h3>Un pendrive de instalación</h3><p>Baja la ISO oficial, la verifica y la escribe en el pendrive.</p><code>fooos usb</code><a class="boton sec" href="guide/install.html#un-pendrive-de-instalación-fooos-usb">Ver cómo</a></div>
    <div class="camino"><span class="etq">Borra el disco entero</span><h3>El sistema completo</h3><p>Desde el pendrive: particiona, instala Arch o CachyOS y le pone foo.</p><code>fooos install</code><a class="boton sec" href="guide/install.html#el-sistema-completo-fooos-install">Ver cómo</a></div>
  </div>
</div></section>

<section class="seccion"><div class="contenedor">
  <h2>Con las cuentas claras</h2>
  <p class="intro">Cada decisión importante tiene su ADR: el contexto, qué se decidió y cómo se probó, incluido lo que <strong>no</strong> se probó.</p>
  <div class="cifras">
    <div><b>{adrs}</b><span>decisiones escritas</span></div>
    <div><b>{docs}</b><span>páginas de referencia</span></div>
    <div><b>MIT</b><span>licencia</span></div>
  </div>
  <p style="text-align:center;margin-top:1.6rem"><a class="boton sec" href="adr/index.html">Leer las decisiones</a> <a class="boton sec" href="docs/todo.html">Qué falta probar</a></p>
</div></section>

<footer class="pie-portada"><div class="contenedor">
  <img src="assets/favicon.svg" alt="" width="48" height="48">
  <p>foo es software libre (licencia MIT). Esta página se genera desde el <a href="{repo}">repositorio</a>.</p>
  <p>Si algo no coincide con lo que hace el programa, manda el código.</p>
</div></footer>
</main>
<script src="assets/site.js" defer></script>
</body>
</html>
"""


def home(pages):
    """La portada: no tiene barra lateral y no sale de un .md."""
    text = HOME.format(
        header=header_html("index.html", menu=False),
        repo=REPO_URL,
        repo_pages="https://oarvyn.github.io/foo-shell/",
        adrs=len([p for p in pages if p.kind == "adr"]),
        docs=len([p for p in pages if p.kind == "doc"]),
    )
    (OUT / "index.html").write_text(text, encoding="utf-8")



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
    out.append(("docs/index.html", "Referencia", "referencia", f"<h1>Referencia</h1><p>Lo que está en la carpeta <code>docs/</code> del repositorio, página por página. Para empezar, la <a href=\"../guide/index.html\">guía</a>.</p><ul class=\"lista\">{rows}</ul>"))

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
    out.append(("404.html", "Página no encontrada", "doc", "<h1>No encontré esa página</h1><p>Probá desde el <a href=\"/foo/\">inicio</a>.</p>"))
    return out


def main():
    check = "--check" in sys.argv
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir()
    shutil.copytree(ROOT / "site/assets", OUT / "assets")
    (OUT / ".nojekyll").write_text("")
    # El instalador de una línea: https://oarvyn.github.io/foo-shell/install.sh (es install/get.sh, sin cambios).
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
    home(pages)
    (OUT / "assets/shots").mkdir()
    for src, name in SHOTS.items():
        shutil.copyfile(ROOT / src, OUT / "assets/shots" / name)

    print(f"{len(pages) + len(extra) + 1} páginas en {OUT.relative_to(ROOT)}/")
    for w in warnings:
        print("AVISO:", w)
    if check and warnings:
        sys.exit(1)


if __name__ == "__main__":
    main()
