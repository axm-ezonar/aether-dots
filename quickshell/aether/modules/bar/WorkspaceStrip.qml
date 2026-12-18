import QtQuick
import QtQuick.Layouts
import Quickshell.Hyprland
import "../../theme"
import "../../services"
import "../../components"

RowLayout {
    id: root

    property color accent: Config.moduleAccent("workspaces", Palette.accent)
    property int draggedWsId: -1

    spacing: Tokens.s1

    function switchWs(target: string) {
        if (Hyprland.usingLua) Hyprland.dispatch('hl.dsp.focus({ workspace = "' + target + '" })');
        else Hyprland.dispatch("workspace " + target);
    }

    function moveWinToWs(target: string) {
        if (Hyprland.usingLua) Hyprland.dispatch('hl.dsp.window.move({ workspace = "' + target + '", silent = true })');
        else Hyprland.dispatch("movetoworkspacesilent " + target);
    }

    readonly property var workspaceList: {
        const list = [];
        const occupied = {};
        const wsVals = Hyprland.workspaces.values || [];
        let maxId = 5;
        for (let i = 0; i < wsVals.length; i++) {
            const w = wsVals[i];
            if (w && w.id > 0) {
                occupied[w.id] = w;
                if (w.id > maxId) maxId = w.id;
            }
        }
        maxId = Math.min(10, maxId);
        for (let id = 1; id <= maxId; id++) {
            list.push({ id: id, ws: occupied[id] || null });
        }
        return list;
    }

    Repeater {
        model: root.workspaceList
        delegate: Rectangle {
            id: pill
            required property var modelData
            readonly property int wsId: modelData.id
            readonly property var wsObj: modelData.ws
            readonly property bool focused: Hyprland.focusedWorkspace && Hyprland.focusedWorkspace.id === wsId
            readonly property var tls: (wsObj && wsObj.toplevels && wsObj.toplevels.values) ? wsObj.toplevels.values : []
            readonly property bool occupied: tls.length > 0
            readonly property bool urgent: wsObj ? Boolean(wsObj.urgent) : false

            implicitHeight: 24
            implicitWidth: Math.max(focused ? 32 : 24, row.implicitWidth + Tokens.s3)
            radius: Tokens.radiusPill
            color: {
                if (drop.containsDrag) return Palette.alpha(Palette.tertiary, 0.55);
                if (urgent) return Palette.danger;
                if (focused) return root.accent;
                if (occupied) return Palette.surfaceInteractive;
                return mouse.containsMouse ? Palette.surfaceHover : "transparent";
            }

            Behavior on implicitWidth {
                enabled: Motion.enabled
                NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
            }
            Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

            RowLayout {
                id: row
                anchors.centerIn: parent
                spacing: Tokens.s1

                Text {
                    text: String(pill.wsId)
                    font.family: Tokens.fontMono
                    font.pixelSize: Tokens.textXs
                    font.weight: pill.focused ? Font.Bold : Font.Medium
                    font.features: Tokens.tabularFeatures
                    color: pill.focused ? Palette.fgOnAccent : (pill.occupied ? Palette.fgPrimary : Palette.fgMuted)
                }

                Repeater {
                    model: pill.tls.slice(0, 3)
                    delegate: AppIcon {
                        required property var modelData
                        size: 13
                        appId: (modelData && modelData.wayland && modelData.wayland.appId) ? modelData.wayland.appId : ""
                    }
                }
            }

            Drag.active: mouse.drag.active
            Drag.keys: ["aether-ws"]

            DropArea {
                id: drop
                anchors.fill: parent
                keys: ["aether-ws"]
                onDropped: {
                    if (root.draggedWsId > 0 && root.draggedWsId !== pill.wsId) {
                        root.moveWinToWs(String(pill.wsId));
                    }
                    root.draggedWsId = -1;
                }
            }

            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                drag.target: pill.occupied ? ghost : null
                onPressed: root.draggedWsId = pill.wsId
                onClicked: root.switchWs(String(pill.wsId))
                onWheel: ev => root.switchWs(ev.angleDelta.y > 0 ? "e-1" : "e+1")
            }

            Item { id: ghost; width: 1; height: 1 }
        }
    }
}
