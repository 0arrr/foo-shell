// Una lista de food (redes, dispositivos, eventos) como ListModel con una fila por clave, para que las
// filas que entran o salen se animen (`animations.lists`, ListRow) en vez de rehacerse todas con cada
// instantánea. Cada fila tiene tres roles: `key`, `fresh` (llegó después de la primera carga y todavía
// está entrando) y `leaving` (ya no está en `values` y se está yendo). El valor de cada clave está en
// `byKey`; el de las que se van, hasta que se quitan.
import QtQuick

ListModel {
    id: root

    // La lista tal como llega (un arreglo de objetos).
    property var values: []
    // El campo que identifica a cada elemento (`ssid`, `address`, `id`…); vacío: el elemento mismo.
    property string field: ""
    // clave → valor (también el de las filas que se están yendo).
    property var byKey: ({})

    // Las filas de la primera carga no se animan (ya estaban): solo las que llegan después.
    property bool completed: false
    property bool loaded: false
    property var gone: ({})

    function keyOf(v) { return String(field !== "" && v ? v[field] : v); }

    function sync() {
        const list = values || [];
        const map = {}, keys = [];
        for (const v of list) {
            // Dos con la misma clave (una red en dos bandas): la segunda lleva un sufijo.
            let k = keyOf(v), n = 1;
            while (map[k] !== undefined) k = keyOf(v) + "#" + (++n);
            map[k] = v;
            keys.push(k);
        }
        const animated = loaded && Motion.listsMs > 0;
        // Sin animación, las que ya no están se quitan antes de cambiar los valores (si no, se
        // quedarían un instante sin el suyo).
        if (!animated)
            for (let i = count - 1; i >= 0; i--) if (map[get(i).key] === undefined) remove(i);
        // Después los valores (así una fila nueva ya encuentra el suyo al crearse); las que se van
        // conservan el último.
        if (animated)
            for (let i = 0; i < count; i++) {
                const k = get(i).key;
                if (map[k] === undefined && gone[k] === undefined) gone[k] = byKey[k];
            }
        const all = {};
        for (const k in gone) if (map[k] === undefined) all[k] = gone[k]; else delete gone[k];
        for (const k in map) all[k] = map[k];
        byKey = all;
        let leaving = false;
        for (let i = count - 1; i >= 0; i--) {
            const row = get(i);
            if (map[row.key] !== undefined) {
                if (row.leaving) setProperty(i, "leaving", false);
            } else {
                if (!row.leaving) setProperty(i, "leaving", true);
                leaving = true;
            }
        }
        // El orden de `values`; las que se van quedan donde estaban.
        let i = 0, added = false;
        for (const k of keys) {
            while (i < count && get(i).leaving) i++;
            if (i < count && get(i).key === k) { i++; continue; }
            let found = -1;
            for (let j = i + 1; j < count; j++) if (get(j).key === k) { found = j; break; }
            if (found >= 0) move(found, i, 1);
            else { insert(i, { key: k, fresh: animated, leaving: false }); added = true; }
            i++;
        }
        loaded = true;
        if (leaving || added) settle.restart();
    }

    // Cuando terminó la animación: se quitan las que se fueron y las nuevas dejan de ser nuevas (así
    // una ListView que vuelve a crear la fila al desplazarse no la anima de nuevo).
    property Timer settle: Timer {
        interval: Motion.listsMs + 40
        onTriggered: {
            for (let i = root.count - 1; i >= 0; i--) {
                const row = root.get(i);
                if (row.leaving) { delete root.gone[row.key]; root.remove(i); }
                else if (row.fresh) root.setProperty(i, "fresh", false);
            }
        }
    }

    onValuesChanged: if (completed) sync()
    onFieldChanged: if (completed) sync()
    Component.onCompleted: { completed = true; sync(); }
}
