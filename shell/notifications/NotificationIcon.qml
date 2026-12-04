// El cuadrado de color de una notificación (artboard «NotifyOSD»: 40 × 40 con radio 14 en las
// tarjetas, 36 × 36 con radio 12 en el centro). Adentro, por orden: la imagen de la notificación (un
// avatar, una captura) llenándolo; el ícono de la aplicación (un nombre del tema o una ruta); o la
// inicial de la aplicación, como en el diseño.
//
// Solo QtQuick: el nombre del tema lo resuelve quien la usa con `iconPath` (NotifyClient.iconPath,
// que usa Quickshell), así se puede probar offscreen.
import QtQuick
import "../"

Rectangle {
    id: tile

    required property var item
    required property var palette_
    // nombre o ruta → URL para un Image ("" si no hay). Ver NotifyClient.iconPath.
    property var iconPath: name => ""
    property real size: 40
    property real letterSize: 16

    // El color sale del nombre de la aplicación: la misma aplicación, siempre el mismo. El diseño usa
    // un tono por aplicación; acá son los contenedores del tema (primario, terciario, secundario).
    readonly property var tints: [
        [palette_.primaryContainer, palette_.onPrimaryContainer],
        [palette_.tertiaryContainer, palette_.onTertiaryContainer],
        [palette_.secondaryContainer, palette_.onSecondaryContainer]
    ]
    function hash(text) {
        let h = 0;
        for (let i = 0; i < text.length; i++) h = (h * 31 + text.charCodeAt(i)) % 9973;
        return h;
    }
    readonly property var tint: tints[hash(item.app || "") % tints.length]

    readonly property string imageUrl: item.image ? iconPath(item.image) : ""
    readonly property string iconUrl: {
        const named = iconPath(item.icon || "");
        return named !== "" ? named : iconPath(item.desktop_entry || "");
    }
    readonly property bool showImage: imageUrl !== "" && photo.status === Image.Ready
    readonly property bool showIcon: !showImage && iconUrl !== "" && appIcon.status === Image.Ready

    width: size
    height: size
    color: tint[0]
    Accessible.ignored: true

    Text {
        visible: !tile.showImage && !tile.showIcon
        anchors.centerIn: parent
        text: (tile.item.app || "?").charAt(0)
        color: tile.tint[1]
        font { family: Fonts.face(tile.letterSize); pixelSize: tile.letterSize; weight: Fonts.weight(Font.DemiBold, tile.letterSize); styleName: Fonts.style(Font.DemiBold, tile.letterSize); features: Fonts.features(tile.letterSize) }
    }

    Image {
        id: appIcon
        visible: tile.showIcon
        anchors.centerIn: parent
        width: Math.round(tile.size * 0.65)
        height: width
        sourceSize: Qt.size(width * 2, height * 2)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        source: tile.iconUrl
    }

    // La imagen llena el cuadrado (recortada como `object-fit: cover`) con sus esquinas redondeadas.
    // Se dibuja con un Canvas: un efecto con máscara (MultiEffect) no se ve en las capturas
    // offscreen. `photo` solo carga la imagen para saber si existe y cuánto mide.
    Image {
        id: photo
        visible: false
        asynchronous: true
        source: tile.imageUrl
        onStatusChanged: if (status === Image.Ready) rounded.loadImage(source)
    }
    Canvas {
        id: rounded
        visible: tile.showImage
        anchors.fill: parent
        onImageLoaded: requestPaint()
        onPaint: {
            const g = getContext("2d");
            g.reset();
            if (!tile.showImage || !isImageLoaded(photo.source)) return;
            const w = width, h = height, r = tile.radius;
            g.beginPath();
            g.roundedRect(0, 0, w, h, r, r);
            g.clip();
            const iw = photo.implicitWidth, ih = photo.implicitHeight;
            const scale = Math.max(w / iw, h / ih);
            const sw = w / scale, sh = h / scale;
            g.drawImage(photo.source, (iw - sw) / 2, (ih - sh) / 2, sw, sh, 0, 0, w, h);
        }
        Connections {
            target: tile
            function onShowImageChanged() { rounded.requestPaint(); }
        }
    }
}
