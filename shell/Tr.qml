// Los idiomas de la UI (ADR 0002). En el QML no hay textos: solo ids de mensajes Fluent.
//
//   Tr.t("common-cancel")                        → «Cancelar» / «Cancel»
//   Tr.t("foodie-bar-working", { count: 3 })     → con argumentos (los números eligen el plural)
//
// Los mensajes salen de i18n/<locale>/*.ftl, compilados a i18n/catalogs.js (tools/i18n-export.sh).
// Lo que falta en el idioma elegido cae a `en` y, si tampoco está, se ve el id.
//
// El idioma sale de `language` en la configuración (shell.qml lo copia a `setting`): `auto` sigue al
// sistema. Como `t()` lee `lang`, todo texto que la use se vuelve a calcular solo al cambiar de idioma.
// Para derecha a izquierda, las ventanas usan `LayoutMirroring.enabled: Tr.rtl`.
pragma Singleton
import QtQuick
import "i18n/catalogs.js" as Catalogs

QtObject {
    id: root

    property string setting: "auto"
    // Los idiomas del sistema según Qt (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`).
    readonly property var systemLanguages: {
        const l = Qt.locale();
        return l.uiLanguages && l.uiLanguages.length > 0 ? l.uiLanguages : [l.name];
    }
    // El idioma que se usa: un código de `available` (`es`, `en`, `en-XA`…).
    readonly property string lang: Catalogs.resolve(setting, systemLanguages)
    readonly property bool rtl: Catalogs.isRtl(lang)
    // Para fechas, números y nombres de meses y días en el idioma elegido.
    readonly property var locale: Qt.locale(lang === Catalogs.PSEUDO ? "en_US" : lang.replace("-", "_"))
    // Los idiomas que hay, con su nombre en su propio idioma: [{ code, name, rtl }].
    readonly property var languages: Catalogs.languages()

    function t(id, args) {
        return Catalogs.format(lang, id, args || {});
    }

    function has(id) {
        return Catalogs.has(lang, id);
    }
}
