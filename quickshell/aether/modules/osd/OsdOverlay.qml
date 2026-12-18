import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    visible: ShellState.osdVisible && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-osd"
    WlrLayershell.layer: WlrLayer.Overlay
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { bottom: true }
    margins.bottom: 80

    readonly property bool isBadge: ShellState.osdKind === "mode" || ShellState.osdKind === "theme"
    readonly property color osdAccent: {
        if (ShellState.osdKind === "volume-mute" || ShellState.osdKind === "mic-mute") return Palette.danger;
        if (ShellState.osdLabel.indexOf("GAME") !== -1) return Palette.danger;
        if (ShellState.osdKind === "brightness") return Palette.tertiary;
        return Palette.accent;
    }
    readonly property string osdIcon: {
        switch (ShellState.osdKind) {
            case "volume": return ShellState.osdValue > 50 ? "volume_up" : "volume_down";
            case "volume-mute": return "volume_off";
            case "mic": return "mic";
            case "mic-mute": return "mic_off";
            case "brightness": return "brightness_6";
            case "zoom": return "zoom_in";
            case "theme": return "palette";
            default: return "bolt";
        }
    }

    implicitWidth: isBadge ? Math.max(220, row.implicitWidth + Tokens.s8) : 280
    implicitHeight: 52

    Surface {
        anchors.fill: parent
        elevation: 2
        radius: Tokens.radiusPill
        borderAccent: Palette.alpha(root.osdAccent, 0.45)

        RowLayout {
            id: row
            anchors.fill: parent
            anchors.leftMargin: Tokens.s4
            anchors.rightMargin: Tokens.s4
            spacing: Tokens.s3

            Icon { name: root.osdIcon; size: Tokens.iconLg; filled: true; color: root.osdAccent }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Tokens.s1

                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        Layout.fillWidth: true
                        text: ShellState.osdLabel
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                        color: Palette.fgPrimary; elide: Text.ElideRight
                    }
                    Text {
                        visible: !root.isBadge && ShellState.osdKind !== "zoom"
                        text: ShellState.osdValue + "%"
                        font.family: Tokens.fontMono; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold
                        font.features: Tokens.tabularFeatures
                        color: root.osdAccent
                    }
                }

                Rectangle {
                    visible: !root.isBadge
                    Layout.fillWidth: true
                    Layout.preferredHeight: 6
                    radius: 3
                    color: Palette.surfaceInteractive

                    Rectangle {
                        width: parent.width * Math.max(0, Math.min(1, ShellState.osdValue / 100.0))
                        height: parent.height
                        radius: 3
                        color: root.osdAccent
                        Behavior on width { enabled: Motion.enabled; NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                    }
                }
            }
        }
    }
}
