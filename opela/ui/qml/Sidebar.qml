import QtQuick
import Opela.Style

// Colonne de navigation : liste de libellés, sélection à la souris ou aux flèches.
Rectangle {
    id: root
    property alias model: list.model
    property alias currentIndex: list.currentIndex
    signal activated(int index)   // clic sur une entrée, même déjà courante

    implicitWidth: 220
    color: Theme.sidebar

    ListView {
        id: list
        anchors { fill: parent; margins: Theme.spacing }
        focus: true
        activeFocusOnTab: true
        clip: true
        spacing: 4
        boundsBehavior: Flickable.StopAtBounds

        delegate: Rectangle {
            id: entry
            required property int index
            required property string modelData

            width: ListView.view ? ListView.view.width : 0
            height: 36
            radius: Theme.radius - 4
            color: ListView.isCurrentItem ? Theme.surfaceSelected
                 : mouse.containsMouse ? Theme.surfaceHover : "transparent"

            Text {
                anchors { fill: parent; leftMargin: Theme.spacing; rightMargin: Theme.spacing }
                text: entry.modelData
                color: Theme.text
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSizeBody
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
            }

            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                onClicked: {
                    list.currentIndex = entry.index
                    list.forceActiveFocus()
                    root.activated(entry.index)
                }
            }
        }
    }
}
