import QtQuick
import QtQuick.Layouts
import "../theme"

Rectangle {
    id: root

    property string icon: ""
    property string text: ""
    property bool active: false
    property color accent: Palette.accent
    property bool compact: false
    property bool pill: false
    property int minHeight: compact ? 32 : Tokens.touchTarget

    signal clicked()
    signal rightClicked()

    implicitHeight: minHeight
    implicitWidth: contentRow.implicitWidth + (compact ? Tokens.s4 : Tokens.s5)
    radius: pill ? Tokens.radiusPill : Tokens.radiusControl

    color: {
        if (active) return mouse.containsMouse ? Qt.lighter(accent, 1.06) : accent;
        if (mouse.pressed) return Palette.alpha(accent, 0.22);
        if (mouse.containsMouse) return Palette.surfaceHover;
        return Palette.surfaceInteractive;
    }
    border.width: 1
    border.color: active ? Palette.alpha(accent, 0.65) : Palette.borderHairline

    scale: mouse.pressed ? 0.97 : 1.0
    Behavior on scale { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
    Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

    RowLayout {
        id: contentRow
        anchors.centerIn: parent
        spacing: (root.icon !== "" && root.text !== "") ? Tokens.s2 : 0

        Icon {
            visible: root.icon !== ""
            name: root.icon
            size: root.compact ? Tokens.iconSm : Tokens.iconMd
            filled: root.active
            color: root.active ? Palette.fgOnAccent : root.accent
        }

        Text {
            visible: root.text !== ""
            text: root.text
            font.family: Tokens.fontSans
            font.pixelSize: root.compact ? Tokens.textSm : Tokens.textMd
            font.weight: root.active ? Font.DemiBold : Font.Medium
            color: root.active ? Palette.fgOnAccent : Palette.fgPrimary
            elide: Text.ElideRight
            Layout.maximumWidth: Math.max(40, root.width - (root.compact ? Tokens.s4 : Tokens.s5) - (root.icon !== "" ? Tokens.iconMd + Tokens.s2 : 0))
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: ev => {
            if (ev.button === Qt.RightButton) root.rightClicked();
            else root.clicked();
        }
    }
}
