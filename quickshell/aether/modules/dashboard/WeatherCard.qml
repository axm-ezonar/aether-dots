import QtQuick
import QtQuick.Layouts
import "../../theme"
import "../../services"
import "../../components"

Surface {
    id: root

    elevation: 1
    radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Tokens.s4
        spacing: Tokens.s3

        RowLayout {
            Layout.fillWidth: true
            spacing: Tokens.s3

            Icon {
                name: SystemService.weather.icon || "partly_cloudy_day"
                size: 32
                filled: true
                color: Palette.accent
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                Text {
                    text: (SystemService.weather.ok ? (SystemService.weather.temp + "°C") : "--°") + "  " + (SystemService.weather.description || "")
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textLg; font.weight: Font.DemiBold
                    font.features: Tokens.tabularFeatures
                    color: Palette.fgPrimary; elide: Text.ElideRight; Layout.fillWidth: true
                }
                Text {
                    text: (SystemService.weather.city || "Local")
                        + " · Feels " + (SystemService.weather.feelsLike || 0)
                        + "° · Humidity " + (SystemService.weather.humidity || 0)
                        + "% · Wind " + (SystemService.weather.wind || 0) + " km/h"
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                    font.features: Tokens.tabularFeatures
                    color: Palette.fgMuted; elide: Text.ElideRight; Layout.fillWidth: true
                }
            }

            IconButton { icon: "refresh"; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: SystemService.refreshWeather() }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: Tokens.s2

            Repeater {
                model: SystemService.weather.forecast || []
                delegate: Surface {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    elevation: 3
                    radius: Tokens.radiusControl
                    showHighlight: false

                    ColumnLayout {
                        anchors.centerIn: parent
                        spacing: Tokens.s1
                        Text { Layout.alignment: Qt.AlignHCenter; text: modelData.day; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; font.weight: Font.Medium; color: Palette.fgMuted }
                        Icon { Layout.alignment: Qt.AlignHCenter; name: modelData.icon || "sunny"; size: Tokens.iconLg; color: Palette.secondary }
                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: modelData.max + "° / " + modelData.min + "°"
                            font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                            font.features: Tokens.tabularFeatures; color: Palette.fgPrimary
                        }
                    }
                }
            }
        }
    }
}
