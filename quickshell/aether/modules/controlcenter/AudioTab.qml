import QtQuick
import QtQuick.Layouts
import "../../theme"
import "../../services"
import "../../components"

Flickable {
    id: root

    clip: true
    contentHeight: col.implicitHeight
    boundsBehavior: Flickable.StopAtBounds

    ColumnLayout {
        id: col
        width: parent.width
        spacing: Tokens.s3

        Text { text: "Equalizer"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgMuted }
        Flow {
            Layout.fillWidth: true
            spacing: Tokens.s2
            Repeater {
                model: [
                    { id: "flat", label: "Flat" },
                    { id: "bass", label: "Bass" },
                    { id: "vocal", label: "Vocal" },
                    { id: "studio", label: "Studio" },
                    { id: "night", label: "Night" }
                ]
                delegate: PillButton {
                    required property var modelData
                    text: modelData.label
                    compact: true
                    minHeight: 28
                    active: AudioService.eqPreset === modelData.id
                    onClicked: AudioService.setEq(modelData.id)
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Tokens.s2
            SliderRow {
                Layout.fillWidth: true
                label: "L / R Balance"
                valueText: AudioService.balance === 0 ? "Center" : (AudioService.balance < 0 ? ("L " + Math.round(-AudioService.balance * 100) + "%") : ("R " + Math.round(AudioService.balance * 100) + "%"))
                from: -1.0
                to: 1.0
                value: AudioService.balance
                liveUpdate: false
                onReleasedValue: v => AudioService.setBalance(Math.round(v * 20) / 20)
            }
            PillButton {
                text: "Mono"
                compact: true
                active: AudioService.mono
                onClicked: AudioService.setMono(!AudioService.mono)
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Text { text: "Applications"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgMuted }
            Item { Layout.fillWidth: true }
            IconButton { icon: "refresh"; buttonSize: 28; iconSize: Tokens.iconSm; onClicked: AudioService.refreshDetails() }
        }

        Text {
            visible: AudioService.apps.length === 0
            text: "No active audio streams"
            font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted
        }

        Repeater {
            model: AudioService.apps
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: Tokens.s2
                SliderRow {
                    Layout.fillWidth: true
                    label: modelData.name
                    valueText: modelData.muted ? "Muted" : (modelData.volume + "%")
                    from: 0; to: 150; value: modelData.volume
                    onMoved: v => AudioService.setAppVolume(modelData.id, v)
                }
                IconButton {
                    icon: modelData.muted ? "volume_off" : "volume_up"
                    active: modelData.muted
                    accent: Palette.danger
                    buttonSize: 32
                    onClicked: AudioService.toggleAppMute(modelData.id)
                }
            }
        }

        Text { text: "Output Devices"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgMuted }
        Repeater {
            model: AudioService.sinks
            delegate: PillButton {
                required property var modelData
                Layout.fillWidth: true
                icon: modelData.isDefault ? "check_circle" : "speaker"
                text: modelData.description
                active: modelData.isDefault
                compact: true
                onClicked: AudioService.setDefaultSink(modelData.name)
            }
        }

        Text { text: "Input Devices"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgMuted }
        Repeater {
            model: AudioService.sources
            delegate: PillButton {
                required property var modelData
                Layout.fillWidth: true
                icon: modelData.isDefault ? "check_circle" : "mic"
                text: modelData.description
                active: modelData.isDefault
                compact: true
                onClicked: AudioService.setDefaultSource(modelData.name)
            }
        }
    }
}
