import QtQuick
import QtQuick.Layouts
import Quickshell.Services.UPower
import "../../theme"
import "../../services"
import "../../components"

ColumnLayout {
    id: root

    property bool active: false
    spacing: Tokens.s3

    Surface {
        Layout.fillWidth: true
        Layout.fillHeight: true
        elevation: 1
        radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            spacing: Tokens.s3

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s3

                Rectangle {
                    Layout.preferredWidth: 64
                    Layout.preferredHeight: 64
                    radius: Tokens.innerRadius(Tokens.radiusCard, Tokens.s2)
                    color: Colors.accentContainer
                    clip: true
                    border.width: 1
                    border.color: Colors.borderHairline

                    Image { anchors.fill: parent; source: MediaService.artUrl; fillMode: Image.PreserveAspectCrop; visible: MediaService.hasPlayer && MediaService.artUrl !== "" }
                    Icon { anchors.centerIn: parent; visible: !(MediaService.hasPlayer && MediaService.artUrl !== ""); name: "music_note"; size: 28; color: Colors.fgOnAccentContainer }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2

                    Text {
                        Layout.fillWidth: true
                        text: MediaService.title
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textLg; font.weight: Font.DemiBold
                        color: Colors.fgPrimary; elide: Text.ElideRight
                    }
                    Text {
                        Layout.fillWidth: true
                        text: MediaService.artist || (MediaService.hasPlayer ? "Media Player" : "Play audio to activate spectrum")
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                        color: Colors.fgMuted; elide: Text.ElideRight
                    }
                    Text {
                        Layout.fillWidth: true
                        visible: MediaService.album !== ""
                        text: MediaService.album
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                        color: Colors.accent; elide: Text.ElideRight
                    }
                }
            }

            SliderRow {
                from: 0
                to: Math.max(1, MediaService.length)
                value: MediaService.position
                valueText: MediaService.formatTime(MediaService.position) + " / " + MediaService.formatTime(MediaService.length)
                liveUpdate: false
                onReleasedValue: v => MediaService.seekTo(v)
            }

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: Tokens.s3
                IconButton { icon: "skip_previous"; onClicked: MediaService.previous() }
                IconButton { icon: MediaService.isPlaying ? "pause" : "play_arrow"; active: true; buttonSize: 40; iconSize: Tokens.iconLg; onClicked: MediaService.togglePlay() }
                IconButton { icon: "skip_next"; onClicked: MediaService.next() }
            }

            AudioSpectrum {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 44
                barCount: 24
                active: root.active && MediaService.isPlaying
            }
        }
    }

    Surface {
        Layout.fillWidth: true
        Layout.preferredHeight: 56
        elevation: 1
        radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

        RowLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s2
            spacing: Tokens.s2

            PillButton {
                Layout.fillWidth: true; icon: "eco"; text: "Saver"; compact: true
                active: SystemService.powerProfile === PowerProfile.PowerSaver
                onClicked: SystemService.setPowerProfile(PowerProfile.PowerSaver)
            }
            PillButton {
                Layout.fillWidth: true; icon: "balance"; text: "Balanced"; compact: true
                active: SystemService.powerProfile === PowerProfile.Balanced
                onClicked: SystemService.setPowerProfile(PowerProfile.Balanced)
            }
            PillButton {
                Layout.fillWidth: true; icon: "bolt"; text: "Perf"; compact: true
                active: SystemService.powerProfile === PowerProfile.Performance
                accent: Colors.danger
                onClicked: SystemService.setPowerProfile(PowerProfile.Performance)
            }
        }
    }
}
