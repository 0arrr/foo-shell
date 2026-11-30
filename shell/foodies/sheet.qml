// Hoja de pruebas de los foodies: todas las especies en todos los estados, sin food ni niri.
// La usa tools/foodie-capture.sh (capturas y videos con qml6 en modo offscreen); también se puede
// abrir a mano: `qml6 shell/foodies/sheet.qml`.
//
// Variables de entorno (las lee el script):
//   FOODIE_OUT     carpeta donde guardar las imágenes (si falta, solo se muestra)
//   FOODIE_MODE    "sheet" (una imagen con todo) o "frames" (cuadros para un video)
//   FOODIE_STATE   en "frames": el estado de todos, o "cycle" para recorrer los 13
//   FOODIE_FRAMES  en "frames": cuántos cuadros (12 por segundo)
import QtQuick
import "FoodieDraw.js" as Draw

Rectangle {
    id: root

    readonly property string outDir: Qt.application.arguments.length > 0 ? env("FOODIE_OUT") : ""
    readonly property string mode: env("FOODIE_MODE") || "sheet"
    readonly property string onlyState: env("FOODIE_STATE") || "cycle"
    readonly property int frameCount: parseInt(env("FOODIE_FRAMES") || "72")
    property real time: 1.3
    property int frame: 0

    readonly property var states: mode === "frames" ? Draw.STATES : Draw.STATES
    readonly property int cell: 96

    function env(name) {
        // Las variables llegan como argumentos `--name=value` (Qt.application no expone el entorno).
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++) {
            const prefix = "--" + name + "=";
            if (args[i].indexOf(prefix) === 0) return args[i].slice(prefix.length);
        }
        return "";
    }

    function stateFor(frame) {
        if (onlyState !== "cycle") return onlyState;
        return Draw.ORDER[Math.floor(frame / 24) % Draw.ORDER.length];
    }

    width: mode === "frames" ? 8 * 112 + 32 : 8 * 112 + 160
    height: mode === "frames" ? 220 : states.length * 132 + 60
    color: "#14101C"

    // Una fila por estado, una columna por especie.
    Column {
        visible: root.mode === "sheet"
        x: 16; y: 16
        spacing: 4
        Row {
            spacing: 0
            Item { width: 140; height: 24 }
            Repeater {
                model: Draw.SPECIES
                Text {
                    width: 112; height: 24
                    horizontalAlignment: Text.AlignHCenter
                    text: modelData   // i18n: no (id de especie en la hoja de pruebas)
                    color: "#CAC4D0"; font.pixelSize: 13
                }
            }
        }
        Repeater {
            model: root.states
            Row {
                required property string modelData
                required property int index
                spacing: 0
                Text {
                    width: 140; height: 128
                    verticalAlignment: Text.AlignVCenter
                    text: modelData   // i18n: no (id de estado en la hoja de pruebas)
                    color: "#E6E0E9"; font.pixelSize: 14
                }
                Repeater {
                    model: Draw.SPECIES
                    Item {
                        required property string modelData
                        required property int index
                        width: 112; height: 128
                        Foodie {
                            anchors.centerIn: parent
                            width: root.cell
                            species: modelData
                            foodieState: parent.parent.modelData
                            time: root.time + index * 0.4
                            seed: index
                            running: false
                        }
                    }
                }
            }
        }
    }

    // Una fila con todas las especies haciendo lo mismo, para armar un video cuadro por cuadro.
    Column {
        visible: root.mode === "frames"
        x: 16; y: 12
        spacing: 6
        Text {
            text: root.stateFor(root.frame)   // i18n: no (id de estado en la hoja de pruebas)
            color: "#CAC4D0"; font.pixelSize: 14
        }
        Row {
            Repeater {
                model: Draw.SPECIES
                Foodie {
                    required property string modelData
                    required property int index
                    width: 112
                    species: modelData
                    foodieState: root.stateFor(root.frame)
                    time: root.frame / 12 + index * 0.4
                    seed: index
                    running: false
                }
            }
        }
    }

    // Graba: espera que se dibuje y guarda la imagen (o el cuadro siguiente).
    Timer {
        id: shot
        interval: 120
        running: root.outDir !== ""
        onTriggered: {
            const name = root.mode === "frames"
                ? root.outDir + "/frame-" + String(root.frame).padStart(4, "0") + ".png"
                : root.outDir + "/foodies-sheet.png";
            root.grabToImage(result => {
                result.saveToFile(name);
                if (root.mode === "frames" && root.frame + 1 < root.frameCount) {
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
