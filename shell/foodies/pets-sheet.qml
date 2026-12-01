// Hoja de pruebas de los foodies armada como el artboard «Mascotas de IA — m3-pets» (1440 × 860), con
// los componentes de verdad (FoodiesMini, AgentsPanel, FoodieStage, Foodie) y los datos de ejemplo del
// artboard (solo acá, para comparar): la isla de la barra con los mini-foodies, el panel de agentes,
// la fila de especies, el dock y los foodies parados encima. Lo que en el artboard es el panel de la
// demo («Simular agentes») no es parte de foo y no está.
// `tools/foodie-capture.sh pets <carpeta> [estado] [panel] [crías]` (qml6 offscreen, sin food ni niri).
//
//   --PETS_OUT=<png>  --PETS_STATE=<estado de Claude Code y de la fila de especies>
//   --PETS_PANEL=true (panel abierto)  --PETS_SUB=true (una cría)  --PETS_T=<segundos>  --PETS_LANG=es
import QtQuick
import "../"
import "FoodieDraw.js" as Draw

Rectangle {
    id: sheet
    width: 1440
    height: 860

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("PETS_OUT")
    readonly property string petState: arg("PETS_STATE") || "building"
    readonly property bool panel: arg("PETS_PANEL") === "true"
    readonly property bool sub: arg("PETS_SUB") === "true"
    readonly property real clock: Number(arg("PETS_T") || "2")
    readonly property real now: 1764500000000
    Component.onCompleted: { const lang = arg("PETS_LANG"); if (lang) Tr.setting = lang; }

    readonly property var theme: Theme {}
    readonly property var c: theme.colors

    // i18n: no (todo lo de abajo son datos y decorado de ejemplo del artboard)
    readonly property var agents: {
        const list = [
            { id: "claude", agent: "claude", name: "Claude Code", project: "m3-shell", species: "robot",
              state: petState, since: now - 140000 },
            { id: "codex", agent: "codex", name: "Codex", project: "api", species: "drop",
              state: "thinking", since: now - 40000 },
            { id: "gemini", agent: "gemini", name: "Gemini CLI", project: "notas", species: "cat",
              state: "waiting", activity: { kind: "permission", target: "Bash" }, since: now - 9000 }
        ];
        if (sub)
            list.push({ id: "sub", agent: "claude", name: "", project: "m3-shell", species: "owl", parent: "claude",
                state: "reading", activity: { kind: "reading", target: "tests/" }, since: now - 3000 });
        return list;
    }
    // El orden de la fila de especies del artboard (gota, michi, búho, fantasmita, robotín, conejo,
    // pulpo, hongo).
    readonly property var gallery: ["drop", "cat", "owl", "ghost", "robot", "bunny", "octopus", "mushroom"]

    color: "#14101C"
    // El fondo del artboard: dos luces.
    Canvas {
        anchors.fill: parent
        onPaint: {
            const ctx = getContext("2d");
            const glow = (px, py, col, stop) => {
                const x = px * width, y = py * height;
                const far = Math.hypot(Math.max(x, width - x), Math.max(y, height - y));
                const g = ctx.createRadialGradient(x, y, 0, x, y, far * stop);
                g.addColorStop(0, col);
                g.addColorStop(1, Qt.rgba(col.r, col.g, col.b, 0));
                ctx.fillStyle = g;
                ctx.fillRect(0, 0, width, height);
            };
            glow(0.20, 0.15, Qt.color("#23304A"), 0.40);
            glow(0.78, 0.70, Qt.color("#3B2F4F"), 0.45);
        }
    }

    // La isla de la barra (la barra de verdad es de shell/bar): reloj y los mini-foodies.
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        height: 40
        width: island.implicitWidth + 36
        radius: 22
        topLeftRadius: 0
        topRightRadius: 0
        color: sheet.c.surfaceContainerLowest
        Row {
            id: island
            x: 18
            anchors.verticalCenter: parent.verticalCenter
            spacing: 18
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: "09:41"
                color: sheet.c.onSurface
                font.pixelSize: 14
                font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)
            }
            FoodiesMini {
                anchors.verticalCenter: parent.verticalCenter
                agents: sheet.agents
                colors: sheet.c
                open: sheet.panel
                running: false
                clock: sheet.clock
            }
        }
    }

    AgentsPanel {
        visible: sheet.panel
        y: 40
        anchors.horizontalCenter: parent.horizontalCenter
        agents: sheet.agents
        colors: sheet.c
        running: false
        clock: sheet.clock
        now: sheet.now
        liveNow: false
    }

    // La fila de especies, todas en el estado elegido.
    Column {
        x: 600
        y: 96
        width: 800
        spacing: 10
        Text {
            text: "Especies (todas haciendo «" + Tr.t("foodie-state-" + sheet.petState) + "»)"   // i18n: no (panel de la demo)
            color: sheet.c.onSurfaceVariant
            font.pixelSize: 13
        }
        Rectangle {
            width: strip.implicitWidth + 20
            height: strip.implicitHeight + 20
            radius: 24
            color: Qt.rgba(33 / 255, 31 / 255, 38 / 255, 0.7)
            Row {
                id: strip
                x: 10; y: 10
                spacing: 6
                Repeater {
                    model: sheet.gallery
                    Column {
                        required property string modelData
                        required property int index
                        width: 92
                        spacing: 2
                        Foodie {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 84
                            height: 96
                            species: parent.modelData
                            foodieState: sheet.petState
                            seed: parent.index
                            phase: parent.index * 0.4
                            running: false
                            clock: sheet.clock
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: Tr.t("foodie-species-" + parent.modelData)
                            color: sheet.c.onSurfaceVariant
                            font.pixelSize: 12
                        }
                    }
                }
            }
        }
    }

    // El dock (el de verdad es de shell/dock): una píldora con seis íconos de muestra.
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height - 74 + 9
        height: 56
        width: dockRow.implicitWidth + 24
        radius: 28
        color: Qt.rgba(33 / 255, 31 / 255, 38 / 255, 0.92)
        Row {
            id: dockRow
            x: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 10
            Repeater {
                model: ["#5C3328", "#1F3A4D", "#24402C", "#0F4C5C", "#4F378B", "#2E2A44"]
                Rectangle { required property string modelData; width: 40; height: 40; radius: 12; color: modelData }
            }
        }
    }

    // Los foodies sobre el dock: a 24 de la derecha y 96 de abajo, como en FoodiesOverlay.
    FoodieStage {
        anchors.right: parent.right
        anchors.rightMargin: 24
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 96
        agents: sheet.agents
        colors: sheet.c
        running: false
        clock: sheet.clock
        pinned: "codex"
        forcedBubbles: sheet.petState === "idle" ? ({}) : ({ claude: true })
    }

    Timer {
        running: sheet.out !== ""
        interval: 400
        onTriggered: sheet.grabToImage(r => {
            r.saveToFile(sheet.out);
            console.log("FOODIE_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
