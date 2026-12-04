// Una pieza de la vista previa de la barra (BarParts.js): un rótulo o un puntito.
import QtQuick
import "../m3"
import "../../"

Rectangle {
    id: root
    required property var part
    property bool inNotch: false
    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
    width: Math.max(part.w, label.implicitWidth + part.pad * 2)
    height: part.h
    radius: Style.r(part.r)
    color: part.bg
    Label {
        id: label
        anchors.centerIn: parent
        visible: root.part.text !== ""
        text: root.part.text
        size: root.part.fs
        weight: root.part.fw >= 700 ? Font.Bold : (root.part.fw >= 600 ? Font.DemiBold : Font.Medium)
        color: root.inNotch ? root.part.nfg : root.part.fg
        elide: Text.ElideNone
    }
}
