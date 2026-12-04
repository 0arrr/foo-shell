#!/usr/bin/env bash
# Capturas de la barra del diseño en cada estado del artboard «Topbar» (shell/bar/topbar-sheet.qml) con
# qml6 offscreen: no necesita niri, food ni la sesión, y nunca ejecuta una acción.
#
#   tools/topbar-sheet.sh <carpeta> [es|en|en-XA]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/topbar-sheet.sh <carpeta> [idioma]}"
lang="${2:-es}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

shot() { # shot <nombre> <panel> <isla: yes|no> <estilo> [--TOPBAR_STYLES=… --TOPBAR_MODULES=… --TOPBAR_NOTCH=no --TOPBAR_HEIGHT=N]
    local name="$1" panel="$2" island="$3" style="$4"
    shift 4
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/bar/topbar-sheet.qml" -- "--STYLE=${FOO_STYLE:-material}" \
        "--TOPBAR_OUT=$out/$name.png" "--TOPBAR_PANEL=$panel" "--TOPBAR_ISLAND=$island" "--TOPBAR_STYLE=$style" \
        "--TOPBAR_LANG=$lang" "$@" 2>&1 | grep -E 'TOPBAR_DONE|ACT|rror|arning' || true
}
shot topbar-split "" no modular
shot topbar-split-solid "" no solid
shot topbar-hover hover no modular
shot topbar-cal cal no modular
shot topbar-media media no modular
shot topbar-wifi wifi no modular
shot topbar-bt bt no modular
shot topbar-vol vol no modular
shot topbar-sys sys no modular
shot topbar-island "" yes modular
shot topbar-island-cal cal yes modular
# Los ajustes de la página Barra (bar.styles, bar.modules, bar.notch, bar.height).
shot topbar-styles-alt "" no modular '--TOPBAR_STYLES={"workspaces":"numbers","clock":"stacked","media":"compact","sysmon":"bars","network":"icon","volume":"text"}'
shot topbar-styles-min "" no modular '--TOPBAR_STYLES={"workspaces":"dots","clock":"time","media":"hidden","sysmon":"minimal","network":"text","volume":"icon"}'
shot topbar-island-alt "" yes modular '--TOPBAR_STYLES={"workspaces":"numbers","clock":"stacked","sysmon":"minimal"}'
shot topbar-modules "" no modular '--TOPBAR_MODULES={"left":[["launcher","workspaces"],["clock"]],"center":[["media"]],"right":[["weather","sysmon"],["network","volume"],["power"]]}'
shot topbar-no-notch "" no modular --TOPBAR_NOTCH=no
shot topbar-no-notch-cal cal no modular --TOPBAR_NOTCH=no
shot topbar-height-28 "" no modular --TOPBAR_HEIGHT=28
shot topbar-height-56 "" no modular --TOPBAR_HEIGHT=56
shot topbar-island-56 "" yes modular --TOPBAR_HEIGHT=56
# Los mini-foodies y el panel de agentes (artboard «Mascotas de IA»).
shot topbar-foodies "" no modular --TOPBAR_AGENTS=yes
shot topbar-agents agents no modular --TOPBAR_AGENTS=yes
shot topbar-island-foodies "" yes modular --TOPBAR_AGENTS=yes
# La campana y el centro de notificaciones (artboard «NotifyOSD»).
shot topbar-bell "" no modular --TOPBAR_NOTIF=yes
shot topbar-notif notif no modular --TOPBAR_NOTIF=yes
shot topbar-island-notif notif yes modular --TOPBAR_NOTIF=yes
