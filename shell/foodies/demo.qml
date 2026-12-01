// Demo de los foodies como en el artboard «Mascotas de IA»: la barra con los mini-foodies y el panel
// de agentes, el dock y los foodies arriba, con tres agentes de mentira que siguen un guión (y una
// cría cuando Claude Code delega). Usa los componentes de verdad, sin food ni Quickshell.
//
// La graba tools/foodie-capture.sh (`demo` y `demo-shot`); a mano: `qml6 shell/foodies/demo.qml`.
// Argumentos (después de `--`): --FOODIE_OUT=<carpeta> --FOODIE_FRAMES=<n> --FOODIE_LANG=<es|en|en-XA>
//   --FOODIE_AT=<segundo> (una sola captura en ese momento)
import QtQuick
import "FoodieModel.js" as Model
import "../"

Rectangle {
    id: root

    readonly property string outDir: env("FOODIE_OUT")
    readonly property int frameCount: parseInt(env("FOODIE_FRAMES") || "0")
    readonly property real shotAt: parseFloat(env("FOODIE_AT") || "-1")
    property int frame: 0
    // El reloj de la demo, en segundos: cuadro por cuadro si se graba, el de verdad si no.
    property real clock: outDir !== "" ? (shotAt >= 0 ? shotAt : frame / 12) : liveClock
    property real liveClock: 0

    readonly property int step: Math.floor(clock / 3.2)
    readonly property var agents: simulate(step)
    readonly property bool panelOpen: clock >= 9 && clock < 16.5
    readonly property string pinned: clock >= 17 && clock < 21.5 ? "codex" : ""

    readonly property var colors: ({
        base: "#14101C", panel: "#0F0D13", row: "#211F26", surface: "#36343B", text: "#E6E0E9",
        dim: "#CAC4D0", danger: "#F2B8B5", hover: "#2B2930", bubble: "#4F378B", bubbleText: "#EADDFF",
        // Los roles de Material 3 con los que dibujan los componentes (Theme.colors).
        surfaceContainerHighest: "#36343B", surfaceContainerHigh: "#2B2930", onSurface: "#E6E0E9",
        onSurfaceVariant: "#CAC4D0", primaryContainer: "#4F378B", onPrimaryContainer: "#EADDFF"
    })

    function env(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++) {
            const prefix = "--" + name + "=";
            if (args[i].indexOf(prefix) === 0) return args[i].slice(prefix.length);
        }
        return "";
    }

    // El guión: lo que hace cada agente en cada paso de 3,2 s. Los `target` son datos que mandaría el
    // agente (nombres de archivo, comandos), no textos de la interfaz.
    readonly property var plan: ({
        claude: [["thinking"], ["reading", "reading", "Bar.qml"], ["building", "editing", "Bar.qml"],
            ["running", "running", "cargo test"], ["delegating", "delegating", "tests/"], ["done"], ["idle"]],
        codex: [["thinking"], ["running", "running", "cargo build"], ["waiting", "permission", "Bash"],
            ["building", "editing", "main.rs"], ["done"], ["sleeping"]],
        gemini: [["browsing", "browsing", "niri layer-shell"], ["reading", "reading", "wiki.archlinux.org"],
            ["error", "failed", "WebFetch"], ["thinking"], ["idle"]]
    })

    function simulate(step) {
        const t0 = 1700000000000;
        const base = [
            { id: "claude", agent: "claude-code", name: "Claude Code", project: "foo", species: "robot" },
            { id: "codex", agent: "codex", name: "Codex", project: "api", species: "drop" },
            { id: "gemini", agent: "gemini-cli", name: "Gemini CLI", project: "notes", species: "owl" }
        ];
        const out = base.map(a => {
            const p = plan[a.id][step % plan[a.id].length];
            const copy = Object.assign({}, a);
            copy.state = p[0];
            copy.activity = p[1] ? { kind: p[1], target: p[2] } : null;
            copy.parent = null;
            copy.since = t0 + step * 3200 - (a.id === "claude" ? 40000 : 9000);
            return copy;
        });
        const claude = out[0];
        if (claude.state === "delegating")
            out.push({ id: "sub", agent: "claude-code", name: "", project: "foo", species: "cat", state: "reading",
                activity: { kind: "reading", target: "tests/" }, parent: "claude", since: t0 + step * 3200 });
        return out;
    }

    width: 1440
    height: 860
    color: colors.base

    Component.onCompleted: {
        const lang = env("FOODIE_LANG");
        if (lang) Tr.setting = lang;
    }

    // El fondo del diseño: dos manchas de color.
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: "#1A2033" }
            GradientStop { position: 0.55; color: "#14101C" }
            GradientStop { position: 1; color: "#2A2238" }
        }
    }

    // La barra: el notch con la hora, los mini-foodies y el resumen.
    Rectangle {
        id: notch
        anchors.horizontalCenter: parent.horizontalCenter
        y: 0
        height: 40
        width: notchRow.implicitWidth + 36
        radius: 22
        topLeftRadius: 0
        topRightRadius: 0
        color: root.colors.panel
        Row {
            id: notchRow
            anchors.centerIn: parent
            spacing: 18
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: Tr.locale.toString(new Date(2026, 10, 30, 10, 42), "HH:mm")
                color: root.colors.text
                font.pixelSize: 14
                font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)
            }
            FoodiesMini {
                anchors.verticalCenter: parent.verticalCenter
                agents: root.agents
                colors: root.colors
                open: root.panelOpen
                clock: root.clock
            }
        }
    }

    AgentsPanel {
        visible: root.panelOpen
        anchors.horizontalCenter: parent.horizontalCenter
        y: 40
        agents: root.agents
        colors: root.colors
        clock: root.clock
        now: 1700000000000 + root.step * 3200 + (root.clock % 3.2) * 1000
        running: false
    }

    // El dock con aplicaciones de mentira.
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 9
        height: 56
        width: dockRow.implicitWidth + 24
        radius: 28
        color: Qt.rgba(33 / 255, 31 / 255, 38 / 255, 0.92)
        Row {
            id: dockRow
            anchors.centerIn: parent
            spacing: 10
            Repeater {
                model: ["#5C3328", "#1F3A4D", "#24402C", "#0F4C5C", "#4F378B", "#2E2A44"]
                Rectangle { width: 40; height: 40; radius: 12; color: modelData }
            }
        }
    }

    // Los foodies, sobre el dock, contra la esquina.
    FoodieStage {
        anchors.right: parent.right
        anchors.rightMargin: 24
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 74
        agents: root.agents
        colors: root.colors
        clock: root.clock
        pinned: root.pinned
    }

    Timer {
        interval: 83
        repeat: true
        running: root.outDir === ""
        onTriggered: root.liveClock += 0.083
    }

    // Graba cuadro por cuadro (o una sola captura con FOODIE_AT).
    Timer {
        id: shot
        interval: 60
        running: root.outDir !== ""
        onTriggered: {
            const lang = root.env("FOODIE_LANG") || "es";
            const name = root.shotAt >= 0
                ? root.outDir + "/foodies-demo-" + lang + "-" + root.shotAt + "s.png"
                : root.outDir + "/frame-" + String(root.frame).padStart(4, "0") + ".png";
            root.grabToImage(result => {
                result.saveToFile(name);
                if (root.shotAt < 0 && root.frame + 1 < root.frameCount) {
                    root.frame += 1;
                    shot.restart();
                } else {
                    console.log("FOODIE_DONE " + name);
                    Qt.quit();
                }
            });
        }
    }
}
