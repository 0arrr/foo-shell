// Un video de fondo: se repite sin parar y sin sonido. Es aparte de Wallpaper.qml porque usa
// QtMultimedia (el paquete qt6-multimedia con el backend de ffmpeg): si falta, Wallpaper.qml lo
// carga con un Loader y solo este fondo deja de verse, no toda la shell.
import QtQuick
import QtMultimedia

Item {
    id: root

    property url source
    // Como `wallpaper.fit`: fill, fit, stretch o center.
    property string fit: "fill"
    // En pausa (por ejemplo, a batería): deja de gastar y conserva el último cuadro.
    property bool paused: false
    onPausedChanged: {
        if (paused) player.pause();
        else if (source.toString() !== "") player.play();
    }

    MediaPlayer {
        id: player
        source: root.source
        loops: MediaPlayer.Infinite
        videoOutput: output
        // Sin salida de audio: un fondo no suena.
        onSourceChanged: if (source.toString() !== "" && !root.paused) play()
        Component.onCompleted: if (source.toString() !== "" && !root.paused) play()
    }
    VideoOutput {
        id: output
        anchors.fill: parent
        fillMode: root.fit === "stretch" ? VideoOutput.Stretch
            : (root.fit === "fit" || root.fit === "center" ? VideoOutput.PreserveAspectFit : VideoOutput.PreserveAspectCrop)
    }
}
