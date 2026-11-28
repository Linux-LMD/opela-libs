import QtQuick
import Opela.Style

// Message centré pour une vue sans contenu. La largeur est à fixer par le parent.
Column {
    id: root
    property alias title: heading.text
    property alias description: details.text

    spacing: Theme.spacing

    Text {
        id: heading
        width: root.width
        color: Theme.text
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSizeTitle
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
    }

    Text {
        id: details
        width: root.width
        color: Theme.textMuted
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSizeBody
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
    }
}
