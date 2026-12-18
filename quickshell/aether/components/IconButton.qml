import QtQuick
import "../theme"

Rectangle {
    id: root

    required property string icon
    property bool active: false
    property bool filled: active
    property color accent: Palette.accent
    property int buttonSize: Tokens.touchTarget
    property int iconSize: Tokens.iconMd

    signal clicked()
    signal rightClicked()

    implicitWidth: buttonSize
    implicitHeight: buttonSize
    radius: Tokens.radiusControl

    color: {
        if (active) return mouse.containsMouse ? Qt.lighter(accent, 1.06) : accent;
        if (mouse.pressed) return Palette.alpha(accent, 0.22);
        if (mouse.containsMouse) return Palette.surfaceHover;
        return Palette.surfaceInteractive;
    }
    border.width: 1
    border.color: active ? Palette.alpha(accent, 0.7) : Palette.borderHairline

    scale: mouse.pressed ? 0.95 : 1.0
    Behavior on scale { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
    Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

    Icon {
        anchors.centerIn: parent
        name: root.icon
        size: root.iconSize
        filled: root.filled
        color: root.active ? Palette.fgOnAccent : Palette.fgPrimary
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
