// El reproductor de música: carátula, qué suena, una barra para saltar y los botones de anterior,
// reproducir o pausar y siguiente. Con más de un reproductor abierto se elige cuál manejar.
// Todo pasa por `foo media` y `food` (ver media/MediaClient.qml).
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var media    // MediaClient
    cardWidth: 360

    // Mientras está abierto se corre la posición de la pista cada medio segundo.
    onOpenChanged: media.tracking = open

    readonly property var player: media.current
    readonly property bool playing: player !== null && player.state === "playing"

    function icon(codePoint) { return String.fromCodePoint(codePoint); }

    // Lo que suena.
    Row {
        width: parent.width
        spacing: 14
        visible: menu.player !== null

        Rectangle {
            width: 96
            height: 96
            radius: 12
            color: menu.palette_.surface
            clip: true

            Image {
                id: art
                anchors.fill: parent
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                source: menu.player ? menu.player.art_url : ""
                visible: status === Image.Ready
            }
            // Un clic en la carátula trae la ventana del reproductor al frente (si puede).
            MouseArea {
                anchors.fill: parent
                enabled: menu.player !== null && menu.player.can_raise
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: menu.media.raise()
            }
            Text {
                anchors.centerIn: parent
                visible: art.status !== Image.Ready
                text: menu.icon(0xF075A)
                color: menu.palette_.dim
                font { family: "Symbols Nerd Font"; pixelSize: 38 }
            }
        }

        Column {
            width: parent.width - 96 - parent.spacing
            anchors.verticalCenter: parent.verticalCenter
            spacing: 3

            Text {
                width: parent.width
                text: menu.player ? (menu.player.title || Tr.t("media-untitled")) : ""
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                color: menu.palette_.text
                font { family: Fonts.family; pixelSize: 14; bold: true }
            }
            Text {
                visible: menu.player !== null && menu.player.artist !== ""
                width: parent.width
                text: menu.player ? menu.player.artist : ""
                elide: Text.ElideRight
                color: menu.palette_.accent
                font { family: Fonts.family; pixelSize: 13 }
            }
            Text {
                visible: menu.player !== null && menu.player.album !== ""
                width: parent.width
                text: menu.player ? menu.player.album : ""
                elide: Text.ElideRight
                color: menu.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
            Text {
                width: parent.width
                text: menu.player ? Tr.t("media-player-status", { player: menu.player.name, state: menu.player.state }) : ""
                elide: Text.ElideRight
                color: menu.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
        }
    }

    // La barra de progreso, solo si la pista dice cuánto dura (una transmisión en vivo no).
    SeekBar {
        visible: menu.player !== null && menu.player.length_us !== null
        palette_: menu.palette_
        position: menu.media.positionOf(menu.player)
        length: menu.player && menu.player.length_us ? menu.player.length_us / 1000000 : 0
        seekable: menu.player !== null && menu.player.can_seek
        onSeekRequested: seconds => menu.media.seekTo(seconds)
    }

    // Los botones.
    Row {
        visible: menu.player !== null
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 18

        // Aleatorio (si el reproductor lo admite).
        Text {
            anchors.verticalCenter: parent.verticalCenter
            visible: menu.player !== null && menu.player.shuffle !== null
            text: menu.icon(0xF049F)
            color: menu.player && menu.player.shuffle === true ? menu.palette_.accent : menu.palette_.dim
            font { family: "Symbols Nerd Font"; pixelSize: 20 }
            MouseArea {
                anchors { fill: parent; margins: -8 }
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.media.toggleShuffle()
            }
        }

        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: menu.icon(0xF04AE)
            color: menu.player && menu.player.can_previous ? menu.palette_.text : menu.palette_.dim
            font { family: "Symbols Nerd Font"; pixelSize: 24 }
            MouseArea {
                anchors { fill: parent; margins: -8 }
                enabled: menu.player !== null && menu.player.can_previous
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.media.skipPrevious()
            }
        }

        Rectangle {
            width: 48
            height: 48
            radius: 24
            color: menu.player && (menu.player.can_play || menu.player.can_pause) ? menu.palette_.accent : menu.palette_.surface
            Text {
                anchors.centerIn: parent
                text: menu.icon(menu.playing ? 0xF03E4 : 0xF040A)
                color: menu.palette_.base
                font { family: "Symbols Nerd Font"; pixelSize: 24 }
            }
            MouseArea {
                anchors.fill: parent
                enabled: menu.player !== null && (menu.player.can_play || menu.player.can_pause)
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.media.playPause()
            }
        }

        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: menu.icon(0xF04AD)
            color: menu.player && menu.player.can_next ? menu.palette_.text : menu.palette_.dim
            font { family: "Symbols Nerd Font"; pixelSize: 24 }
            MouseArea {
                anchors { fill: parent; margins: -8 }
                enabled: menu.player !== null && menu.player.can_next
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.media.skipNext()
            }
        }

        // Repetir (si el reproductor lo admite): nada, la lista o la pista.
        Text {
            anchors.verticalCenter: parent.verticalCenter
            visible: menu.player !== null && menu.player.loop_status !== null
            text: menu.icon(menu.player && menu.player.loop_status === "track" ? 0xF0458 : 0xF0456)
            color: menu.player && menu.player.loop_status && menu.player.loop_status !== "none" ? menu.palette_.accent : menu.palette_.dim
            font { family: "Symbols Nerd Font"; pixelSize: 20 }
            MouseArea {
                anchors { fill: parent; margins: -8 }
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.media.cycleRepeat()
            }
        }
    }

    // Volumen del reproductor (no el del sistema), si lo admite.
    LevelSlider {
        visible: menu.player !== null && menu.player.volume !== null
        palette_: menu.palette_
        glyph: menu.icon(0xF057E)
        value: menu.player && menu.player.volume !== null ? Math.round(menu.player.volume * 100) : 0
        onMoved: v => menu.media.setVolume(v)
    }

    // Con varios reproductores abiertos, cuál manejar.
    Flow {
        visible: menu.media.players.length > 1
        width: parent.width
        spacing: 6
        Repeater {
            model: menu.media.players
            delegate: Rectangle {
                required property var modelData
                readonly property bool selected: menu.player !== null && menu.player.id === modelData.id
                width: label.implicitWidth + 20
                height: 26
                radius: 13
                color: selected ? menu.palette_.accent : menu.palette_.surface
                Text {
                    id: label
                    anchors.centerIn: parent
                    text: modelData.name
                    color: parent.selected ? menu.palette_.base : menu.palette_.text
                    font { family: Fonts.family; pixelSize: 11; bold: parent.selected }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: menu.media.selectedId = modelData.id
                }
            }
        }
    }
}
