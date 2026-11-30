#!/usr/bin/env bash
# Revisa las skills y los subagentes de foo:
#  - cada agents/skills/<nombre>/SKILL.md tiene un encabezado con solo `name` (igual a la carpeta)
#    y `description`;
#  - el orquestador nombra a todas las demás skills y a todos los subagentes;
#  - cada skill y cada subagente tiene su enlace en .claude/ para Claude Code;
#  - los subagentes tienen `name` (igual al archivo), `description` y `tools`.
# Sale con 1 si algo está mal y lo lista.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
skills="$root/agents/skills"
subagents="$root/agents/subagents"
orchestrator="$skills/foo-orchestrator/SKILL.md"
errors=0

fail() { echo "mal: $*"; errors=$((errors + 1)); }

# Las líneas del encabezado (entre los dos primeros ---), sin los delimitadores.
frontmatter() {
    awk 'NR == 1 && $0 != "---" { exit 1 } NR == 1 { next } $0 == "---" { exit } { print }' "$1"
}

# Las claves de primer nivel del encabezado.
keys() { frontmatter "$1" | grep -oE '^[a-z_-]+:' | tr -d ':' | sort | tr '\n' ' '; }

value() { frontmatter "$1" | sed -nE "s/^$2:[[:space:]]*//p" | head -n1; }

[[ -f "$orchestrator" ]] || fail "falta el orquestador: $orchestrator"

for dir in "$skills"/*/; do
    name="$(basename "$dir")"
    file="$dir/SKILL.md"
    if [[ ! -f "$file" ]]; then
        fail "$name: no tiene SKILL.md"
        continue
    fi
    if ! frontmatter "$file" >/dev/null; then
        fail "$name: SKILL.md no empieza con un encabezado ---"
        continue
    fi
    [[ "$name" =~ ^[a-z0-9]+(-[a-z0-9]+)*$ ]] || fail "$name: el nombre solo puede tener minúsculas, números y -"
    [[ "$name" == foo* ]] || fail "$name: el nombre tiene que empezar con foo (o foodie)"
    [[ "$(keys "$file")" == "description name " ]] || fail "$name: el encabezado tiene que tener solo name y description (tiene: $(keys "$file"))"
    [[ "$(value "$file" name)" == "$name" ]] || fail "$name: name no coincide con la carpeta"
    [[ -n "$(value "$file" description)" ]] || fail "$name: description vacía"
    if [[ "$name" != foo-orchestrator && -f "$orchestrator" ]]; then
        grep -q "\`$name\`" "$orchestrator" || fail "$name: el orquestador no la nombra (sumala a su tabla)"
    fi
    link="$root/.claude/skills/$name"
    [[ -L "$link" && "$(readlink -f "$link")" == "$(readlink -f "$dir")" ]] || fail "$name: falta el enlace .claude/skills/$name"
done

for file in "$subagents"/*.md; do
    [[ -e "$file" ]] || continue
    name="$(basename "$file" .md)"
    if ! frontmatter "$file" >/dev/null; then
        fail "subagente $name: no empieza con un encabezado ---"
        continue
    fi
    [[ "$(value "$file" name)" == "$name" ]] || fail "subagente $name: name no coincide con el archivo"
    [[ -n "$(value "$file" description)" ]] || fail "subagente $name: description vacía"
    [[ -n "$(value "$file" tools)" ]] || fail "subagente $name: falta tools"
    [[ -f "$orchestrator" ]] && { grep -q "\`$name\`" "$orchestrator" || fail "subagente $name: el orquestador no lo nombra"; }
    link="$root/.claude/agents/$name.md"
    [[ -L "$link" && "$(readlink -f "$link")" == "$(readlink -f "$file")" ]] || fail "subagente $name: falta el enlace .claude/agents/$name.md"
done

# Enlaces que apuntan a algo que ya no existe.
for link in "$root"/.claude/skills/* "$root"/.claude/agents/*; do
    [[ -L "$link" && ! -e "$link" ]] && fail "enlace roto: ${link#"$root"/}"
done

if ((errors)); then
    echo "$errors problema(s)."
    exit 1
fi
echo "bien: $(find "$skills" -mindepth 2 -maxdepth 2 -name SKILL.md | wc -l) skills y $(find "$subagents" -name '*.md' | wc -l) subagentes."
