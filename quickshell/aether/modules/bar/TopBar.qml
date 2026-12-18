import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    visible: Config.barEnabled && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-bar"
    WlrLayershell.layer: WlrLayer.Top
    color: "transparent"

    anchors { top: true; left: true; right: true }

    property bool revealHovered: false
    readonly property bool barShown: !Config.barAutohide || revealHovered || ShellState.anyPopupOpen
    readonly property int gapTop: (Config.barFloating && !Tokens.sharp) ? Config.barMargin : 0
    readonly property int gapSide: (Config.barFloating && !Tokens.sharp) ? Config.barMargin : 0

    implicitHeight: Config.barHeight + gapTop
    exclusiveZone: Config.barAutohide ? 0 : (Config.barHeight + gapTop)

    MouseArea {
        anchors { top: parent.top; left: parent.left; right: parent.right }
        height: 4
        visible: Config.barAutohide && !root.barShown
        hoverEnabled: true
        onEntered: root.revealHovered = true
    }

    Surface {
        id: barSurface
        x: root.gapSide
        y: root.barShown ? root.gapTop : -(Config.barHeight + Tokens.s3)
        width: parent.width - root.gapSide * 2
        height: Config.barHeight
        elevation: 0
        radius: (Config.barFloating && !Tokens.sharp) ? Tokens.radiusCard : 0

        Behavior on y {
            enabled: Motion.enabled
            NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
        }

        HoverHandler {
            onHoveredChanged: {
                if (hovered) hideTimer.stop();
                else if (Config.barAutohide) hideTimer.restart();
            }
        }

        Timer { id: hideTimer; interval: 450; onTriggered: root.revealHovered = false }

        DragHandler {
            yAxis.enabled: true
            xAxis.enabled: false
            target: null
            onActiveTranslationChanged: {
                if (active && activeTranslation.y > 28) ShellState.openPanel("dashboard");
            }
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: Tokens.s2
            anchors.rightMargin: Tokens.s2
            spacing: Tokens.s3

            // Left group: Launcher + Workspaces + Active Window
            RowLayout {
                Layout.alignment: Qt.AlignVCenter
                spacing: Tokens.s2

                IconButton {
                    visible: Config.isModuleVisible("launcher")
                    icon: "apps"
                    buttonSize: 28
                    iconSize: Tokens.iconMd
                    accent: Config.moduleAccent("launcher", Palette.accent)
                    active: ShellState.activePanel === "launcher"
                    onClicked: ShellState.togglePanel("launcher")
                    onRightClicked: ShellState.togglePanel("settings")
                }

                WorkspaceStrip {
                    visible: Config.isModuleVisible("workspaces")
                }

                Rectangle {
                    visible: Config.isModuleVisible("active_window") && SystemService.activeWindowTitle !== "Desktop"
                    implicitHeight: 28
                    implicitWidth: Math.min(220, winRow.implicitWidth + Tokens.s3)
                    radius: Tokens.radiusControl
                    color: "transparent"

                    RowLayout {
                        id: winRow
                        anchors.fill: parent
                        anchors.leftMargin: Tokens.s2
                        anchors.rightMargin: Tokens.s2
                        spacing: Tokens.s2

                        AppIcon {
                            size: 15
                            appId: SystemService.activeWindowClass
                            visible: SystemService.activeWindowClass !== ""
                        }

                        Text {
                            Layout.fillWidth: true
                            text: SystemService.activeWindowTitle
                            font.family: Tokens.fontSans
                            font.pixelSize: Tokens.textSm
                            font.weight: Font.Medium
                            color: Config.moduleAccent("active_window", Palette.fgPrimary)
                            elide: Text.ElideRight
                        }
                    }
                }
            }

            Item { Layout.fillWidth: true }

            // Right group: Telemetry + Wellbeing + System Controls
            RowLayout {
                Layout.alignment: Qt.AlignVCenter
                spacing: Tokens.s2
                TelemetryGroup {}
                Rectangle {
                    Layout.preferredWidth: 1
                    Layout.preferredHeight: 16
                    color: Palette.borderHairline
                }
                SystemGroup { barWindow: root }
            }
        }
    }
}
