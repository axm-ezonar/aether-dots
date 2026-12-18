import QtQuick
import QtQuick.Layouts
import "../theme"

Surface {
    id: root

    property string title: ""
    property string subtitle: ""
    property int contentPadding: Tokens.s4
    default property alias content: bodyCol.data

    elevation: 1
    radius: Tokens.radiusCard
    implicitHeight: outerCol.implicitHeight + contentPadding * 2

    ColumnLayout {
        id: outerCol
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: root.contentPadding
        spacing: Tokens.s3

        ColumnLayout {
            visible: root.title !== "" || root.subtitle !== ""
            Layout.fillWidth: true
            spacing: 2

            Text {
                visible: root.title !== ""
                text: root.title
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textMd
                font.weight: Font.DemiBold
                color: Palette.fgPrimary
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Text {
                visible: root.subtitle !== ""
                text: root.subtitle
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textXs
                color: Palette.fgMuted
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        ColumnLayout {
            id: bodyCol
            Layout.fillWidth: true
            spacing: Tokens.s3
        }
    }
}
