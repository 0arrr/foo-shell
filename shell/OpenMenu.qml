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

    // La ventana de foo en la que está el puntero, si no es la barra ni el menú (el dock o las
    // notificaciones), o null.
    // Con un menú abierto, Qt le pasa primero al menú los clics de las otras ventanas, con las
    // coordenadas mal traducidas (en Wayland no sabe dónde está cada ventana): un clic en el dock
    // puede caer sobre un botón del menú. Mientras el puntero está en otra ventana, el menú no
    // atiende clics y el primero lo cierra (MenuPopup).
    property var pointerAway: null
    function pointerIn(owner, inside) {
        if (inside) pointerAway = owner;
        else if (pointerAway === owner) pointerAway = null;
    }

    // Cierra el menú abierto, con su animación (un clic en el fondo de pantalla, por ejemplo).
    function dismissCurrent() {
        if (current && current.open) current.dismissed();
    }
}
