import QtQuick
import QtQuick.Layouts
import "../../theme"
import "../../services"
import "../../components"

RowLayout {
    id: root

    spacing: Tokens.s2

    readonly property color telAccent: Config.moduleAccent("telemetry", Palette.secondary)
    readonly property color wbAccent: Config.moduleAccent("wellbeing", Palette.tertiary)

    // CPU / RAM / Temp clickable telemetry chip
    Rectangle {
        visible: Config.isModuleVisible("telemetry")
        implicitHeight: 28
        implicitWidth: telRow.implicitWidth + Tokens.s3
        radius: Tokens.radiusControl
        color: tm.containsMouse || ShellState.activePanel === "procmon" ? Palette.surfaceHover : "transparent"
        Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

        RowLayout {
            id: telRow
            anchors.centerIn: parent
            spacing: Tokens.s2

            RowLayout {
                spacing: Tokens.s1
                Icon { name: "memory"; size: Tokens.iconSm; color: SystemService.cpuUsage > 80 ? Palette.danger : root.telAccent }
                Text {
                    text: SystemService.cpuUsage + "%"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Medium
                    font.features: Tokens.tabularFeatures
                    color: SystemService.cpuUsage > 80 ? Palette.danger : Palette.fgPrimary
                }
            }

            RowLayout {
                spacing: Tokens.s1
                Icon { name: "storage"; size: Tokens.iconSm; color: Palette.fgMuted }
                Text {
                    text: SystemService.ramUsage + "%"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                    font.features: Tokens.tabularFeatures
                    color: Palette.fgPrimary
                }
            }

            Text {
                text: SystemService.cpuTemp + "°"
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                font.features: Tokens.tabularFeatures
                color: SystemService.cpuTemp >= 78 ? Palette.danger : Palette.fgMuted
            }
        }

        MouseArea {
            id: tm
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: ShellState.togglePanel("procmon")
        }
    }

    // Wellbeing radial screen-time indicator
    Rectangle {
        visible: Config.isModuleVisible("wellbeing") && Config.wellbeingEnabled && Config.pluginEnabled("screentime")
        implicitHeight: 28
        implicitWidth: wbRow.implicitWidth + Tokens.s2
        radius: Tokens.radiusControl
        color: "transparent"

        readonly property real ratio: Math.min(1.0, SystemService.screenTimeMinutes / Math.max(1, Config.wellbeingGoalMinutes))

        RowLayout {
            id: wbRow
            anchors.centerIn: parent
            spacing: Tokens.s1

            Canvas {
                Layout.preferredWidth: 16
                Layout.preferredHeight: 16
                property real pct: parent.parent.ratio
                property color col: root.wbAccent
                onPctChanged: requestPaint()
                onColChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d");
                    ctx.clearRect(0, 0, width, height);
                    ctx.lineWidth = 2;
                    ctx.beginPath();
                    ctx.arc(8, 8, 6, 0, Math.PI * 2);
                    ctx.strokeStyle = Qt.rgba(1, 1, 1, 0.14);
                    ctx.stroke();

                    ctx.beginPath();
                    ctx.arc(8, 8, 6, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * Math.max(0.04, pct));
                    ctx.strokeStyle = pct > 0.9 ? Palette.danger : col;
                    ctx.lineCap = "round";
                    ctx.stroke();
                }
            }

            Text {
                text: {
                    const m = SystemService.screenTimeMinutes;
                    const h = Math.floor(m / 60);
                    const r = m % 60;
                    return h > 0 ? (h + "h" + (r < 10 ? "0" : "") + r) : (m + "m");
                }
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                font.features: Tokens.tabularFeatures
                color: Palette.fgMuted
            }
        }
    }
}
