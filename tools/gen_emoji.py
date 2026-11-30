#!/usr/bin/env python3
"""Genera crates/foo-apps/data/emoji.tsv, la tabla de emojis del lanzador.

Une `emoji-test.txt` de Unicode (qué emojis hay, en qué orden y en qué grupo) con las anotaciones
de CLDR en español e inglés (nombres y palabras clave para buscarlos). Solo usa la biblioteca
estándar de Python 3. Hace falta red.

    python3 tools/gen_emoji.py

Se saltean las variantes de tono de piel (`1F3FB`–`1F3FF`) y los componentes: si no, buscar
"pulgar" daría cinco resultados por cada uno.

Los datos son de Unicode, Inc., bajo la licencia de Unicode (https://www.unicode.org/license.txt);
el aviso va en el encabezado del archivo que se genera.
"""

import re
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

EMOJI_TEST = "https://unicode.org/Public/emoji/latest/emoji-test.txt"
CLDR = "https://raw.githubusercontent.com/unicode-org/cldr/main/common"
FILES = {
    ("es", "main"): f"{CLDR}/annotations/es.xml",
    ("es", "derived"): f"{CLDR}/annotationsDerived/es.xml",
    ("en", "main"): f"{CLDR}/annotations/en.xml",
    ("en", "derived"): f"{CLDR}/annotationsDerived/en.xml",
}
OUT = Path(__file__).resolve().parent.parent / "crates/foo-apps/data/emoji.tsv"
SKIN_TONES = {chr(c) for c in range(0x1F3FB, 0x1F400)}


def fetch(url: str) -> str:
    with urllib.request.urlopen(url, timeout=60) as response:
        return response.read().decode("utf-8")


def key(emoji: str) -> str:
    """Sin el selector de variación (FE0F): CLDR y emoji-test no coinciden en ponerlo."""
    return emoji.replace("️", "")


def annotations(xml_text: str):
    """(nombres, palabras clave) por emoji de un archivo de anotaciones de CLDR."""
    names, keywords = {}, {}
    for node in ET.fromstring(xml_text).iter("annotation"):
        cp, text = key(node.get("cp", "")), (node.text or "").strip()
        if not cp or not text:
            continue
        if node.get("type") == "tts":
            names[cp] = text
        else:
            keywords[cp] = [k.strip() for k in text.split("|") if k.strip()]
    return names, keywords


def main() -> int:
    test = fetch(EMOJI_TEST)
    version = re.search(r"# Version: (\S+)", test)
    date = re.search(r"# Date: (.+)", test)

    names = {"es": {}, "en": {}}
    keywords = {"es": {}, "en": {}}
    for (lang, kind), url in FILES.items():
        n, k = annotations(fetch(url))
        # Lo derivado completa a lo principal; no lo pisa.
        for cp, value in n.items():
            names[lang].setdefault(cp, value)
        for cp, value in k.items():
            keywords[lang].setdefault(cp, value)

    rows, group = [], ""
    for line in test.splitlines():
        if line.startswith("# group:"):
            group = line.split(":", 1)[1].strip()
            continue
        match = re.match(r"^([0-9A-F ]+?)\s*;\s*(\S+)\s*#\s*(\S+)\s+E[\d.]+\s+(.*)$", line)
        if not match or match.group(2) != "fully-qualified":
            continue
        emoji = "".join(chr(int(cp, 16)) for cp in match.group(1).split())
        if any(c in SKIN_TONES for c in emoji):
            continue
        cp = key(emoji)
        name_en = names["en"].get(cp) or match.group(4).strip()
        name_es = names["es"].get(cp) or name_en
        words = []
        for word in keywords["es"].get(cp, []) + keywords["en"].get(cp, []):
            if word.lower() not in (w.lower() for w in words):
                words.append(word)
        # Un nombre con un hueco sin resolver ("{0}") no sirve.
        if "{" in name_es or "{" in name_en or "\t" in name_es + name_en + "".join(words):
            continue
        rows.append((emoji, group, name_es, name_en, "|".join(words)))

    header = [
        "# Emojis del lanzador de foo. ARCHIVO GENERADO por tools/gen_emoji.py: no se edita a mano.",
        f"# Fuentes: emoji-test.txt de Unicode {version.group(1) if version else '?'} ({date.group(1).strip() if date else '?'})",
        "# y anotaciones de CLDR (es y en). Sin variantes de tono de piel.",
        "# Columnas: emoji, grupo, nombre en español, nombre en inglés, palabras clave (separadas por |).",
        "#",
        "# Copyright © Unicode, Inc. Se distribuye bajo la licencia de Unicode, v3:",
        "# https://www.unicode.org/license.txt",
        "# Permission is hereby granted, free of charge, to any person obtaining a copy of data files and",
        "# any associated documentation (the \"Data Files\") to deal in the Data Files without restriction,",
        "# including the rights to use, copy, modify, merge, publish, distribute, and/or sell copies, provided",
        "# that the above copyright notice and this permission notice appear in all copies. THE DATA FILES",
        "# ARE PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND.",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(header) + "\n" + "\n".join("\t".join(r) for r in rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} emojis -> {OUT} ({OUT.stat().st_size // 1024} KB)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
