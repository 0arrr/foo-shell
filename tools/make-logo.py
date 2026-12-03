#!/usr/bin/env python3
"""Genera el logo de foo (la palabra «foo» y la manito) como SVG, desde los mismos píxeles que el
instalador (`tui-foo.sh` de cachyos-min-install). Salida: branding/*.svg y site/assets/*.svg.

    python3 tools/make-logo.py
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Los datos son los del instalador: no se retocan acá sin retocarlos allá.
TEXT = [
    "     ██████                        ",
    "     ██                            ",
    "  ██████      ██████      ██████   ",
    "    ██      ██      ██  ██      ██ ",
    "   ██      ██      ██  ██      ██  ",
    "   ██      ██      ██  ██      ██  ",
    "  ██        ██████      ██████     ",
]
HAND = [
    "......KK.......", ".....KWWK......", ".....KWWK..KK..", "....KWWKS.KWWK.",
    "....KWWKS.KWWKS", "....KWWKKKKWWKS", "...KWWWKWWKWWK.", "...KWWWKWWKWWKS",
    "...KWWWKKKKWWKS", "..KWWWKWWWWWWK.", "..KWWWWKKWWWKS.", "..KWWWWWWWWWKS.",
    ".KWWWWWWWWWKS..", ".KWWWWWWWWKS...", "..KKWWWWWKKS...", "....KKKKKS.....",
]
TEXT_FROM, TEXT_TO = "#7aa2f7", "#bb9af7"      # azul → violeta (Tokyo Night)
HAND_FROM, HAND_TO = "#ff9e64", "#f7768e"      # naranja → rosa
OUTLINE, SHADOW = "#1b0e12", "#5a3040"
BG = "#1a1b26"


def hand_group(x, y, px):
    """La manito: relleno con degradado vertical, contorno K y sombra S."""
    rects = []
    for r, row in enumerate(HAND):
        for c, ch in enumerate(row):
            fill = {"K": OUTLINE, "S": SHADOW, "W": "url(#hand)"}.get(ch)
            if fill:
                rects.append(f'<rect x="{x + c * px}" y="{y + r * px}" width="{px}" height="{px}" fill="{fill}"/>')
    return f'<g shape-rendering="crispEdges">{"".join(rects)}</g>'


def text_group(x, y, px):
    """«foo»: cada █ del instalador son dos columnas, acá un rectángulo de 2px de ancho."""
    runs = []
    for r, row in enumerate(TEXT):
        c = 0
        while c < len(row):
            if row[c] == "█":
                s = c
                while c < len(row) and row[c] == "█":
                    c += 1
                runs.append(f'<rect x="{x + s * px}" y="{y + r * px * 2}" width="{(c - s) * px}" height="{px * 2}"/>')
            else:
                c += 1
    return f'<g fill="url(#text)" shape-rendering="crispEdges">{"".join(runs)}</g>'


def defs(text_h, hand_h, hand_y, text_w, x0=0):
    return (
        f'<defs><linearGradient id="text" gradientUnits="userSpaceOnUse" x1="{x0}" y1="0" x2="{x0 + text_w}" y2="0">'
        f'<stop offset="0" stop-color="{TEXT_FROM}"/><stop offset="1" stop-color="{TEXT_TO}"/></linearGradient>'
        f'<linearGradient id="hand" gradientUnits="userSpaceOnUse" x1="0" y1="{hand_y}" x2="0" y2="{hand_y + hand_h}">'
        f'<stop offset="0" stop-color="{HAND_FROM}"/><stop offset="1" stop-color="{HAND_TO}"/></linearGradient></defs>'
    )


def svg(w, h, body, extra="", bg=None):
    back = f'<rect width="{w}" height="{h}" rx="{extra}" fill="{bg}"/>' if bg else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="foo">{body[0]}{back}{body[1]}</svg>\n'


def mark():
    """Solo la manito, cuadrada, con fondo: favicon e ícono."""
    px, n = 4, 16
    side = px * n + 2 * px * 4
    hy = px * 4
    d = defs(0, px * n, hy, 1)
    return svg(side, side, (d, hand_group(px * 4, hy, px)), extra=side // 5, bg=BG)


def wordmark(bg=None, pad=0):
    """«foo» + la manito al lado, para el encabezado (sin fondo) y el README (con fondo y margen)."""
    px = 6
    tw, th = len(TEXT[0]) * px, len(TEXT) * px * 2
    hand_px = px * 2
    hw, hh = len(HAND[0]) * hand_px, len(HAND) * hand_px
    gap = px * 4
    w, h = tw + gap + hw, max(th, hh)
    ty, hy = (h - th) // 2 + pad, (h - hh) // 2 + pad
    d = defs(th, hh, hy, tw, pad)
    body = text_group(pad, ty, px) + hand_group(pad + tw + gap, hy, hand_px)
    return svg(w + 2 * pad, h + 2 * pad, (d, body), extra=pad // 2, bg=bg)


def pixels():
    """El fondo de cuadraditos de la portada: más densos hacia los costados y abajo, siempre el mismo (semilla fija)."""
    import random
    rnd = random.Random(7)
    cols, rows, cell = 64, 40, 24
    rects = []
    for r in range(rows):
        for c in range(cols):
            edge = abs(c - cols / 2) / (cols / 2)           # 0 al medio, 1 en los costados
            low = r / rows                                   # 0 arriba, 1 abajo
            p = 0.02 + 0.55 * edge ** 2.2 + 0.25 * max(0.0, low - 0.55) ** 1.4
            if rnd.random() < p:
                col = rnd.choice([TEXT_FROM, TEXT_FROM, TEXT_TO, "#3b4261"])
                op = round(0.14 + 0.5 * rnd.random(), 2)
                rects.append(f'<rect x="{c * cell + 6}" y="{r * cell + 6}" width="12" height="12" fill="{col}" fill-opacity="{op}"/>')
    w, h = cols * cell, rows * cell
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" preserveAspectRatio="xMidYMin slice" '
            f'aria-hidden="true" shape-rendering="crispEdges">{"".join(rects)}</svg>\n')


def main():
    out = {
        "site/assets/pixels.svg": pixels(),
        "branding/foo-mark.svg": mark(),
        "branding/foo-logo.svg": wordmark(),
        "branding/foo-banner.svg": wordmark(bg=BG, pad=60),
        "site/assets/favicon.svg": mark(),
        "site/assets/logo.svg": wordmark(),
    }
    for rel, text in out.items():
        (ROOT / rel).write_text(text, encoding="utf-8")
        print("escrito", rel)


if __name__ == "__main__":
    main()
