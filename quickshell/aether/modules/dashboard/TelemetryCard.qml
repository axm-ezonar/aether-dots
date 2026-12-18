import QtQuick
import QtQuick.Layouts
import "../../theme"
import "../../services"
import "../../components"

Surface {
    id: root

    property bool active: false

    elevation: 1
    radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Tokens.s4
        spacing: Tokens.s3

        RowLayout {
            Layout.fillWidth: true
            Text {
                text: "Telemetry"
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                color: Palette.fgPrimary
            }
            Item { Layout.fillWidth: true }
            PillButton {
                icon: "monitoring"
                text: "Processes"
                compact: true
                minHeight: 28
                onClicked: ShellState.openPanel("procmon")
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: Tokens.s3

            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; spacing: Tokens.s1
                Text {
                    text: "CPU  " + SystemService.cpuUsage + "%"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures; color: Palette.accent
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.cpuHistory; strokeColor: Palette.accent; active: root.active }
            }

            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; spacing: Tokens.s1
                Text {
                    text: "RAM  " + SystemService.ramUsedGb + " / " + SystemService.ramTotalGb + "G"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures; color: Palette.secondary
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.ramHistory; strokeColor: Palette.secondary; active: root.active }
            }

            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; spacing: Tokens.s1
                Text {
                    text: "TEMP " + SystemService.cpuTemp + "°C"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures; color: Palette.tertiary
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.tempHistory; minVal: 25; maxVal: 95; strokeColor: Palette.tertiary; active: root.active }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Tokens.s3

            RowLayout {
                spacing: Tokens.s1
                Icon { name: SystemService.batteryCharging ? "battery_charging_full" : "battery_full"; size: Tokens.iconSm; color: Palette.accent }
                Text {
                    text: SystemService.batteryPercent + "% · " + SystemService.batteryWatts.toFixed(1) + "W · Health " + SystemService.batteryHealth + "%"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                    font.features: Tokens.tabularFeatures; color: Palette.fgMuted
                }
            }

            Item { Layout.fillWidth: true }

            Text {
                text: "Screen " + Math.floor(SystemService.screenTimeMinutes / 60) + "h " + (SystemService.screenTimeMinutes % 60) + "m"
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                font.features: Tokens.tabularFeatures; color: Palette.tertiary
            }
        }
    }
}
