// Un color suelto que pisa al del tema: una muestra y un campo `#rrggbb`. Vacío: el del tema.
import QtQuick
import "../../"

SettingRow {
    id: root

    required property var writer
    required property string key        // theme.accent...
    // El color que se ve ahora (el del tema, o el que pisa).
    property string shownColor: "#000000"

    readonly property string value: String(writer.read(key, ""))

    function commit() {
        const text = input.text.trim();
        if (text !== value) writer.set(key, text);
    }

    Row {
        spacing: 8
        Rectangle {
            width: 28
            height: 28
            radius: Style.r(14)
            color: root.shownColor
            border.width: 1
            border.color: root.palette_.dim
        }
        Rectangle {
            width: 110
            height: 30
            radius: Style.r(8)
            color: root.palette_.surface
            border.width: input.activeFocus ? 1 : 0
            border.color: root.palette_.accent
            TextInput {
                id: input
                anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                verticalAlignment: TextInput.AlignVCenter
                text: root.value
                maximumLength: 7
                selectByMouse: true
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
                text: Tr.t("settings-color-from-theme")
                color: root.palette_.dim
                font { family: Fonts.family; pixelSize: 12 }
            }
        }
        ActionButton {
            visible: root.value !== ""
            palette_: root.palette_
            label: Tr.t("settings-color-remove")
            onClicked: root.writer.set(root.key, "")
        }
    }
}
