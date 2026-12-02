// Ajustes del fondo de pantalla: lo dibuja foo, y de la imagen pueden salir los colores.
import QtQuick
import Quickshell
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property string image: String(writer.read("wallpaper.image", ""))
    readonly property bool enabled: writer.read("wallpaper.enabled", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-wallpaper-section-wallpaper") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "wallpaper.enabled"; fallback: true
        title: Tr.t("settings-wallpaper-enabled")
        hint: Tr.t("settings-wallpaper-enabled-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "wallpaper.video_on_battery"
        title: Tr.t("settings-wallpaper-video-on-battery")
        hint: Tr.t("settings-wallpaper-video-on-battery-hint")
    }

    // La imagen actual.
    Rectangle {
        width: Math.min(parent.width, 420)
        height: width * 9 / 16
        radius: 12
        color: root.palette_.surface
        clip: true
        Image {
            anchors.fill: parent
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            sourceSize: Qt.size(840, 480)
            source: root.image !== "" ? "file://" + root.image : ""
            opacity: root.enabled ? 1 : 0.4
        }
        Text {
            anchors.centerIn: parent
            visible: root.image === ""
            text: Tr.t("settings-wallpaper-no-image")
            color: root.palette_.dim
            font { family: Fonts.family; pixelSize: 12 }
        }
    }
    Text {
        width: parent.width
        topPadding: 6
        bottomPadding: 8
        text: root.image !== "" ? root.image : ""
        elide: Text.ElideMiddle
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }
    Row {
        spacing: 8
        bottomPadding: 6
        ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-previous"); onClicked: root.writer.run(["wallpaper", "previous"]) }
        ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-next"); onClicked: root.writer.run(["wallpaper", "next"]) }
        ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-random"); onClicked: root.writer.run(["wallpaper", "random"]) }
        ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-pick-button"); primary: true; onClicked: root.writer.foo.openWallpaperPicker() }
    }

    SettingText {
        id: folder
        palette_: root.palette_; writer: root.writer; key: "wallpaper.dir"
        title: Tr.t("settings-wallpaper-dir")
        hint: Tr.t("settings-wallpaper-dir-hint")
        placeholder: Tr.t("settings-wallpaper-dir-placeholder")
        fieldWidth: 300
    }
    Item {
        width: parent.width
        height: 44
        ActionButton {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            palette_: root.palette_
            label: Tr.t("settings-wallpaper-dir-use")
            onClicked: { folder.commitNow(); root.writer.run(["wallpaper", "set", String(root.writer.read("wallpaper.dir", ""))]); }
        }
    }
    SectionTitle { palette_: root.palette_; text: Tr.t("settings-wallpaper-section-auto") }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "wallpaper.interval"
        title: Tr.t("settings-wallpaper-interval")
        hint: Tr.t("settings-wallpaper-interval-hint")
        from: 0; to: 180; step: 5; unitId: "minutes"; fallback: 0
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "wallpaper.order"
        title: Tr.t("settings-wallpaper-order")
        options: [{ value: "sequential", label: Tr.t("settings-wallpaper-order-sequential") }, { value: "random", label: Tr.t("settings-wallpaper-order-random") }]
        dimmed: Number(root.writer.read("wallpaper.interval", 0)) === 0
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-wallpaper-section-monitors") }
    Text {
        width: parent.width
        wrapMode: Text.WordWrap
        bottomPadding: 6
        text: Tr.t("settings-wallpaper-monitors-help")
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }
    Repeater {
        model: Quickshell.screens
        delegate: SettingRow {
            id: monitorRow
            required property var modelData
            readonly property string own: (root.writer.read("wallpaper.monitors", ({})) || ({}))[modelData.name] || ""
            palette_: root.palette_
            title: modelData.name
            hint: own !== "" ? own.slice(own.lastIndexOf("/") + 1) : Tr.t("settings-wallpaper-monitor-shared")
            stacked: true
            Row {
                spacing: 8
                ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-previous"); onClicked: root.writer.run(["wallpaper", "previous", "--monitor", monitorRow.modelData.name]) }
                ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-next"); onClicked: root.writer.run(["wallpaper", "next", "--monitor", monitorRow.modelData.name]) }
                ActionButton { palette_: root.palette_; label: Tr.t("settings-wallpaper-random"); onClicked: root.writer.run(["wallpaper", "random", "--monitor", monitorRow.modelData.name]) }
                ActionButton {
                    visible: monitorRow.own !== ""
                    palette_: root.palette_
                    label: Tr.t("settings-wallpaper-monitor-unset")
                    onClicked: root.writer.run(["wallpaper", "unset", "--monitor", monitorRow.modelData.name])
                }
            }
        }
    }

    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "wallpaper.fit"
        title: Tr.t("settings-wallpaper-fit")
        options: [
            { value: "fill", label: Tr.t("settings-wallpaper-fit-fill") }, { value: "fit", label: Tr.t("settings-wallpaper-fit-fit") },
            { value: "stretch", label: Tr.t("settings-wallpaper-fit-stretch") }, { value: "center", label: Tr.t("settings-wallpaper-fit-center") }
        ]
    }
}
