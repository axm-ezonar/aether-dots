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

    visible: Config.barEnabled && Config.isModuleVisible("dynamic_island") && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-island"
    WlrLayershell.layer: WlrLayer.Overlay
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true }

    readonly property color islandAccent: Config.moduleAccent("dynamic_island", Colors.accent)
    readonly property bool expanded: ShellState.islandExpanded
    readonly property int topOffset: (Config.barFloating && !Tokens.sharp) ? (Config.barMargin + Tokens.s1) : Tokens.s1

    margins.top: topOffset
    implicitWidth: expanded ? 432 : (ShellState.isRecording ? 188 : (ShellState.islandNoticeActive ? 296 : (MediaService.hasPlayer ? 248 : 148)))
    implicitHeight: expanded ? (MediaService.hasPlayer ? (MediaService.length > 0 ? 188 : 148) : 124) : 32

    Behavior on implicitWidth {
        enabled: Motion.enabled
        NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
    }
    Behavior on implicitHeight {
        enabled: Motion.enabled
        NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
    }

    Surface {
        anchors.fill: parent
        elevation: root.expanded ? 2 : 1
        radius: root.expanded ? Tokens.radiusOuter : Tokens.radiusPill
        borderAccent: ShellState.isRecording
            ? Colors.alpha(Colors.danger, 0.75)
            : (ShellState.gameMode ? Colors.alpha(Colors.danger, 0.6) : (root.expanded ? Colors.alpha(root.islandAccent, 0.35) : "transparent"))

        Behavior on radius { enabled: Motion.enabled; NumberAnimation { duration: Motion.fast } }

        HoverHandler {
            onHoveredChanged: {
                if (hovered) collapseTimer.stop();
                else if (ShellState.islandExpanded) collapseTimer.restart();
            }
        }

        Timer { id: collapseTimer; interval: 600; onTriggered: ShellState.islandExpanded = false }

        Item {
            anchors.fill: parent
            visible: !root.expanded
            opacity: root.expanded ? 0 : 1
            Behavior on opacity { enabled: Motion.enabled; NumberAnimation { duration: Motion.fast } }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: ShellState.islandExpanded = true
            }

            // Live Recording indicator
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Tokens.s3
                anchors.rightMargin: Tokens.s2
                spacing: Tokens.s2
                visible: ShellState.isRecording

                Rectangle {
                    Layout.preferredWidth: 8; Layout.preferredHeight: 8; radius: 4
                    color: Colors.danger
                    SequentialAnimation on opacity {
                        loops: Animation.Infinite
                        running: ShellState.isRecording && !ShellState.gameMode
                        NumberAnimation { to: 0.25; duration: 550 }
                        NumberAnimation { to: 1.0; duration: 550 }
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: "REC " + MediaService.formatTime(ShellState.recordingSeconds)
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Bold
                    font.features: Tokens.tabularFeatures
                    color: Colors.danger
                }

                PillButton {
                    text: "Stop"
                    active: true
                    accent: Colors.danger
                    compact: true
                    minHeight: 22
                    onClicked: stopRecProc.running = true
                }
            }

            // Notification pulse
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Tokens.s3
                anchors.rightMargin: Tokens.s3
                spacing: Tokens.s2
                visible: !ShellState.isRecording && ShellState.islandNoticeActive

                Icon { name: "notifications"; size: Tokens.iconSm; filled: true; color: root.islandAccent }
                Text {
                    Layout.fillWidth: true
                    text: ShellState.islandNoticeTitle + (ShellState.islandNoticeBody ? " — " + ShellState.islandNoticeBody : "")
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.Medium
                    color: Colors.fgPrimary; elide: Text.ElideRight
                }
            }

            // Active media compact pill
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Tokens.s2
                anchors.rightMargin: Tokens.s3
                spacing: Tokens.s2
                visible: !ShellState.isRecording && !ShellState.islandNoticeActive && MediaService.hasPlayer

                Rectangle {
                    Layout.preferredWidth: 20; Layout.preferredHeight: 20; radius: 10
                    color: Colors.accentContainer; clip: true
                    Image { anchors.fill: parent; source: MediaService.artUrl; fillMode: Image.PreserveAspectCrop; visible: MediaService.artUrl !== "" }
                    Icon { anchors.centerIn: parent; visible: MediaService.artUrl === ""; name: "music_note"; size: 13; color: Colors.fgOnAccentContainer }
                }

                Text {
                    Layout.fillWidth: true
                    text: MediaService.title
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.Medium
                    color: Colors.fgPrimary; elide: Text.ElideRight
                }

                Icon {
                    name: MediaService.isPlaying ? "pause" : "play_arrow"
                    size: Tokens.iconSm
                    color: root.islandAccent
                    MouseArea { anchors.fill: parent; anchors.margins: -4; cursorShape: Qt.PointingHandCursor; onClicked: MediaService.togglePlay() }
                }
            }

            // Ambient idle pill
            RowLayout {
                anchors.centerIn: parent
                spacing: Tokens.s2
                visible: !ShellState.isRecording && !ShellState.islandNoticeActive && !MediaService.hasPlayer

                Icon {
                    name: ShellState.gameMode ? "sports_esports" : (ShellState.focusMode ? "center_focus_strong" : (SystemService.weather.icon || "partly_cloudy_day"))
                    size: Tokens.iconSm
                    color: ShellState.gameMode ? Colors.danger : root.islandAccent
                }

                Text {
                    text: ShellState.gameMode ? "GAME" : (ShellState.focusMode ? "FOCUS" : (SystemService.weather.ok ? (SystemService.weather.temp + "°C") : "Aether"))
                    font.family: ShellState.gameMode || ShellState.focusMode ? Tokens.fontMono : Tokens.fontSans
                    font.pixelSize: Tokens.textSm
                    font.weight: Font.Medium
                    font.features: Tokens.tabularFeatures
                    color: ShellState.gameMode ? Colors.danger : Colors.fgPrimary
                }
            }
        }

        IslandExpanded {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            visible: root.expanded
            opacity: root.expanded ? 1 : 0
            accent: root.islandAccent
            active: root.expanded
            Behavior on opacity { enabled: Motion.enabled; NumberAnimation { duration: Motion.fast } }
        }
    }

    Process {
        id: stopRecProc
        command: ["aether", "ipc", "record", "toggle"]
        onExited: SystemService.syncRecordingStatus()
    }
}
