import QtQuick
import Quickshell
import Quickshell.Wayland
import "../services"

Scope {
    id: root

    PanelWindow {
        visible: Config.pluginEnabled("touch_gestures") && Config.touchMode && !ShellState.screenLocked
        WlrLayershell.namespace: "aether-touch-edge"
        WlrLayershell.layer: WlrLayer.Overlay
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        anchors { top: true; left: true; right: true }
        implicitHeight: 4

        MouseArea {
            anchors.fill: parent
            property real startY: 0
            property bool fired: false
            onPressed: ev => { startY = ev.y; fired = false; }
            onPositionChanged: ev => {
                if (!fired && (ev.y - startY) > 24) {
                    fired = true;
                    ShellState.openPanel("dashboard");
                }
            }
        }
    }

    PanelWindow {
        visible: Config.pluginEnabled("touch_gestures") && Config.touchMode && !ShellState.screenLocked
        WlrLayershell.namespace: "aether-touch-edge"
        WlrLayershell.layer: WlrLayer.Overlay
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        anchors { right: true; top: true; bottom: true }
        margins.top: 48
        margins.bottom: 48
        implicitWidth: 6

        MouseArea {
            anchors.fill: parent
            property real startX: 0
            property bool fired: false
            onPressed: ev => { startX = ev.x; fired = false; }
            onPositionChanged: ev => {
                if (!fired && (startX - ev.x) > 24) {
                    fired = true;
                    ShellState.openPanel("controlCenter");
                }
            }
        }
    }
}
