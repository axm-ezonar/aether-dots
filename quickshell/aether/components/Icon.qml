import QtQuick
import "../theme"

Item {
    id: root

    required property string name
    property int size: Tokens.iconMd
    property bool filled: false
    property int weight: 400
    property color color: Palette.fgPrimary

    implicitWidth: size
    implicitHeight: size

    Text {
        anchors.centerIn: parent
        text: root.name
        font.family: Tokens.fontIcons
        font.pixelSize: root.size
        font.variableAxes: ({ "FILL": root.filled ? 1 : 0, "wght": root.weight, "GRAD": 0, "opsz": root.size })
        color: root.color
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        renderType: Text.NativeRendering
    }
}
