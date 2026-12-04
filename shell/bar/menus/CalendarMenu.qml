// El calendario del mes, que se abre desde el reloj de la barra. Flechas (o la rueda) para pasar de
// mes y «Hoy» para volver. Con `calendar.week_start` y `calendar.week_numbers` de la configuración.
// Solo dibuja: lo mismo, en texto, es `foo calendar`.
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var foo
    // Los eventos (un CalendarClient): puntitos en los días que tienen, la lista del día elegido y
    // un campo para agregar. Sin él (null) es solo el calendario.
    property var calendar: null
    // La hora actual (la barra la actualiza): de ahí sale «hoy».
    required property date now
    cardWidth: 320

    readonly property var settings: foo.config.calendar || ({ week_start: "monday", week_numbers: false })
    readonly property bool sundayFirst: settings.week_start === "sunday"
    readonly property bool numbers: settings.week_numbers === true

    // Los nombres de los días (de lunes a domingo) salen del idioma elegido, nunca armados a mano.
    // En QML el domingo es el 0 y los meses van de 0 a 11.
    readonly property var dayNames: [1, 2, 3, 4, 5, 6, 0].map(d => Tr.locale.dayName(d, Locale.ShortFormat))

    // El mes que se ve (el 1 de ese mes). Al abrir se vuelve al actual.
    property date shown: new Date(now.getFullYear(), now.getMonth(), 1)

    function goToday() { shown = new Date(now.getFullYear(), now.getMonth(), 1); }
    function move(months) { shown = new Date(shown.getFullYear(), shown.getMonth() + months, 1); }

    function ymd(date) {
        const two = n => (n < 10 ? "0" : "") + n;
        return date.getFullYear() + "-" + two(date.getMonth() + 1) + "-" + two(date.getDate());
    }
    // «Hoy», o el día («lun 30 nov») en el idioma elegido, de una fecha «AAAA-MM-DD».
    function dayLabel(date) {
        if (date === ymd(now)) return Tr.t("calendar-today");
        const d = new Date(Number(date.slice(0, 4)), Number(date.slice(5, 7)) - 1, Number(date.slice(8, 10)));
        return Tr.locale.toString(d, "ddd d MMM");
    }

    // El día elegido (para ver y agregar eventos): al abrir, hoy.
    property string selectedDate: ymd(now)
    // Vista de agenda: los próximos 30 días en una lista, en vez del mes.
    property bool agenda: false
    // El evento propio que se está editando (en el campo de abajo), o null.
    property var editing: null

    function addDays(date, n) { return ymd(new Date(date.getFullYear(), date.getMonth(), date.getDate() + n)); }
    function loadView() {
        if (!calendar) return;
        if (agenda) calendar.load(ymd(now), addDays(now, 30));
        else calendar.load(weeks[0].days[0].date, weeks[5].days[6].date);
    }
    onAgendaChanged: loadView()
    // La agenda, agrupada por día: [{ date, label, events: [...] }].
    readonly property var agendaDays: {
        if (!calendar) return [];
        const groups = [];
        for (const e of calendar.events) {
            if (groups.length === 0 || groups[groups.length - 1].date !== e.date)
                groups.push({ date: e.date, events: [] });
            groups[groups.length - 1].events.push(e);
        }
        return groups;
    }

    // Número de semana ISO 8601 de una fecha.
    function isoWeek(date) {
        const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
        const day = (d.getUTCDay() + 6) % 7;
        d.setUTCDate(d.getUTCDate() - day + 3);
        const firstThursday = new Date(Date.UTC(d.getUTCFullYear(), 0, 4));
        return 1 + Math.round(((d - firstThursday) / 86400000 - 3 + ((firstThursday.getUTCDay() + 6) % 7)) / 7);
    }

    // Las filas del mes: cada una con su número de semana y siete días. Siempre seis, así la tarjeta
    // no cambia de alto al pasar de mes y las flechas quedan donde están.
    readonly property var weeks: {
        const first = new Date(shown.getFullYear(), shown.getMonth(), 1);
        const mondayBased = (first.getDay() + 6) % 7;
        const offset = sundayFirst ? (mondayBased + 1) % 7 : mondayBased;
        const rows = [];
        for (let row = 0; row < 6; row++) {
            const start = 1 - offset + 7 * row;
            const days = [];
            for (let i = 0; i < 7; i++) {
                const date = new Date(shown.getFullYear(), shown.getMonth(), start + i);
                days.push({
                    day: date.getDate(),
                    date: ymd(date),
                    inMonth: date.getMonth() === shown.getMonth(),
                    today: date.getFullYear() === now.getFullYear() && date.getMonth() === now.getMonth()
                        && date.getDate() === now.getDate()
                });
            }
            // La semana ISO se toma del lunes de la fila (con la semana en domingo, el que le sigue).
            const monday = new Date(shown.getFullYear(), shown.getMonth(), start + (sundayFirst ? 1 : 0));
            rows.push({ week: isoWeek(monday), days: days });
        }
        return rows;
    }
    // Al abrir o cambiar de mes se piden los eventos de las seis filas que se ven.
    onWeeksChanged: if (open) loadView()
    // Al abrir: el mes actual, hoy elegido y los eventos de lo que se ve.
    onOpenChanged: {
        if (!open) return;
        goToday();
        selectedDate = ymd(now);
        agenda = false;
        editing = null;
        loadView();
    }
    readonly property var dayEvents: calendar ? calendar.on(selectedDate) : []

    readonly property var weekdayLabels: sundayFirst ? [dayNames[6]].concat(dayNames.slice(0, 6)) : dayNames
    readonly property bool isCurrentMonth: shown.getFullYear() === now.getFullYear() && shown.getMonth() === now.getMonth()
    readonly property int cell: Math.floor((cardWidth - 2 * pad - (numbers ? 30 : 0)) / 7)

    // Título y flechas.
    Item {
        width: parent.width
        height: 28
        Icon {
            id: previous
            anchors { left: parent.left; verticalCenter: parent.verticalCenter }
            name: "chevron-left"
            color: menu.palette_.accent
            size: 20
            MouseArea {
                anchors { fill: parent; margins: -8 }
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.move(-1)
            }
        }
        Text {
            anchors.centerIn: parent
            text: Tr.t("calendar-month-title", {
                month: Tr.locale.standaloneMonthName(menu.shown.getMonth(), Locale.LongFormat),
                year: String(menu.shown.getFullYear())
            })
            color: menu.palette_.text
            font { family: Fonts.family; pixelSize: 14; bold: true }
            MouseArea {
                anchors { fill: parent; margins: -4 }
                cursorShape: menu.isCurrentMonth ? Qt.ArrowCursor : Qt.PointingHandCursor
                onClicked: menu.goToday()
            }
        }
        Icon {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            name: "chevron-right"
            color: menu.palette_.accent
            size: 20
            MouseArea {
                anchors { fill: parent; margins: -8 }
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.move(1)
            }
        }
    }

    // Los días de la semana.
    Row {
        visible: !menu.agenda
        leftPadding: menu.numbers ? 30 : 0
        Repeater {
            model: menu.weekdayLabels
            delegate: Text {
                required property string modelData
                width: menu.cell
                horizontalAlignment: Text.AlignHCenter
                text: modelData
                color: menu.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
        }
    }

    // El mes: una fila por semana. La rueda pasa de mes.
    Column {
        id: grid
        visible: !menu.agenda
        spacing: 2
        Repeater {
            model: menu.weeks
            delegate: Row {
                required property var modelData
                Text {
                    visible: menu.numbers
                    width: 30
                    height: menu.cell - 4
                    verticalAlignment: Text.AlignVCenter
                    text: parent.modelData.week
                    color: menu.palette_.dim
                    font { family: Fonts.family; pixelSize: 10 }
                }
                Repeater {
                    model: parent.modelData.days
                    delegate: Item {
                        required property var modelData
                        width: menu.cell
                        height: menu.cell - 4
                        Rectangle {
                            anchors.centerIn: parent
                            width: Math.min(parent.width, parent.height)
                            height: width
                            radius: Style.r(width / 2)
                            color: parent.modelData.today ? menu.palette_.accent : "transparent"
                            // El día elegido lleva un borde.
                            border.width: parent.modelData.date === menu.selectedDate ? 2 : 0
                            border.color: parent.modelData.today ? menu.palette_.text : menu.palette_.accent
                            Text {
                                anchors.centerIn: parent
                                text: parent.parent.modelData.day
                                color: parent.parent.modelData.today ? menu.palette_.base
                                    : parent.parent.modelData.inMonth ? menu.palette_.text : menu.palette_.surface
                                font { family: Fonts.family; pixelSize: 12; bold: parent.parent.modelData.today }
                            }
                            // Un puntito por evento (hasta tres).
                            Row {
                                anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 2 }
                                spacing: 2
                                Repeater {
                                    model: Math.min(3, menu.calendar ? menu.calendar.count(parent.parent.parent.modelData.date) : 0)
                                    delegate: Rectangle {
                                        width: 3; height: 3; radius: Style.r(1.5)
                                        color: parent.parent.parent.modelData.today ? menu.palette_.base : menu.palette_.accent
                                    }
                                }
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: menu.selectedDate = parent.modelData.date
                        }
                    }
                }
            }
        }
        WheelHandler {
            onWheel: event => menu.move(event.angleDelta.y > 0 ? -1 : 1)
        }
    }

    // Los eventos del día elegido.
    Rectangle {
        visible: menu.calendar !== null
        width: parent.width
        height: 1
        color: menu.palette_.surface
    }
    // La agenda: los próximos 30 días (hasta 12 renglones).
    Column {
        visible: menu.agenda
        width: parent.width
        spacing: 2
        Text {
            visible: menu.agendaDays.length === 0
            text: Tr.t("calendar-agenda-empty")
            color: menu.palette_.dim
            font { family: Fonts.family; pixelSize: 12 }
        }
        Repeater {
            model: menu.agenda ? menu.agendaDays.slice(0, 8) : []
            delegate: Column {
                id: day
                required property var modelData
                width: parent.width
                Text {
                    text: menu.dayLabel(day.modelData.date)
                    color: menu.palette_.accent
                    font { family: Fonts.family; pixelSize: 11; bold: true }
                }
                Repeater {
                    model: day.modelData.events.slice(0, 3)
                    delegate: Text {
                        required property var modelData
                        width: day.width
                        leftPadding: 8
                        elide: Text.ElideRight
                        text: (modelData.time || Tr.t("calendar-all-day")) + "  " + modelData.title + (modelData.place ? "  @ " + modelData.place : "")
                        color: menu.palette_.text
                        font { family: Fonts.family; pixelSize: 11 }
                    }
                }
            }
        }
    }
    Text {
        visible: !menu.agenda && menu.calendar !== null
        text: menu.dayEvents.length === 0 ? Tr.t("calendar-day-no-events", { day: menu.dayLabel(menu.selectedDate) })
            : menu.dayLabel(menu.selectedDate)
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 12; bold: true }
    }
    Repeater {
        model: KeyedModel { id: dayRows; values: menu.agenda ? [] : menu.dayEvents.slice(0, 5); field: "id" }
        delegate: ListRow {
            id: row
            source: dayRows
            Item {
                width: parent.width
                height: 20
                Text {
                    id: when
                    anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                    width: 44
                    text: row.modelData.time || Tr.t("calendar-all-day")
                    color: menu.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
                Text {
                    anchors { left: when.right; right: remove.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
                    text: row.modelData.title + (row.modelData.end ? "  –" + row.modelData.end : "")
                        + (row.modelData.place ? "  @ " + row.modelData.place : "")
                        + (row.modelData.repeat !== "none" ? "  ↻" : "")
                    elide: Text.ElideRight
                    color: menu.editing && menu.editing.id === row.modelData.id ? menu.palette_.accent : menu.palette_.text
                    font { family: Fonts.family; pixelSize: 12 }
                    // Un clic en un evento propio lo pasa al campo para editarlo.
                    MouseArea {
                        anchors.fill: parent
                        enabled: row.modelData.source === "local"
                        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: {
                            menu.editing = row.modelData;
                            eventInput.text = menu.calendar.textOf(row.modelData);
                            eventInput.forceActiveFocus();
                        }
                    }
                }
                // Solo los propios se pueden quitar (los de un .ics se borran donde se crearon).
                Text {
                    id: remove
                    visible: row.modelData.source === "local"
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    text: "✕"
                    color: removeArea.containsMouse ? menu.palette_.danger : menu.palette_.dim
                    font { family: Fonts.family; pixelSize: 12 }
                    MouseArea {
                        id: removeArea
                        anchors { fill: parent; margins: -4 }
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: menu.calendar.remove(row.modelData.id)
                    }
                }
            }
        }
    }
    Text {
        visible: !menu.agenda && menu.dayEvents.length > 5
        text: Tr.t("calendar-more-events", { count: menu.dayEvents.length - 5 })
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 10 }
    }
    // Agregar un evento al día elegido: «18:30 Reunión» (la hora es opcional).
    Rectangle {
        visible: menu.calendar !== null && !menu.agenda
        width: parent.width
        height: 30
        radius: Style.r(15)
        color: menu.palette_.surface
        border.width: eventInput.activeFocus ? 1 : 0
        border.color: menu.palette_.accent
        TextInput {
            id: eventInput
            anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            maximumLength: 120
            color: menu.palette_.text
            selectionColor: menu.palette_.accent
            selectedTextColor: menu.palette_.base
            font { family: Fonts.family; pixelSize: 12 }
            onAccepted: {
                if (text.trim() !== "" && menu.calendar) {
                    if (menu.editing) menu.calendar.edit(menu.editing.id, text);
                    else menu.calendar.add(menu.selectedDate, text);
                }
                menu.editing = null;
                text = "";
            }
            Keys.onEscapePressed: event => {
                if (menu.editing) { menu.editing = null; text = ""; event.accepted = true; }
                else event.accepted = false;
            }
        }
        Text {
            anchors { fill: parent; leftMargin: 12 }
            verticalAlignment: Text.AlignVCenter
            visible: eventInput.text === ""
            text: menu.editing ? Tr.t("calendar-input-editing") : Tr.t("calendar-input-placeholder")
            color: menu.palette_.dim
            font { family: Fonts.family; pixelSize: 11 }
        }
    }

    // Volver al mes actual. Ocupa su lugar siempre (invisible en el mes actual) para que la tarjeta
    // no cambie de alto.
    Item {
        width: parent.width
        height: 16
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Tr.t("calendar-today")
            opacity: menu.isCurrentMonth || menu.agenda ? 0 : 1
            color: menu.palette_.accent
            font { family: Fonts.family; pixelSize: 12; bold: true }
            MouseArea {
                anchors { fill: parent; margins: -6 }
                enabled: !menu.isCurrentMonth && !menu.agenda
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.goToday()
            }
        }
        // Alterna entre el mes y la agenda de los próximos 30 días.
        Text {
            visible: menu.calendar !== null
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            text: menu.agenda ? Tr.t("calendar-view-month") : Tr.t("calendar-view-agenda")
            color: menu.palette_.dim
            font { family: Fonts.family; pixelSize: 11 }
            MouseArea {
                anchors { fill: parent; margins: -6 }
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.agenda = !menu.agenda
            }
        }
    }
}
