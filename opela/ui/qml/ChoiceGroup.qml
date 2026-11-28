import QtQuick
import Opela.Style

// Un réglage à choix unique : un titre et un bouton par option { value, label }.
Column {
    id: root
    property string title
    property var options: []
    property var value
    signal picked(var value)

    spacing: Theme.spacing - 4

    Text {
        text: root.title
        color: Theme.textMuted
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSizeBody
    }

    Flow {
        width: root.width
        spacing: 8

        Repeater {
            model: root.options
            delegate: TextButton {
                required property var modelData
                text: modelData.label
                highlighted: root.value === modelData.value
                onClicked: root.picked(modelData.value)
            }
        }
    }
}
