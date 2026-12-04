// Un texto: se guarda al apretar Enter o al salir del campo.
import QtQuick
import "../../"

SettingRow {
    id: root

    required property var writer
    required property string key
    property string placeholder: ""
    property int fieldWidth: 240
    // Para listas de texto (por ejemplo, carpetas): se escribe separado por comas y se guarda como
    // lista.
    property bool list: false

    readonly property var raw: writer.read(key, list ? [] : "")
    readonly property string value: list ? (raw || []).join(", ") : String(raw)

    // Guarda ya lo escrito (para un botón que lo necesita enseguida).
    function commitNow() { commit(); }

    function commit() {
        const text = input.text.trim();
        if (list) {
            const items = text === "" ? [] : text.split(",").map(s => s.trim()).filter(s => s !== "");
            if (items.join(", ") !== value) writer.set(key, items);
        } else if (text !== value) {
            writer.set(key, text);
        }
    }

    Rectangle {
        width: root.fieldWidth
        height: 30
        radius: Style.r(8)
        color: root.palette_.surface
        border.width: input.activeFocus ? 1 : 0
        border.color: root.palette_.accent

        TextInput {
            id: input
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            selectByMouse: true
            text: root.value
            color: root.palette_.text
            selectionColor: root.palette_.accent
            selectedTextColor: root.palette_.base
            font { family: Fonts.family; pixelSize: 12 }
            onAccepted: { root.commit(); focus = false; }
            onActiveFocusChanged: if (!activeFocus) root.commit()
            Keys.onEscapePressed: { text = root.value; focus = false; }
        }
        Text {
            anchors { fill: parent; leftMargin: 10 }
            verticalAlignment: Text.AlignVCenter
            visible: input.text === "" && !input.activeFocus
            text: root.placeholder
            color: root.palette_.dim
            font { family: Fonts.family; pixelSize: 12 }
        }
    }
}
