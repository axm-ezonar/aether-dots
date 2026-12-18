import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    visible: Config.dockEnabled && Config.pluginEnabled("dock") && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-dock"
    WlrLayershell.layer: WlrLayer.Top
    exclusiveZone: 0
    color: "transparent"

    anchors { bottom: true }
    margins.bottom: Tokens.s2

    property bool revealed: !Config.dockAutohide
    property real mouseDockX: -999
    property int dragSourceIdx: -1

    readonly property bool dockVisible: (!Config.dockAutohide && !ShellState.isFullscreen && !ShellState.focusMode) || revealed

    readonly property var dockItems: {
        const pinned = Config.dockPinnedApps || [];
        const tls = ToplevelManager.toplevels.values || [];
        const map = {};
        const order = [];

        for (let i = 0; i < pinned.length; i++) {
            const id = pinned[i];
            const k = id.toLowerCase();
            map[k] = { appId: id, pinned: true, running: false, activated: false, toplevel: null, pinIndex: i };
            order.push(k);
        }
        for (let j = 0; j < tls.length; j++) {
            const tl = tls[j];
            if (!tl || !tl.appId) continue;
            const k = tl.appId.toLowerCase();
            if (map[k]) {
                map[k].running = true;
                if (tl.activated) map[k].activated = true;
                if (!map[k].toplevel || tl.activated) map[k].toplevel = tl;
            } else {
                map[k] = { appId: tl.appId, pinned: false, running: true, activated: Boolean(tl.activated), toplevel: tl, pinIndex: -1 };
                order.push(k);
            }
        }
        return order.map(k => map[k]);
    }

    implicitWidth: Math.max(200, dockRow.implicitWidth + Tokens.s8)
    implicitHeight: Config.dockHeight + Tokens.s6

    MouseArea {
        anchors { bottom: parent.bottom; left: parent.left; right: parent.right }
        height: 8
        visible: !root.dockVisible
        hoverEnabled: true
        onEntered: { hideTimer.stop(); root.revealed = true; }
    }

    Surface {
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.dockVisible ? (parent.height - height) : (parent.height + Tokens.s4)
        width: dockRow.implicitWidth + Tokens.s6
        height: Config.dockHeight
        elevation: 1
        radius: Tokens.radiusOuter

        Behavior on y {
            enabled: Motion.enabled
            NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            acceptedButtons: Qt.NoButton
            onEntered: { hideTimer.stop(); root.revealed = true; }
            onPositionChanged: ev => root.mouseDockX = ev.x
            onExited: {
                root.mouseDockX = -999;
                if (Config.dockAutohide || ShellState.isFullscreen || ShellState.focusMode) hideTimer.restart();
            }
        }

        RowLayout {
            id: dockRow
            anchors.centerIn: parent
            spacing: Tokens.s2

            Repeater {
                model: root.dockItems
                delegate: Item {
                    id: slot
                    required property var modelData
                    required property int index

                    readonly property real centerX: x + width / 2 + Tokens.s3
                    readonly property real dist: Math.abs(root.mouseDockX - centerX)
                    readonly property real mag: {
                        if (root.mouseDockX < 0 || ShellState.gameMode) return 1.0;
                        const radius = 84.0;
                        if (dist > radius) return 1.0;
                        const norm = (1.0 + Math.cos(Math.PI * dist / radius)) * 0.5;
                        return 1.0 + norm * (Config.dockMagnification - 1.0);
                    }

                    implicitWidth: Config.dockIconSize + Tokens.s2
                    implicitHeight: Config.dockIconSize + Tokens.s2

                    Item {
                        anchors.horizontalCenter: parent.horizontalCenter
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: Tokens.s1 + (slot.mag - 1.0) * 24
                        width: Config.dockIconSize
                        height: Config.dockIconSize
                        scale: slot.mag

                        Behavior on scale { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                        Behavior on anchors.bottomMargin { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }

                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: -3
                            radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s2)
                            color: slot.modelData.activated ? Palette.alpha(Palette.accent, 0.20) : (itemMouse.containsMouse ? Palette.surfaceHover : "transparent")
                            border.width: slot.modelData.activated ? 1 : 0
                            border.color: Palette.alpha(Palette.accent, 0.45)
                        }

                        AppIcon {
                            anchors.centerIn: parent
                            size: Config.dockIconSize - 4
                            appId: slot.modelData.appId
                        }
                    }

                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        anchors.bottom: parent.bottom
                        width: slot.modelData.activated ? 14 : (slot.modelData.running ? 5 : 0)
                        height: 3
                        radius: 2
                        color: slot.modelData.activated ? Palette.accent : Palette.fgMuted
                        visible: slot.modelData.running
                        Behavior on width { enabled: Motion.enabled; NumberAnimation { duration: Motion.fast } }
                    }

                    DropArea {
                        anchors.fill: parent
                        keys: ["aether-dock"]
                        onDropped: {
                            if (root.dragSourceIdx >= 0 && slot.modelData.pinIndex >= 0 && root.dragSourceIdx !== slot.modelData.pinIndex) {
                                const arr = (Config.dockPinnedApps || []).slice();
                                const moved = arr.splice(root.dragSourceIdx, 1)[0];
                                arr.splice(slot.modelData.pinIndex, 0, moved);
                                Config.setValue("dock.pinned_apps", arr);
                            }
                            root.dragSourceIdx = -1;
                        }
                    }

                    Drag.active: itemMouse.drag.active
                    Drag.keys: ["aether-dock"]

                    MouseArea {
                        id: itemMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        drag.target: slot.modelData.pinned ? ghost : null
                        onEntered: root.mouseDockX = slot.centerX
                        onPressed: if (slot.modelData.pinned) root.dragSourceIdx = slot.modelData.pinIndex
                        onClicked: ev => {
                            if (ev.button === Qt.RightButton) {
                                const arr = (Config.dockPinnedApps || []).slice();
                                const idx = arr.findIndex(x => x.toLowerCase() === slot.modelData.appId.toLowerCase());
                                if (idx >= 0) arr.splice(idx, 1);
                                else arr.push(slot.modelData.appId);
                                Config.setValue("dock.pinned_apps", arr);
                            } else if (slot.modelData.toplevel) {
                                slot.modelData.toplevel.activate();
                            } else {
                                root.launchApp(slot.modelData.appId);
                            }
                        }
                    }

                    Item { id: ghost; width: 1; height: 1 }
                }
            }
        }
    }

    function launchApp(appId: string) {
        const entry = DesktopEntries.heuristicLookup(appId);
        if (entry) entry.execute();
        else launchProc.exec(["setsid", "-f", "sh", "-c", appId]);
    }

    Process { id: launchProc }
    Timer { id: hideTimer; interval: 600; onTriggered: root.revealed = false }
}
