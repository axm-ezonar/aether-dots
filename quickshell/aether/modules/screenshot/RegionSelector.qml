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

    visible: ShellState.regionSelectorOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-region"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: visible ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property bool dragging: false
    property real startX: 0
    property real startY: 0
    property real curX: 0
    property real curY: 0
    property bool editAfter: false
    property bool recordMode: false

    readonly property int selX: Math.round(Math.min(startX, curX))
    readonly property int selY: Math.round(Math.min(startY, curY))
    readonly property int selW: Math.round(Math.abs(curX - startX))
    readonly property int selH: Math.round(Math.abs(curY - startY))

    function initOpen() {
        dragging = false;
        editAfter = ShellState.regionSelectorMode === "screenshot-edit" || ShellState.regionSelectorMode === "--edit";
        recordMode = ShellState.regionSelectorMode === "record";
        keyCatcher.forceActiveFocus();
    }

    onVisibleChanged: if (visible) initOpen()
    Component.onCompleted: if (visible) initOpen()

    function capture(kind: string, geom: string) {
        ShellState.regionSelectorOpen = false;
        captureDelay.capKind = kind;
        captureDelay.capGeom = geom;
        captureDelay.start();
    }

    Timer {
        id: captureDelay
        interval: 150
        property string capKind: "full"
        property string capGeom: ""
        onTriggered: {
            if (root.recordMode) {
                const args = ["python3", Config.shellDir + "/tools/aether-screenshot.py", "record", "toggle"];
                if (capGeom) args.push("--geom", capGeom);
                capProc.exec(args);
            } else {
                const args = ["python3", Config.shellDir + "/tools/aether-screenshot.py", capKind];
                if (capGeom) args.push("--geom", capGeom);
                if (root.editAfter) args.push("--edit");
                capProc.exec(args);
            }
        }
    }

    Item {
        id: keyCatcher
        anchors.fill: parent
        focus: root.visible
        Keys.onEscapePressed: ShellState.regionSelectorOpen = false
    }

    Rectangle { visible: !root.dragging; anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.36) }
    Rectangle { visible: root.dragging; x: 0; y: 0; width: parent.width; height: root.selY; color: Qt.rgba(0, 0, 0, 0.44) }
    Rectangle { visible: root.dragging; x: 0; y: root.selY + root.selH; width: parent.width; height: parent.height - (root.selY + root.selH); color: Qt.rgba(0, 0, 0, 0.44) }
    Rectangle { visible: root.dragging; x: 0; y: root.selY; width: root.selX; height: root.selH; color: Qt.rgba(0, 0, 0, 0.44) }
    Rectangle { visible: root.dragging; x: root.selX + root.selW; y: root.selY; width: parent.width - (root.selX + root.selW); height: root.selH; color: Qt.rgba(0, 0, 0, 0.44) }

    Rectangle {
        visible: root.dragging && root.selW > 4 && root.selH > 4
        x: root.selX; y: root.selY; width: root.selW; height: root.selH
        color: "transparent"
        border.width: 2; border.color: root.recordMode ? Palette.danger : Palette.accent

        Surface {
            anchors.bottom: parent.top; anchors.bottomMargin: Tokens.s2
            anchors.left: parent.left
            elevation: 2; radius: Tokens.radiusControl
            implicitWidth: dimTxt.implicitWidth + Tokens.s4; implicitHeight: 24
            Text {
                id: dimTxt; anchors.centerIn: parent
                text: root.selW + " × " + root.selH
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                font.features: Tokens.tabularFeatures; color: Palette.fgPrimary
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.CrossCursor
        onPressed: ev => { root.startX = ev.x; root.startY = ev.y; root.curX = ev.x; root.curY = ev.y; root.dragging = true; }
        onPositionChanged: ev => { if (root.dragging) { root.curX = ev.x; root.curY = ev.y; } }
        onReleased: {
            if (root.dragging && root.selW > 8 && root.selH > 8) {
                root.capture("region", root.selX + "," + root.selY + " " + root.selW + "x" + root.selH);
            }
            root.dragging = false;
        }
    }

    Surface {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Tokens.s6
        elevation: 2
        radius: Tokens.radiusPill
        implicitWidth: barRow.implicitWidth + Tokens.s6
        implicitHeight: 48

        RowLayout {
            id: barRow
            anchors.centerIn: parent
            spacing: Tokens.s2

            Text {
                text: root.recordMode ? "Drag region to record" : "Drag region to capture"
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.Medium
                color: Palette.fgPrimary
            }
            PillButton { icon: "fullscreen"; text: "Full"; compact: true; onClicked: root.capture("full", "") }
            PillButton { icon: "crop_square"; text: "Window"; compact: true; visible: !root.recordMode; onClicked: root.capture("window", "") }
            PillButton { icon: "edit"; text: "Annotate"; compact: true; visible: !root.recordMode; active: root.editAfter; onClicked: root.editAfter = !root.editAfter }
            PillButton { icon: "videocam"; text: "Record"; compact: true; active: root.recordMode; accent: Palette.danger; onClicked: root.recordMode = !root.recordMode }
            IconButton { icon: "close"; buttonSize: 32; onClicked: ShellState.regionSelectorOpen = false }
        }
    }

    Process { id: capProc; onExited: SystemService.syncRecordingStatus() }
}
