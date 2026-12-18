import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.SystemTray
import "../../theme"
import "../../services"
import "../../components"

RowLayout {
    id: root

    required property PanelWindow barWindow
    spacing: Tokens.s2

    readonly property color audioAcc: Config.moduleAccent("audio", Colors.accent)
    readonly property color netAcc: Config.moduleAccent("network", Colors.secondary)
    readonly property color clockAcc: Config.moduleAccent("clock", Colors.fgPrimary)
    readonly property color ctlAcc: Config.moduleAccent("control_btn", Colors.accent)

    // System tray
    RowLayout {
        visible: Config.isModuleVisible("tray") && SystemTray.items.values && SystemTray.items.values.length > 0
        spacing: Tokens.s1
        Repeater {
            model: SystemTray.items.values
            delegate: Item {
                required property var modelData
                implicitWidth: 24
                implicitHeight: 24
                Image {
                    anchors.centerIn: parent
                    width: 16
                    height: 16
                    source: modelData.icon || ""
                    smooth: true
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: ev => {
                        if (ev.button === Qt.RightButton && modelData.hasMenu) {
                            modelData.display(root.barWindow, mapToItem(null, 0, height).x, Config.barHeight + Tokens.s2);
                        } else {
                            modelData.activate();
                        }
                    }
                }
            }
        }
    }

    // Audio
    Rectangle {
        visible: Config.isModuleVisible("audio")
        implicitHeight: 28
        implicitWidth: auRow.implicitWidth + Tokens.s3
        radius: Tokens.radiusControl
        color: am.containsMouse ? Colors.surfaceHover : "transparent"
        Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

        RowLayout {
            id: auRow
            anchors.centerIn: parent
            spacing: Tokens.s1
            Icon {
                name: AudioService.muted ? "volume_off" : (AudioService.volume > 50 ? "volume_up" : "volume_down")
                size: Tokens.iconSm
                color: AudioService.muted ? Colors.danger : root.audioAcc
            }
            Text {
                text: AudioService.muted ? "Mute" : (AudioService.volume + "%")
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Medium
                font.features: Tokens.tabularFeatures
                color: Colors.fgPrimary
            }
        }

        MouseArea {
            id: am
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onClicked: ev => ev.button === Qt.RightButton ? AudioService.toggleMute() : ShellState.togglePanel("controlCenter")
            onWheel: ev => AudioService.stepVolume(ev.angleDelta.y > 0 ? 5 : -5)
        }
    }

    // Network
    Rectangle {
        visible: Config.isModuleVisible("network")
        implicitHeight: 28
        implicitWidth: nwRow.implicitWidth + Tokens.s2
        radius: Tokens.radiusControl
        color: nm.containsMouse ? Colors.surfaceHover : "transparent"
        Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

        RowLayout {
            id: nwRow
            anchors.centerIn: parent
            spacing: Tokens.s1
            Icon {
                name: !SystemService.wifiEnabled ? "wifi_off" : (SystemService.wifiSignal > 60 ? "wifi" : "wifi_2_bar")
                size: Tokens.iconSm
                color: SystemService.wifiEnabled ? root.netAcc : Colors.fgMuted
            }
        }

        MouseArea {
            id: nm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
            onClicked: ShellState.togglePanel("controlCenter")
        }
    }

    // Battery
    Rectangle {
        visible: Config.isModuleVisible("battery")
        implicitHeight: 28
        implicitWidth: batRow.implicitWidth + Tokens.s3
        radius: Tokens.radiusControl
        color: bm.containsMouse ? Colors.surfaceHover : "transparent"
        Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

        readonly property color batCol: Config.moduleAccent("battery",
            SystemService.batteryCharging ? Colors.accent : (SystemService.batteryPercent <= 20 ? Colors.danger : Colors.fgPrimary))

        RowLayout {
            id: batRow
            anchors.centerIn: parent
            spacing: Tokens.s1
            Icon {
                name: SystemService.batteryCharging ? "battery_charging_full"
                    : (SystemService.batteryPercent > 85 ? "battery_full"
                    : (SystemService.batteryPercent > 50 ? "battery_4_bar" : "battery_2_bar"))
                size: Tokens.iconSm
                color: parent.parent.batCol
            }
            Text {
                text: SystemService.batteryPercent + "%"
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Medium
                font.features: Tokens.tabularFeatures
                color: Colors.fgPrimary
            }
        }

        MouseArea {
            id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
            onClicked: ShellState.togglePanel("dashboard")
        }
    }

    // Clock & Date
    Rectangle {
        visible: Config.isModuleVisible("clock")
        implicitHeight: 28
        implicitWidth: clkRow.implicitWidth + Tokens.s3
        radius: Tokens.radiusControl
        color: cm.containsMouse || ShellState.activePanel === "dashboard" ? Colors.surfaceHover : "transparent"
        Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

        RowLayout {
            id: clkRow
            anchors.centerIn: parent
            spacing: Tokens.s2
            Text {
                text: SystemService.dateStr
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                color: Colors.fgMuted
            }
            Text {
                text: SystemService.timeStr
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold
                font.features: Tokens.tabularFeatures
                color: root.clockAcc
            }
        }

        MouseArea {
            id: cm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
            onClicked: ShellState.togglePanel("dashboard")
        }
    }

    // Control Center / Notifications trigger
    IconButton {
        visible: Config.isModuleVisible("control_btn")
        icon: Config.dnd ? "notifications_off" : "tune"
        buttonSize: 28
        iconSize: Tokens.iconSm
        accent: root.ctlAcc
        active: ShellState.activePanel === "controlCenter"
        onClicked: ShellState.togglePanel("controlCenter")
        onRightClicked: ShellState.togglePanel("notifications")
    }
}
