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
                color: Colors.fgPrimary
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
                    font.features: Tokens.tabularFeatures; color: Colors.accent
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.cpuHistory; strokeColor: Colors.accent; active: root.active }
            }

            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; spacing: Tokens.s1
                Text {
                    text: "RAM  " + SystemService.ramUsedGb + " / " + SystemService.ramTotalGb + "G"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures; color: Colors.secondary
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.ramHistory; strokeColor: Colors.secondary; active: root.active }
            }

            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; spacing: Tokens.s1
                Text {
                    text: "TEMP " + SystemService.cpuTemp + "°C"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures; color: Colors.tertiary
                }
                Sparkline { Layout.fillWidth: true; Layout.fillHeight: true; values: SystemService.tempHistory; minVal: 25; maxVal: 95; strokeColor: Colors.tertiary; active: root.active }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Tokens.s3

            RowLayout {
                spacing: Tokens.s1
                Icon { name: SystemService.batteryCharging ? "battery_charging_full" : "battery_full"; size: Tokens.iconSm; color: Colors.accent }
                Text {
                    text: SystemService.batteryPercent + "% · " + SystemService.batteryWatts.toFixed(1) + "W · Health " + SystemService.batteryHealth + "%"
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                    font.features: Tokens.tabularFeatures; color: Colors.fgMuted
                }
            }

            Item { Layout.fillWidth: true }

            Text {
                text: "Screen " + Math.floor(SystemService.screenTimeMinutes / 60) + "h " + (SystemService.screenTimeMinutes % 60) + "m"
                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                font.features: Tokens.tabularFeatures; color: Colors.tertiary
            }
        }
    }
}
