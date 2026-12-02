#!/usr/bin/env python3
"""Comprueba la configuración de niri de foo sin tocar la de la máquina.

1. Ninguna tecla repetida entre compositors/niri/foo-*.kdl.
2. `niri validate` de los archivos solos (incluidos desde un config.kdl vacío).
3. Lo que deja `fooos setup` sobre la config por defecto de niri: se sacan de ese config.kdl los
   atajos cuyas teclas redefine foo-binds.kdl y se agregan los `include` al final. Tiene que validar.

Uso: tools/check-niri.py [config.kdl de partida]   (por defecto /usr/share/doc/niri/default-config.kdl)
Sale con 1 si algo falla.
"""
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NIRI = os.path.join(ROOT, "compositors", "niri")
FILES = ["foo-layout.kdl", "foo-rules.kdl", "foo-binds.kdl"]
BIND = re.compile(r'^\s*([A-Za-z0-9_+]+)(\s+[a-z-]+=("[^"]*"|\S+))*\s*\{')


def keys_of(text):
    """Las teclas de los bloques `binds { … }` (normalizadas: orden de modificadores sin importar)."""
    keys, depth, inside = [], 0, False
    for n, line in enumerate(text.splitlines(), 1):
        code = line.split("//", 1)[0]
        if not inside and re.match(r"^\s*binds\s*\{", code):
            inside, depth = True, 1
            continue
        if inside:
            if depth == 1:
                m = BIND.match(code)
                if m:
                    keys.append((normalize(m.group(1)), n))
            depth += code.count("{") - code.count("}")
            if depth <= 0:
                inside = False
    return keys


def normalize(key):
    parts = key.split("+")
    mods = sorted(p.lower() for p in parts[:-1])
    return "+".join(mods + [parts[-1].lower()])


def validate(config):
    r = subprocess.run(["niri", "validate", "-c", config], capture_output=True, text=True)
    return r.returncode == 0, (r.stdout + r.stderr).strip()


def strip_binds(text, keys):
    """Lo que hace `fooos setup`: comenta en config.kdl los atajos (de una línea) con esas teclas."""
    out, removed, depth, inside = [], [], 0, False
    for line in text.splitlines():
        code = line.split("//", 1)[0]
        if not inside and re.match(r"^\s*binds\s*\{", code):
            inside, depth = True, 1
            out.append(line)
            continue
        if inside:
            m = BIND.match(code) if depth == 1 else None
            if m and normalize(m.group(1)) in keys:
                if code.count("{") != code.count("}"):
                    raise SystemExit(f"atajo de varias líneas, no se sabe sacar: {line.strip()}")
                out.append("// foo: " + line.strip())
                removed.append(m.group(1))
                continue
            depth += code.count("{") - code.count("}")
            if depth <= 0:
                inside = False
        out.append(line)
    return "\n".join(out) + "\n", removed


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else "/usr/share/doc/niri/default-config.kdl"
    ok = True

    seen = {}
    for f in FILES:
        for key, line in keys_of(open(os.path.join(NIRI, f)).read()):
            if key in seen:
                print(f"mal: {key} repetida ({seen[key]} y {f}:{line})")
                ok = False
            seen[key] = f"{f}:{line}"
    print(f"{'bien' if ok else 'mal'}: {len(seen)} teclas, sin repetir" if ok else "")

    with tempfile.TemporaryDirectory(prefix="foo-niri-") as tmp:
        includes = "".join(f'include "{os.path.join(NIRI, f)}"\n' for f in FILES)
        alone = os.path.join(tmp, "alone.kdl")
        open(alone, "w").write(includes)
        good, msg = validate(alone)
        print(f"{'bien' if good else 'mal'}: niri validate de los archivos solos" + ("" if good else f"\n{msg}"))
        ok &= good

        # La config de sistema (/etc/niri/config.kdl, ADR 0022), con las rutas del repo.
        system = open(os.path.join(NIRI, "system-config.kdl")).read().replace("/usr/share/foo/compositors/niri", NIRI)
        sysconf = os.path.join(tmp, "system.kdl")
        open(sysconf, "w").write(system)
        good, msg = validate(sysconf)
        print(f"{'bien' if good else 'mal'}: niri validate de la config de sistema" + ("" if good else f"\n{msg}"))
        ok &= good

        # La imagen de Arch de la CI no trae /usr/share/doc (NoExtract): sin la config de ejemplo de
        # niri esta prueba se saltea, avisando.
        if not os.path.exists(base):
            print(f"salteado: no está {base} (la config de ejemplo de niri)")
            return 0 if ok else 1
        stripped, removed = strip_binds(open(base).read(), set(seen))
        merged = os.path.join(tmp, "config.kdl")
        open(merged, "w").write(stripped + "\n// foo\n" + includes)
        good, msg = validate(merged)
        print(f"{'bien' if good else 'mal'}: {base} + foo ({len(removed)} atajos sacados)" + ("" if good else f"\n{msg}"))
        ok &= good
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
