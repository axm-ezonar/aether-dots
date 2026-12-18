pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../theme"
import "../services"

RowLayout {
    id: root

    property int barCount: 24
    property color barColor: Palette.accent
    property color barColorTop: Palette.tertiary
    property bool active: true

    spacing: 3
    implicitHeight: 32

    Repeater {
        model: root.barCount
        delegate: Item {
            required property int index
            Layout.fillWidth: true
            Layout.fillHeight: true

            readonly property real level: {
                if (!root.active || ShellState.cullEffects || !MediaService.bars || index >= MediaService.bars.length) return 0.08;
                return Math.max(0.08, Math.min(1.0, MediaService.bars[index]));
            }

            Rectangle {
                anchors.bottom: parent.bottom
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.max(3, parent.width)
                height: Math.max(3, parent.height * parent.level)
                radius: width / 2
                gradient: Gradient {
                    GradientStop { position: 0.0; color: root.barColorTop }
                    GradientStop { position: 1.0; color: root.barColor }
                }
                Behavior on height { enabled: Motion.enabled && root.active; NumberAnimation { duration: 48; easing.type: Easing.OutQuad } }
            }
        }
    }
}
