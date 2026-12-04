// El menú de la barra que está en pantalla ahora (MenuPopup). Hay uno solo a la vez: cada menú
// toma el grab del compositor, y un popup con grab nuevo tiene que colgar del que ya lo tiene.
// Los menús cuelgan de la barra, así que antes de mostrar uno hay que sacar el otro (ADR 0044).
pragma Singleton
import QtQuick

QtObject {
    // El MenuPopup con la ventana mostrada (abierto o terminando de salir), o null.
    property var current: null

    // Se fue el menú que estaba: el que esperaba ya puede mostrarse.
    signal released()

    // Cierra el menú abierto, con su animación (un clic en el fondo de pantalla, por ejemplo).
    function dismissCurrent() {
        if (current && current.open) current.dismissed();
    }
}
