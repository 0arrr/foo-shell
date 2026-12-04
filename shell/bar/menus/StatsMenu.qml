// El panel de recursos: la CPU (total, por núcleo y carga) y la memoria (con el swap). Solo muestra
// lo que food mide (stats/StatsClient.qml); no se puede tocar nada.
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var stats      // StatsClient
    cardWidth: 340

    // Mientras está abierto se mide más seguido.
    onOpenChanged: stats.fast = open

    readonly property var cpu: stats.cpu
    readonly property var memory: stats.memory
    readonly property int warn: stats.warn

    // Los decimales con el separador del idioma elegido («1,5» o «1.5»).
    function decimal(x, digits) { return Number(x).toLocaleString(Tr.locale, "f", digits); }
    function gib(kb) { return decimal(kb / 1048576, 1); }
    function percentOf(part, whole) { return whole > 0 ? Math.round(part * 100 / whole) : 0; }

    Text {
        text: Tr.t("stats-cpu-title")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    UsageBar {
        palette_: menu.palette_
        label: Tr.t("stats-cpu-total")
        percent: menu.cpu.percent
        warnAt: menu.warn
        barHeight: 10
    }

    // Un cuadradito por núcleo, de abajo hacia arriba según el uso.
    Flow {
        width: parent.width
        spacing: 5
        Repeater {
            model: menu.cpu.cores
            delegate: Rectangle {
                required property var modelData
                required property int index
                width: 22
                height: 40
                radius: Style.r(4)
                color: menu.palette_.surface
                Rectangle {
                    anchors { bottom: parent.bottom; left: parent.left; right: parent.right }
                    height: parent.height * Math.max(0, Math.min(100, parent.modelData)) / 100
                    radius: parent.radius
                    color: parent.modelData >= menu.warn ? menu.palette_.danger : menu.palette_.accent
                    Behavior on height { NumberAnimation { duration: 250 } }
                }
            }
        }
    }
    Text {
        width: parent.width
        text: Tr.t("stats-cpu-summary", { cores: menu.cpu.cores.length, load: menu.cpu.load.map(l => menu.decimal(l, 2)).join("  ") })
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }

    Text {
        topPadding: 4
        text: Tr.t("stats-memory-title")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    UsageBar {
        palette_: menu.palette_
        label: Tr.t("stats-memory-used")
        valueText: Tr.t("stats-gib-of", { used: menu.gib(menu.memory.used_kb), total: menu.gib(menu.memory.total_kb) })
        percent: menu.memory.percent
        warnAt: menu.warn
        barHeight: 10
    }
    UsageBar {
        visible: menu.memory.swap_total_kb > 0
        palette_: menu.palette_
        label: Tr.t("stats-swap")
        valueText: Tr.t("stats-gib-of", { used: menu.gib(menu.memory.swap_used_kb), total: menu.gib(menu.memory.swap_total_kb) })
        percent: menu.memory.swap_percent
        warnAt: menu.warn
    }

    // La evolución de los últimos minutos (desde que arrancó la shell).
    Text {
        visible: menu.stats.cpuHistory.length > 2
        topPadding: 4
        text: Tr.t("stats-history-title")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    Row {
        visible: menu.stats.cpuHistory.length > 2
        spacing: 8
        Text { width: 70; anchors.verticalCenter: parent.verticalCenter; text: Tr.t("stats-history-cpu"); color: menu.palette_.dim; font { family: Fonts.family; pixelSize: 11 } }
        Spark {
            width: menu.cardWidth - 2 * menu.pad - 78
            values: menu.stats.cpuHistory
            lineColor: menu.palette_.accent; alertColor: menu.palette_.danger; warnAt: menu.warn
        }
    }
    Row {
        visible: menu.stats.cpuHistory.length > 2
        spacing: 8
        Text { width: 70; anchors.verticalCenter: parent.verticalCenter; text: Tr.t("stats-history-memory"); color: menu.palette_.dim; font { family: Fonts.family; pixelSize: 11 } }
        Spark {
            width: menu.cardWidth - 2 * menu.pad - 78
            values: menu.stats.memoryHistory
            lineColor: menu.palette_.accent; alertColor: menu.palette_.danger; warnAt: menu.warn
        }
    }
    Row {
        visible: menu.stats.temperatureHistory.length > 2
        spacing: 8
        Text { width: 70; anchors.verticalCenter: parent.verticalCenter; text: Tr.t("stats-history-temperature"); color: menu.palette_.dim; font { family: Fonts.family; pixelSize: 11 } }
        Spark {
            width: menu.cardWidth - 2 * menu.pad - 78
            values: menu.stats.temperatureHistory
            low: 20; high: 100
            lineColor: menu.palette_.accent; alertColor: menu.palette_.danger; warnAt: 85
        }
    }

    // La temperatura del procesador y de los demás sensores (si el equipo los informa).
    Text {
        visible: menu.stats.temperature !== null || menu.stats.gpuTemperature !== null || menu.stats.temperatures.length > 0
        topPadding: 4
        text: Tr.t("stats-temperature-title")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    UsageBar {
        visible: menu.stats.temperature !== null
        palette_: menu.palette_
        label: Tr.t("stats-temperature-cpu")
        valueText: Math.round(menu.stats.temperature) + " °C"
        percent: menu.stats.temperature === null ? 0 : Math.min(100, Math.round(menu.stats.temperature))
        warnAt: 85
    }
    UsageBar {
        visible: menu.stats.gpuTemperature !== null
        palette_: menu.palette_
        label: Tr.t("stats-temperature-gpu")
        valueText: Math.round(menu.stats.gpuTemperature) + " °C"
        percent: menu.stats.gpuTemperature === null ? 0 : Math.min(100, Math.round(menu.stats.gpuTemperature))
        warnAt: 85
    }
    Flow {
        width: parent.width
        spacing: 12
        Repeater {
            // Los demás sensores, sin repetir el del procesador y con nombre (unos pocos).
            model: menu.stats.temperatures.filter(s => s.celsius !== menu.stats.temperature && s.celsius !== menu.stats.gpuTemperature && s.label !== "").slice(0, 6)
            delegate: Text {
                required property var modelData
                text: modelData.chip + " " + modelData.label + " " + Math.round(modelData.celsius) + "°"
                color: modelData.celsius >= 85 ? menu.palette_.danger : menu.palette_.dim
                font { family: Fonts.family; pixelSize: 10 }
            }
        }
    }

    // Los procesos que más usan: solo se piden mientras el panel está abierto.
    Text {
        visible: menu.stats.processes.cpu.length > 0
        topPadding: 4
        text: Tr.t("stats-top-cpu")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    Repeater {
        model: menu.stats.processes.cpu
        delegate: Item {
            required property var modelData
            width: parent ? parent.width : 0
            height: 16
            Text {
                anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                width: parent.width - 80
                text: parent.modelData.name
                elide: Text.ElideRight
                color: menu.palette_.text
                font { family: Fonts.family; pixelSize: 11 }
            }
            Text {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                text: parent.modelData.cpu_percent.toFixed(1) + " %"
                color: menu.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
        }
    }
    Text {
        visible: menu.stats.processes.memory.length > 0
        topPadding: 4
        text: Tr.t("stats-top-memory")
        color: menu.palette_.accent
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }
    Repeater {
        model: menu.stats.processes.memory
        delegate: Item {
            required property var modelData
            width: parent ? parent.width : 0
            height: 16
            Text {
                anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                width: parent.width - 100
                text: parent.modelData.name
                elide: Text.ElideRight
                color: menu.palette_.text
                font { family: Fonts.family; pixelSize: 11 }
            }
            Text {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                text: parent.modelData.memory_kb >= 1048576 ? Tr.t("stats-size-gib", { size: menu.gib(parent.modelData.memory_kb) })
                    : Tr.t("stats-size-mib", { size: Math.round(parent.modelData.memory_kb / 1024) })
                color: menu.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
        }
    }
}
