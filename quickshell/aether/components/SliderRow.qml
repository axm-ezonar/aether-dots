import QtQuick
import QtQuick.Layouts
import "../theme"

ColumnLayout {
    id: root

    property string label: ""
    property string valueText: ""
    property string icon: ""
    property real value: 0.5
    property real from: 0.0
    property real to: 1.0
    property color accent: Palette.accent
    property bool liveUpdate: true

    signal moved(real newValue)
    signal releasedValue(real newValue)

    Layout.fillWidth: true
    spacing: Tokens.s1

    readonly property real norm: {
        const span = to - from;
        return span <= 0 ? 0 : Math.max(0, Math.min(1, (value - from) / span));
    }

    RowLayout {
        visible: root.label !== "" || root.valueText !== ""
        Layout.fillWidth: true
        spacing: Tokens.s2

        Icon {
            visible: root.icon !== ""
            name: root.icon
            size: Tokens.iconSm
            color: root.accent
        }

        Text {
            visible: root.label !== ""
            text: root.label
            font.family: Tokens.fontSans
            font.pixelSize: Tokens.textSm
            font.weight: Font.Medium
            color: Palette.fgPrimary
            elide: Text.ElideRight
            Layout.fillWidth: true
        }

        Text {
            visible: root.valueText !== ""
            text: root.valueText
            font.family: Tokens.fontMono
            font.pixelSize: Tokens.textXs
            font.weight: Font.Medium
            font.features: Tokens.tabularFeatures
            color: Palette.fgMuted
        }
    }

    Item {
        id: trackWrap
        Layout.fillWidth: true
        Layout.preferredHeight: 24

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: dragArea.pressed || dragArea.containsMouse ? 8 : 6
            radius: height / 2
            color: Palette.surfaceInteractive
            Behavior on height { enabled: Motion.enabled; NumberAnimation { duration: 100 } }

            Rectangle {
                width: Math.max(height, parent.width * root.norm)
                height: parent.height
                radius: parent.radius
                color: root.accent
                Behavior on width { enabled: !dragArea.pressed && Motion.enabled; NumberAnimation { duration: 110; easing.type: Easing.OutCubic } }
            }
        }

        Rectangle {
            width: dragArea.pressed ? 18 : (dragArea.containsMouse ? 16 : 14)
            height: width
            radius: width / 2
            anchors.verticalCenter: parent.verticalCenter
            x: Math.max(0, Math.min(parent.width - width, root.norm * parent.width - width / 2))
            color: Palette.fgOnAccent
            border.width: 2
            border.color: root.accent

            Behavior on width { enabled: Motion.enabled; NumberAnimation { duration: 100 } }
            Behavior on x { enabled: !dragArea.pressed && Motion.enabled; NumberAnimation { duration: 110; easing.type: Easing.OutCubic } }
        }

        function setFromX(px: real) {
            const ratio = Math.max(0, Math.min(1, px / Math.max(1, width)));
            const nv = root.from + ratio * (root.to - root.from);
            root.value = nv;
            if (root.liveUpdate) root.moved(nv);
        }

        MouseArea {
            id: dragArea
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onPressed: ev => trackWrap.setFromX(ev.x)
            onPositionChanged: ev => { if (pressed) trackWrap.setFromX(ev.x); }
            onReleased: root.releasedValue(root.value)
            onWheel: ev => {
                const step = (root.to - root.from) * 0.05;
                const nv = Math.max(root.from, Math.min(root.to, root.value + (ev.angleDelta.y > 0 ? step : -step)));
                root.value = nv;
                root.moved(nv);
                root.releasedValue(nv);
            }
        }
    }
}
