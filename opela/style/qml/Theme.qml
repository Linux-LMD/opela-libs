pragma Singleton
import QtQuick

// Design tokens d'Opela, partagés par le shell et les applications.
// « dark » et « accentKey » sont réglés par le shell d'après les réglages du bureau
// (apps/shell/qml/ShellAppearance.qml) ; les applications gardent les valeurs par défaut.
QtObject {
    property bool dark: true
    property string accentKey: "blue"

    // Accents proposés : « onLight » sur fond clair, « onDark » sur fond sombre ou fond d'écran.
    readonly property var accents: [
        { key: "blue",     label: "Bleu",     onLight: "#2563D9", onDark: "#7c9cff" },
        { key: "green",    label: "Vert",     onLight: "#0E8A6A", onDark: "#5ad1a6" },
        { key: "orange",   label: "Orange",   onLight: "#D2451E", onDark: "#f5935b" },
        { key: "purple",   label: "Violet",   onLight: "#7A3FC4", onDark: "#b794f4" },
        { key: "pink",     label: "Rose",     onLight: "#B5246B", onDark: "#ef7fb4" },
        { key: "graphite", label: "Graphite", onLight: "#5B6270", onDark: "#aab1c4" }
    ]
    // Accent choisi, ou le premier si la clé est inconnue.
    readonly property var chosenAccent: accents.find(a => a.key === accentKey) ?? accents[0]

    // Fenêtres d'application (opaques)
    readonly property color background: dark ? "#141826" : "#FAFAFB"
    readonly property color sidebar: dark ? "#1c2030" : "#F1F2F5"

    // Fonds d'écran (dégradés) proposés par Paramètres ; le premier est le fond par défaut.
    readonly property var wallpapers: [
        { key: "nuit",   label: "Nuit",   top: "#1b1f3b", bottom: "#0d1117" },
        { key: "ocean",  label: "Océan",  top: "#0f4c75", bottom: "#0a1a2f" },
        { key: "foret",  label: "Forêt",  top: "#1e4d3a", bottom: "#0b1a14" },
        { key: "aurore", label: "Aurore", top: "#5b2a6e", bottom: "#1a1030" }
    ]
    // Fond correspondant à la clé enregistrée, ou le fond par défaut si elle est inconnue.
    function wallpaper(key) {
        return wallpapers.find(w => w.key === key) ?? wallpapers[0]
    }

    // Surfaces
    readonly property color surface: dark ? "#cc1c2030" : "#F1F2F5"         // translucide en sombre
    readonly property color surfaceHover: dark ? "#33ffffff" : "#14000000"
    readonly property color surfaceSelected: Qt.alpha(accent, 0.2)
    readonly property color border: dark ? "#22ffffff" : "#C9CED6"

    // Texte
    readonly property color text: dark ? "#f2f4f8" : "#1A1D23"
    readonly property color textMuted: dark ? "#aab1c4" : "#5B6270"

    // Accent
    readonly property color accent: dark ? chosenAccent.onDark : chosenAccent.onLight

    // Sur le fond d'écran, toujours foncé quel que soit le thème
    readonly property color wallpaperText: "#f2f4f8"
    readonly property color wallpaperHover: "#33ffffff"
    readonly property color wallpaperAccent: chosenAccent.onDark
    readonly property color wallpaperSelected: Qt.alpha(wallpaperAccent, 0.2)

    // Formes & espacements
    readonly property int radius: 14
    readonly property int spacing: 12
    readonly property int panelHeight: 48

    // Typographie
    readonly property string fontFamily: "Inter"
    readonly property int fontSizeTitle: 20
    readonly property int fontSizeBody: 14
    readonly property int fontSizeSmall: 12
}
