// Ajustes de la barra: estilo, posición, tamaño y el orden de los módulos.
import QtQuick
import "../controls"
import ".."
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool notch: writer.read("bar.style", "modular") === "notch"

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-bar-section-shape") }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "bar.style"
        title: Tr.t("settings-bar-style")
        hint: Tr.t("settings-bar-style-hint")
        options: [
            { value: "modular", label: Tr.t("settings-bar-style-modular") }, { value: "solid", label: Tr.t("settings-bar-style-solid") },
            { value: "notch", label: Tr.t("settings-bar-style-notch") }, { value: "fill", label: Tr.t("settings-bar-style-fill") }
        ]
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "bar.position"
        title: Tr.t("settings-bar-position")
        options: [
            { value: "bottom", label: Tr.t("settings-bar-position-bottom") }, { value: "top", label: Tr.t("settings-bar-position-top") },
            { value: "left", label: Tr.t("settings-bar-position-left") }, { value: "right", label: Tr.t("settings-bar-position-right") }
        ]
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "bar.height"
        title: Tr.t("settings-bar-height"); hint: Tr.t("settings-bar-height-hint")
        from: 24; to: 80; unitId: "pixels"; fallback: 40
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "bar.width"
        title: Tr.t("settings-bar-width"); hint: Tr.t("settings-bar-width-hint")
        from: 10; to: 100; unitId: "percent"; fallback: 34
        dimmed: !root.notch
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-bar-section-modules") }
    Text {
        width: parent.width
        wrapMode: Text.WordWrap
        bottomPadding: 10
        text: Tr.t("settings-bar-layout-help")
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }
    LayoutEditor { writer: root.writer; palette_: root.palette_ }
    Item {
        width: parent.width
        height: 44
        ActionButton {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            palette_: root.palette_
            label: Tr.t("settings-bar-layout-reset")
            onClicked: root.writer.run(["bar", "reset"])
        }
    }
}
