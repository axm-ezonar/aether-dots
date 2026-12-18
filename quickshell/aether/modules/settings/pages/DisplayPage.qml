import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../../../theme"
import "../../../services"
import "../../../components"

Flickable {
    id: root

    clip: true
    contentHeight: col.implicitHeight + Tokens.s4
    boundsBehavior: Flickable.StopAtBounds

    property int dimSec: Config.idleDimSec
    property int lockSec: Config.idleLockSec
    property int dpmsSec: Config.idleDpmsSec

    ColumnLayout {
        id: col
        width: parent.width - Tokens.s2
        spacing: Tokens.s4

        Text { text: "Display, Shaders & Idle"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

        SectionCard {
            Layout.fillWidth: true
            title: "Hyprland Screen Shaders"
            subtitle: "Applies real-time GLSL post-processing via decoration:screen_shader"

            Flow {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: [
                        { id: "none", label: "None" },
                        { id: "vibrance", label: "Vibrance" },
                        { id: "warm", label: "Warm" },
                        { id: "crt", label: "CRT" },
                        { id: "grayscale", label: "Grayscale" },
                        { id: "colorblind", label: "Colorblind Assist" }
                    ]
                    delegate: PillButton {
                        required property var modelData
                        text: modelData.label; compact: true
                        active: Config.screenShader === modelData.id
                        onClicked: shaderProc.exec(["aether", "ipc", "shader", modelData.id])
                    }
                }
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Idle & Power Timers"
            subtitle: "Writes ~/.config/hypr/hypridle.conf directly"

            SliderRow {
                label: "Dim Backlight After"
                valueText: Math.round(root.dimSec / 60) + " min"
                from: 60; to: 900; value: root.dimSec; liveUpdate: false
                onMoved: v => root.dimSec = Math.round(v / 30) * 30
                onReleasedValue: root.saveIdle()
            }
            SliderRow {
                label: "Lock Session After"
                valueText: Math.round(root.lockSec / 60) + " min"
                from: 120; to: 1800; value: root.lockSec; liveUpdate: false
                onMoved: v => root.lockSec = Math.round(v / 60) * 60
                onReleasedValue: root.saveIdle()
            }
            SliderRow {
                label: "Turn Off Display (DPMS)"
                valueText: Math.round(root.dpmsSec / 60) + " min"
                from: 180; to: 3600; value: root.dpmsSec; liveUpdate: false
                onMoved: v => root.dpmsSec = Math.round(v / 60) * 60
                onReleasedValue: root.saveIdle()
            }
        }
    }

    function saveIdle() {
        const d = Math.max(60, dimSec);
        const l = Math.max(d + 60, lockSec);
        const p = Math.max(l + 60, dpmsSec);
        dimSec = d; lockSec = l; dpmsSec = p;
        idleProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "idle", String(d), String(l), String(p)]);
        ShellState.showOsd("mode", "Updated hypridle.conf", 100);
    }

    Process { id: shaderProc }
    Process { id: idleProc }
}
