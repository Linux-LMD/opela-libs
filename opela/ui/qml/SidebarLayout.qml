import QtQuick
import Opela.Style

// Disposition « navigation à gauche, page à droite ». Les enfants remplissent le corps de la page.
Item {
    id: root
    property var sections: []
    readonly property string currentSection: sections[sidebar.currentIndex] ?? ""
    default property alias content: body.data

    Sidebar {
        id: sidebar
        anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
        width: implicitWidth
        focus: true
        model: root.sections
    }

    Text {
        id: header
        anchors { top: parent.top; left: sidebar.right; right: parent.right; margins: Theme.spacing * 2 }
        text: root.currentSection
        color: Theme.text
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSizeTitle
        font.bold: true
        elide: Text.ElideRight
    }

    Item {
        id: body
        anchors {
            top: header.bottom
            bottom: parent.bottom
            left: sidebar.right
            right: parent.right
            margins: Theme.spacing * 2
        }
    }
}
