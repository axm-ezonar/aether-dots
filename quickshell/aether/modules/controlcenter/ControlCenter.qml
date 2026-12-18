import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Io
import Quickshell.Services.UPower
import "../../theme"
import "../../services"
import "../../components"
import "."

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "controlCenter"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-control"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property string activeTab: "audio"

    function initOpen() {
        AudioService.refreshDetails();
        SystemService.refreshBrightness();
    }

    onIsOpenChanged: if (isOpen) initOpen()
    Component.onCompleted: if (isOpen) initOpen()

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
        anchors {
            top: parent.top; right: parent.right; bottom: parent.bottom
            topMargin: Config.barHeight + Tokens.s4; rightMargin: Tokens.s3; bottomMargin: Tokens.s4
        }
        width: 424
        elevation: 2
        radius: Tokens.radiusOuter

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            spacing: Tokens.s3

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s2
                Text { text: "Control Center"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Colors.fgPrimary }
                Item { Layout.fillWidth: true }
                IconButton { icon: "notifications"; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: ShellState.openPanel("notifications") }
                IconButton { icon: "settings"; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: ShellState.openPanel("settings") }
                IconButton { icon: "lock"; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: { ShellState.closeAll(); ShellState.screenLocked = true; } }
            }

            GridLayout {
                Layout.fillWidth: true
                columns: 3
                columnSpacing: Tokens.s2
                rowSpacing: Tokens.s2

                PillButton {
                    Layout.fillWidth: true; icon: SystemService.wifiEnabled ? "wifi" : "wifi_off"
                    text: SystemService.wifiSsid !== "" ? SystemService.wifiSsid : "Wi-Fi"
                    active: SystemService.wifiEnabled; compact: true
                    onClicked: wifiToggleProc.running = true
                    onRightClicked: root.activeTab = "network"
                }
                PillButton {
                    Layout.fillWidth: true; icon: "bluetooth"; text: "Bluetooth"
                    active: SystemService.btPowered; compact: true
                    onClicked: btToggleProc.running = true
                    onRightClicked: root.activeTab = "network"
                }
                PillButton {
                    Layout.fillWidth: true; icon: Config.dnd ? "notifications_off" : "notifications"; text: "DND"
                    active: Config.dnd; compact: true
                    onClicked: Config.setValue("notifications.dnd", !Config.dnd)
                }
                PillButton {
                    Layout.fillWidth: true; icon: "coffee"; text: "Caffeine"
                    active: ShellState.caffeineActive; compact: true
                    onClicked: {
                        ShellState.caffeineActive = !ShellState.caffeineActive;
                        ShellState.showOsd("mode", ShellState.caffeineActive ? "Caffeine enabled" : "Caffeine disabled", ShellState.caffeineActive ? 100 : 0);
                    }
                }
                PillButton {
                    Layout.fillWidth: true; icon: "sports_esports"; text: "Game"
                    active: ShellState.gameMode; accent: Colors.danger; compact: true
                    onClicked: gameProc.running = true
                }
                PillButton {
                    Layout.fillWidth: true; icon: "center_focus_strong"; text: "Focus"
                    active: ShellState.focusMode; compact: true
                    onClicked: focusProc.running = true
                }
            }

            Surface {
                Layout.fillWidth: true
                elevation: 1
                radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)
                implicitHeight: slCol.implicitHeight + Tokens.s6

                ColumnLayout {
                    id: slCol
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: Tokens.s3 }
                    spacing: Tokens.s2

                    SliderRow {
                        icon: "brightness_6"
                        label: "Brightness"
                        valueText: SystemService.brightness + "%"
                        from: 5; to: 100; value: SystemService.brightness
                        accent: Colors.tertiary
                        onMoved: v => SystemService.setBrightness(v)
                    }

                    SliderRow {
                        icon: AudioService.muted ? "volume_off" : "volume_up"
                        label: "Output Volume"
                        valueText: AudioService.muted ? "Muted" : (AudioService.volume + "%")
                        from: 0; to: 150; value: AudioService.volume
                        accent: AudioService.muted ? Colors.danger : Colors.accent
                        onMoved: v => AudioService.setVolume(v)
                    }
                }
            }

            TabRail {
                Layout.fillWidth: true
                activeId: root.activeTab
                tabs: [
                    { id: "audio", icon: "graphic_eq", label: "Audio" },
                    { id: "network", icon: "wifi", label: "Network" },
                    { id: "display", icon: "wb_twilight", label: "Display" }
                ]
                onActivated: id => {
                    root.activeTab = id;
                    if (id === "audio") AudioService.refreshDetails();
                }
            }

            Surface {
                Layout.fillWidth: true
                Layout.fillHeight: true
                elevation: 1
                radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

                AudioTab { anchors.fill: parent; anchors.margins: Tokens.s3; visible: root.activeTab === "audio" }
                NetworkTab { anchors.fill: parent; anchors.margins: Tokens.s3; visible: root.activeTab === "network" }
                DisplayTab { anchors.fill: parent; anchors.margins: Tokens.s3; visible: root.activeTab === "display" }
            }
        }
    }

    Process { id: wifiToggleProc; command: ["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-toggle"] }
    Process { id: btToggleProc; command: ["python3", Config.shellDir + "/tools/aether-sys.py", "bt-toggle"] }
    Process { id: gameProc; command: ["aether", "ipc", "gamemode", "toggle"] }
    Process { id: focusProc; command: ["aether", "ipc", "focus", "toggle"] }
}
