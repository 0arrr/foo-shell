// La instalación (o la quitada) de un paquete dentro del lanzador, del artboard «LauncherInstall»:
// una tarjeta de radio 20 en `surfaceContainer`, con el paquete y el estado, la barra de avance (que
// late mientras se espera a polkit), el pedido de contraseña de polkit cuando hace falta y las últimas
// líneas de la salida en monoespaciada.
//
// La contraseña va directo de este campo al agente de polkit (`job.submit`, ver PackageJob.qml): no
// pasa por food ni por foo, y se borra del campo enseguida (docs/launcher.md).
import QtQuick
import "../settings/m3" as M3
import "LauncherIcons.js" as Icons
import "../"

Rectangle {
    id: root

    required property var colors     // los de LauncherContent (`c`)
    property string mono: "monospace" // i18n: no (fuente)
    property var job: null
    // waiting, auth, working, done o failed (lo calcula LauncherContent).
    property string phase: "waiting"
    signal closed()

    readonly property var c: colors
    readonly property bool removing: job && job.verb === "remove"
    readonly property string name: job ? job.name : ""
    property string localError: ""

    implicitHeight: column.implicitHeight + 32
    radius: Style.r(20)
    color: c.jobBg

    function focusPassword() { password.forceActiveFocus(); }
    function submit() {
        if (!job) return;
        if (password.text === "") {
            localError = Tr.t("launcher-auth-empty");
            shake.restart();
            return;
        }
        const answer = password.text;
        // Se borra antes de seguir: la contraseña no se queda en el campo.
        password.text = "";
        localError = "";
        job.submit(answer);
    }
    function cancel() {
        password.text = "";
        localError = "";
        if (job) job.cancel();
        closed();
    }

    readonly property string title: {
        if (phase === "done") return Tr.t(removing ? "launcher-job-removed-title" : "launcher-job-installed-title", { name: name });
        if (phase === "failed") return Tr.t(removing ? "launcher-job-remove-failed-title" : "launcher-job-install-failed-title", { name: name });
        return Tr.t(removing ? "launcher-job-remove-title" : "launcher-job-install-title", { name: name });
    }
    readonly property string status: {
        const percent = job ? job.progress : 0;
        switch (phase) {
        case "waiting": return Tr.t("launcher-job-waiting");
        case "auth": return Tr.t("launcher-job-auth");
        case "working": return Tr.t(removing ? "launcher-job-removing" : "launcher-job-installing", { percent: percent });
        case "done": return Tr.t(removing ? "launcher-job-removed" : "launcher-job-installed");
        default: return Tr.t("launcher-job-failed", { path: job && job.log ? job.log : "" });
        }
    }
    // Las últimas 6 líneas: el comando (`$ …`) en `primary`, el «se instaló correctamente» en verde.
    readonly property var logLines: {
        const lines = (job && job.lines ? job.lines : []).map(text => ({ text: text, kind: text.indexOf("$") === 0 ? "command" : "output" }));
        if (phase === "done")
            lines.push({ text: Tr.t(removing ? "launcher-job-success-remove" : "launcher-job-success-install", { name: name }), kind: "success" });
        return lines.slice(-6);
    }

    Connections {
        target: root.job
        ignoreUnknownSignals: true
        function onAuthFailedChanged() {
            if (root.job && root.job.authFailed) { root.localError = ""; shake.restart(); }
        }
    }
    onPhaseChanged: if (phase !== "auth") { password.text = ""; localError = ""; }

    Column {
        id: column
        x: 16
        y: 16
        width: parent.width - 32
        spacing: 12

        // El paquete, cómo va y «Cancelar» o «Listo».
        Item {
            width: parent.width
            height: 40
            Rectangle {
                id: badge
                width: 40
                height: 40
                radius: Style.r(14)
                color: root.phase === "done" ? root.c.secondaryContainer : root.c.tile
                M3.PathIcon {
                    anchors.centerIn: parent
                    size: 20
                    path: root.phase === "done" ? Icons.check : Icons.pkg
                    color: root.phase === "done" ? root.c.onSecondaryContainer
                        : (root.phase === "failed" ? root.c.error : root.c.primary)
                }
            }
            Column {
                anchors {
                    left: badge.right; leftMargin: 12
                    right: action.left; rightMargin: 12
                    verticalCenter: parent.verticalCenter
                }
                spacing: 2
                Text {
                    width: parent.width
                    elide: Text.ElideRight
                    text: root.title
                    color: root.c.onSurface
                    font { family: Fonts.family; pixelSize: 15; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                }
                Text {
                    width: parent.width
                    elide: Text.ElideRight
                    text: root.status
                    color: root.c.onSurfaceVariant
                    font { family: Fonts.family; pixelSize: 13 }
                }
            }
            Item {
                id: action
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                width: cancelButton.visible ? cancelButton.width : (doneButton.visible ? doneButton.width : 0)
                height: 36
                LauncherButton {
                    id: cancelButton
                    visible: root.phase === "waiting" || root.phase === "auth"
                    implicitHeight: 36
                    padding: 12
                    text: Tr.t("common-cancel")
                    fg: root.c.primary
                    focusColor: root.c.focus
                    onClicked: root.cancel()
                }
                LauncherButton {
                    id: doneButton
                    visible: root.phase === "done" || root.phase === "failed"
                    implicitHeight: 36
                    padding: 16
                    text: Tr.t("launcher-job-done")
                    bg: root.c.secondaryContainer
                    fg: root.c.onSecondaryContainer
                    focusColor: root.c.focus
                    onClicked: { if (root.job) root.job.dismiss(); root.closed(); }
                }
            }
        }

        // La barra: late (indeterminada) mientras se espera a polkit; después, el avance.
        Rectangle {
            id: track
            width: parent.width
            height: 6
            radius: Style.r(3)
            color: root.c.tile
            clip: true
            readonly property bool indeterminate: root.phase === "waiting" || root.phase === "auth"
            Rectangle {
                id: pulse
                visible: track.indeterminate
                width: track.width * 0.4
                height: 6
                radius: Style.r(3)
                color: root.c.primary
                // Va de afuera a la izquierda (-100 % de su ancho) a 250 %, en 1,2 s, sin parar.
                NumberAnimation {
                    target: pulse
                    property: "x"
                    running: track.indeterminate && Motion.enabled
                    loops: Animation.Infinite
                    from: -pulse.width
                    to: pulse.width * 2.5
                    duration: 1200
                    easing.type: Easing.InOutQuad
                    // Quieta (sin animaciones), al principio de la barra, como el artboard sin animar.
                    onRunningChanged: if (!running) pulse.x = 0
                }
            }
            Rectangle {
                visible: !track.indeterminate
                width: track.width * Math.max(0, Math.min(100, root.phase === "done" ? 100 : (root.job ? root.job.progress : 0))) / 100
                height: 6
                radius: Style.r(3)
                color: root.phase === "done" ? root.c.success : (root.phase === "failed" ? root.c.error : root.c.primary)
                Behavior on width {
                    enabled: Motion.enabled
                    NumberAnimation { duration: 300 }
                }
            }
        }

        // polkit pide la contraseña: el candado, para qué es, el campo y «Cancelar» / «Autorizar».
        Rectangle {
            id: auth
            visible: root.phase === "auth"
            width: parent.width
            height: visible ? authColumn.implicitHeight + 32 : 0
            radius: Style.r(16)
            color: root.c.container

            Column {
                id: authColumn
                x: 16
                y: 16
                width: parent.width - 32
                spacing: 12

                Item {
                    width: parent.width
                    height: 36
                    Rectangle {
                        id: lockBadge
                        width: 36
                        height: 36
                        radius: Style.r(18)
                        color: root.c.primaryContainer
                        M3.PathIcon {
                            anchors.centerIn: parent
                            size: 18
                            strokeWidth: 2.2
                            path: Icons.lock
                            color: root.c.onPrimaryContainer
                        }
                    }
                    Column {
                        anchors { left: lockBadge.right; leftMargin: 12; right: parent.right; verticalCenter: parent.verticalCenter }
                        spacing: 2
                        Text {
                            width: parent.width
                            elide: Text.ElideRight
                            text: Tr.t("polkit-title")
                            color: root.c.onSurface
                            font { family: Fonts.family; pixelSize: 15; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                        }
                        Text {
                            width: parent.width
                            elide: Text.ElideRight
                            text: Tr.t(root.removing ? "launcher-auth-remove" : "launcher-auth-install",
                                { name: root.name, user: root.job ? (root.job.authUser || "") : "" })
                            color: root.c.onSurfaceVariant
                            font { family: Fonts.family; pixelSize: 13 }
                        }
                    }
                }

                // El campo: 52 de alto, radio 12, borde de 2 en `primary` (en `error` si falló), y
                // tiembla si la contraseña no sirvió.
                Item {
                    width: parent.width
                    height: 52
                    Rectangle {
                        id: passwordBox
                        width: parent.width
                        height: 52
                        radius: Style.r(12)
                        color: "transparent"
                        border.width: 2
                        border.color: errorText.visible ? root.c.error : root.c.primary
                        SequentialAnimation on x {
                            id: shake
                            running: false
                            NumberAnimation { to: -6; duration: 80; easing.type: Easing.InOutQuad }
                            NumberAnimation { to: 6; duration: 160; easing.type: Easing.InOutQuad }
                            NumberAnimation { to: 0; duration: 80; easing.type: Easing.InOutQuad }
                        }
                        M3.PathIcon {
                            id: keyIcon
                            x: 14
                            anchors.verticalCenter: parent.verticalCenter
                            size: 18
                            path: Icons.key
                            color: root.c.onSurfaceVariant
                        }
                        TextInput {
                            id: password
                            anchors { left: keyIcon.right; leftMargin: 10; right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                            echoMode: root.job && root.job.authEcho ? TextInput.Normal : TextInput.Password
                            passwordCharacter: "•"
                            color: root.c.onSurface
                            selectionColor: root.c.primary
                            selectedTextColor: root.c.onPrimary
                            font { family: Fonts.family; pixelSize: 15 }
                            clip: true
                            Accessible.role: Accessible.EditableText
                            Accessible.passwordEdit: true
                            Accessible.name: Tr.t("launcher-auth-password")
                            onTextChanged: if (text !== "") root.localError = ""
                            Keys.onReturnPressed: root.submit()
                            Keys.onEnterPressed: root.submit()
                            Keys.onEscapePressed: root.cancel()
                            Text {
                                visible: password.text === ""
                                text: Tr.t("launcher-auth-password")
                                color: root.c.onSurface
                                opacity: 0.6
                                font: password.font
                            }
                        }
                    }
                }

                Text {
                    id: errorText
                    visible: text !== ""
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: root.localError !== "" ? root.localError
                        : (root.job && root.job.authFailed ? Tr.t("polkit-wrong-password") : "")
                    color: root.c.error
                    font { family: Fonts.family; pixelSize: 13 }
                    Accessible.role: Accessible.AlertMessage
                }

                Row {
                    anchors.right: parent.right
                    spacing: 8
                    LauncherButton {
                        text: Tr.t("common-cancel")
                        padding: 16
                        fg: root.c.primary
                        focusColor: root.c.focus
                        onClicked: root.cancel()
                    }
                    LauncherButton {
                        text: Tr.t("polkit-authorize")
                        padding: 24
                        bg: root.c.primary
                        fg: root.c.onPrimary
                        focusColor: root.c.focus
                        onClicked: root.submit()
                    }
                }
            }
        }

        // La salida: las últimas 6 líneas, en monoespaciada de 11, hasta 120 de alto.
        Rectangle {
            visible: root.phase === "working" || root.phase === "done" || root.phase === "failed"
            width: parent.width
            // `max-height: 120px` del artboard es del contenido: el relleno (10 arriba y abajo) va aparte.
            height: visible ? Math.min(120, logColumn.implicitHeight) + 20 : 0
            radius: Style.r(12)
            color: root.c.logBg
            clip: true
            Column {
                id: logColumn
                x: 12
                y: 10
                width: parent.width - 24
                spacing: 2
                Repeater {
                    model: root.logLines
                    delegate: Text {
                        required property var modelData
                        width: logColumn.width
                        elide: Text.ElideRight
                        maximumLineCount: 1
                        text: modelData.text
                        color: modelData.kind === "command" ? root.c.primary
                            : (modelData.kind === "success" ? root.c.success : root.c.onSurfaceVariant)
                        font { family: root.mono; pixelSize: 11 }
                        height: 16
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }
        }
    }
}
