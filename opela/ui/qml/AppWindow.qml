import QtQuick
import Opela.Style

// Fenêtre de base des applications Opela. Ctrl+Q (par défaut) ferme l'application.
Window {
    property string quitShortcut: "Ctrl+Q"

    width: 960
    height: 600
    minimumWidth: 480
    minimumHeight: 320
    visible: true
    color: Theme.background

    Shortcut {
        sequence: quitShortcut
        onActivated: Qt.quit()
    }
}
