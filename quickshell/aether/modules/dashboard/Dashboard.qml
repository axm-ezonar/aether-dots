import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"
import "../../components"
import "."

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "dashboard"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-dashboard"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    Item {
        anchors.fill: parent
        focus: root.isOpen
        Keys.onEscapePressed: ShellState.closeAll()
        Rectangle {
            anchors.fill: parent
            color: Colors.scrim
            MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() }
        }
    }

    Surface {
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.isOpen ? (Config.barHeight + Tokens.s4) : -560
        width: Math.min(parent.width - Tokens.s8, 992)
        height: Math.min(parent.height - Config.barHeight - Tokens.s8, 544)
        elevation: 2
        radius: Tokens.radiusOuter

        Behavior on y {
            enabled: Motion.enabled
            NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
        }

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s5
            spacing: Tokens.s4

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s3

                ColumnLayout {
                    spacing: 2
                    Text {
                        text: SystemService.timeSecStr
                        font.family: Tokens.fontMono; font.pixelSize: Tokens.textDisplay; font.weight: Font.Bold
                        font.features: Tokens.tabularFeatures; color: Colors.fgPrimary
                    }
                    Text {
                        text: SystemService.fullDateStr
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                        color: Colors.fgMuted
                    }
                }

                Item { Layout.fillWidth: true }

                RowLayout {
                    spacing: Tokens.s2
                    PillButton { icon: "blur_on"; text: "Glass"; compact: true; active: Config.profile === "glass" && !ShellState.focusMode; onClicked: Config.setValue("general.profile", "glass") }
                    PillButton { icon: "layers"; text: "Solid"; compact: true; active: Config.profile === "solid" && !ShellState.focusMode; onClicked: Config.setValue("general.profile", "solid") }
                    IconButton { icon: Colors.isDark ? "dark_mode" : "light_mode"; buttonSize: 32; onClicked: Colors.apply(Colors.isDark ? "light" : "dark", "") }
                    IconButton { icon: "settings"; buttonSize: 32; onClicked: ShellState.openPanel("settings") }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: Tokens.s4

                MediaCard {
                    Layout.fillWidth: false
                    Layout.minimumWidth: 304
                    Layout.preferredWidth: 304
                    Layout.maximumWidth: 304
                    Layout.fillHeight: true
                    active: root.isOpen
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 340
                    Layout.fillHeight: true
                    spacing: Tokens.s3
                    TelemetryCard { Layout.fillWidth: true; Layout.preferredHeight: 204; active: root.isOpen }
                    WeatherCard { Layout.fillWidth: true; Layout.fillHeight: true }
                }

                CalendarCard {
                    Layout.fillWidth: false
                    Layout.minimumWidth: 256
                    Layout.preferredWidth: 256
                    Layout.maximumWidth: 256
                    Layout.fillHeight: true
                }
            }
        }
    }
}
