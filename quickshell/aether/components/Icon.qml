import QtQuick
import "../theme"

Text {
    id: root

    required property string name
    property int size: Tokens.iconMd
    property bool filled: false
    property int weight: 400

    text: name
    font.family: Tokens.fontIcons
    font.pixelSize: size
    font.variableAxes: ({ "FILL": filled ? 1 : 0, "wght": weight, "GRAD": 0, "opsz": size })
    color: Palette.fgPrimary
    horizontalAlignment: Text.AlignHCenter
    verticalAlignment: Text.AlignVCenter
    renderType: Text.NativeRendering
    implicitWidth: size
    implicitHeight: size
}
