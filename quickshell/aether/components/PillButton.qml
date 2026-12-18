import QtQuick
import QtQuick.Layouts
import "../theme"

Rectangle {
    id: root

    property string icon: ""
    property string text: ""
    property bool active: false
    property color accent: Colors.accent
    property bool compact: false
    property bool pill: false
    property int minHeight: compact ? 32 : Tokens.touchTarget

    signal clicked()
    signal rightClicked()

    readonly property int padH: compact ? Tokens.s3 : Tokens.s4
    readonly property int iconPx: compact ? Tokens.iconSm : Tokens.iconMd
    readonly property int gapPx: (icon !== "" && text !== "") ? Tokens.s2 : 0

    TextMetrics {
        id: tm
        font.family: Tokens.fontSans
        font.pixelSize: root.compact ? Tokens.textSm : Tokens.textMd
        font.weight: root.active ? Font.DemiBold : Font.Medium
        text: root.text
    }

    implicitHeight: minHeight
    implicitWidth: padH * 2 + (icon !== "" ? iconPx : 0) + gapPx + (text !== "" ? Math.ceil(tm.advanceWidth) + 4 : 0)
    radius: pill ? Tokens.radiusPill : Tokens.radiusControl

    color: {
        if (active) return mouse.containsMouse ? Qt.lighter(accent, 1.06) : accent;
        if (mouse.pressed) return Colors.alpha(accent, 0.22);
        if (mouse.containsMouse) return Colors.surfaceHover;
        return Colors.surfaceInteractive;
    }
    border.width: 1
    border.color: active ? Colors.alpha(accent, 0.65) : Colors.borderHairline

    scale: mouse.pressed ? 0.97 : 1.0
    Behavior on scale { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
    Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: root.padH
        anchors.rightMargin: root.padH
        spacing: root.gapPx

        Icon {
            visible: root.icon !== ""
            Layout.alignment: Qt.AlignVCenter | (root.text === "" ? Qt.AlignHCenter : Qt.AlignLeft)
            name: root.icon
            size: root.iconPx
            filled: root.active
            color: root.active ? Colors.fgOnAccent : root.accent
        }

        Text {
            visible: root.text !== ""
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            horizontalAlignment: root.icon === "" ? Text.AlignHCenter : Text.AlignLeft
            text: root.text
            font.family: Tokens.fontSans
            font.pixelSize: root.compact ? Tokens.textSm : Tokens.textMd
            font.weight: root.active ? Font.DemiBold : Font.Medium
            color: root.active ? Colors.fgOnAccent : Colors.fgPrimary
            elide: Text.ElideRight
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
