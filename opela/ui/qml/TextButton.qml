import QtQuick
import Opela.Style

// Bouton à libellé. « highlighted » marque le choix courant.
Rectangle {
    id: root
    property alias text: label.text
    property bool highlighted: false
    signal clicked()

    implicitWidth: label.implicitWidth + Theme.spacing * 2
    implicitHeight: 32
    radius: Theme.radius - 6
    opacity: enabled ? 1 : 0.4
    color: highlighted ? Theme.surfaceSelected
         : mouse.containsMouse ? Theme.surfaceHover : "transparent"
    border.width: 1
    border.color: highlighted ? Theme.accent : Theme.border

    Text {
        id: label
        anchors.centerIn: parent
        color: Theme.text
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSizeBody
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: root.clicked()
    }
}
