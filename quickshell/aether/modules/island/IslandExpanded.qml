import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

ColumnLayout {
    id: root

    property color accent: Colors.accent
    property bool active: false

    spacing: Tokens.s3

    RowLayout {
        Layout.fillWidth: true
        spacing: Tokens.s3

        Rectangle {
            Layout.preferredWidth: 56
            Layout.preferredHeight: 56
            radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)
            color: Colors.accentContainer
            clip: true
            border.width: 1
            border.color: Colors.borderHairline

            Image {
                anchors.fill: parent
                source: MediaService.artUrl
                fillMode: Image.PreserveAspectCrop
                visible: MediaService.hasPlayer && MediaService.artUrl !== ""
            }
            Icon {
                anchors.centerIn: parent
                visible: !(MediaService.hasPlayer && MediaService.artUrl !== "")
                name: MediaService.hasPlayer ? "music_note" : (SystemService.weather.icon || "partly_cloudy_day")
                size: Tokens.iconXl
                filled: true
                color: Colors.fgOnAccentContainer
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: MediaService.hasPlayer ? MediaService.title : "Aether"
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textLg
                font.weight: Font.DemiBold
                color: Colors.fgPrimary
                elide: Text.ElideRight
            }

            Text {
                Layout.fillWidth: true
                text: MediaService.hasPlayer
                    ? (MediaService.artist || "Unknown Artist")
                    : (SystemService.weather.ok
                        ? (SystemService.weather.city + " · " + SystemService.weather.temp + "°C · " + SystemService.weather.description)
                        : "Open Dashboard for telemetry")
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textSm
                color: Colors.fgMuted
                elide: Text.ElideRight
            }

            RowLayout {
                visible: MediaService.hasPlayer
                Layout.topMargin: Tokens.s1
                spacing: Tokens.s2

                IconButton { icon: "skip_previous"; buttonSize: 32; iconSize: Tokens.iconMd; onClicked: MediaService.previous() }
                IconButton { icon: MediaService.isPlaying ? "pause" : "play_arrow"; active: true; accent: root.accent; buttonSize: 32; iconSize: Tokens.iconMd; onClicked: MediaService.togglePlay() }
                IconButton { icon: "skip_next"; buttonSize: 32; iconSize: Tokens.iconMd; onClicked: MediaService.next() }
                Item { Layout.fillWidth: true }
                IconButton { icon: "dashboard"; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: ShellState.openPanel("dashboard") }
            }
        }
    }

    SliderRow {
        visible: MediaService.hasPlayer && MediaService.length > 0
        from: 0
        to: Math.max(1, MediaService.length)
        value: MediaService.position
        accent: root.accent
        valueText: MediaService.formatTime(MediaService.position) + " / " + MediaService.formatTime(MediaService.length)
        liveUpdate: false
        onReleasedValue: v => MediaService.seekTo(v)
    }

    AudioSpectrum {
        visible: MediaService.hasPlayer
        Layout.fillWidth: true
        Layout.preferredHeight: 32
        barCount: 24
        barColor: root.accent
        barColorTop: Colors.tertiary
        active: root.active && MediaService.isPlaying
    }

    RowLayout {
        visible: !MediaService.hasPlayer
        Layout.fillWidth: true
        spacing: Tokens.s2

        PillButton {
            Layout.fillWidth: true
            icon: "dashboard"
            text: "Dashboard"
            compact: true
            onClicked: ShellState.openPanel("dashboard")
        }
        PillButton {
            Layout.fillWidth: true
            icon: "screenshot_region"
            text: "Capture"
            compact: true
            onClicked: {
                ShellState.islandExpanded = false;
                ShellState.regionSelectorMode = "screenshot";
                ShellState.regionSelectorOpen = true;
            }
        }
        PillButton {
            Layout.fillWidth: true
            icon: ShellState.isRecording ? "stop_circle" : "videocam"
            text: ShellState.isRecording ? "Stop" : "Record"
            active: ShellState.isRecording
            accent: Colors.danger
            compact: true
            onClicked: recProc.running = true
        }
    }

    Process {
        id: recProc
        command: ["aether", "ipc", "record", "toggle"]
        onExited: SystemService.syncRecordingStatus()
    }
}
