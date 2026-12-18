import QtQuick
import QtQuick.Layouts
import "../../../theme"
import "../../../services"
import "../../../components"

ColumnLayout {
    id: root

    spacing: Tokens.s4

    RowLayout {
        Layout.fillWidth: true
        Text { text: "Lockscreen Layout"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }
        Item { Layout.fillWidth: true }
        PillButton { icon: "lock"; text: "Lock Now"; compact: true; onClicked: { ShellState.closeAll(); ShellState.screenLocked = true; } }
    }

    Rectangle {
        Layout.fillWidth: true
        Layout.preferredHeight: 264
        radius: Tokens.radiusCard
        clip: true
        color: Palette.surf0
        border.width: 1
        border.color: Palette.borderHairline

        Image {
            anchors.fill: parent
            source: Config.wallpaperCurrent ? ("file://" + Config.wallpaperCurrent) : ""
            fillMode: Image.PreserveAspectCrop
            opacity: Math.max(0.28, 1.0 - (Config.lockscreen.blur_radius || 48) / 96.0)
        }
        Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.42) }

        ColumnLayout {
            readonly property string al: Config.lockscreen.clock_align || "center"
            y: Math.round(parent.height * (Config.lockscreen.clock_y_ratio !== undefined ? Config.lockscreen.clock_y_ratio : 0.24))
            x: al === "left" ? Tokens.s6 : (al === "right" ? parent.width - width - Tokens.s6 : Math.round((parent.width - width) / 2))
            spacing: 2

            Text {
                visible: Config.lockscreen.show_clock !== false
                Layout.alignment: parent.al === "left" ? Qt.AlignLeft : (parent.al === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                text: Qt.formatTime(new Date(), Config.lockscreen.clock_format || "HH:mm")
                font.family: Tokens.fontSans; font.pixelSize: Math.round((Config.lockscreen.clock_size || 84) * 0.42); font.weight: Font.Bold
                font.features: Tokens.tabularFeatures; color: "#ffffff"
            }
            Text {
                visible: Config.lockscreen.show_date !== false
                Layout.alignment: parent.al === "left" ? Qt.AlignLeft : (parent.al === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                text: SystemService.fullDateStr
                font.family: Tokens.fontSans; font.pixelSize: 10; color: Qt.rgba(1, 1, 1, 0.85)
            }
            Rectangle {
                visible: Config.lockscreen.show_weather !== false
                Layout.alignment: parent.al === "left" ? Qt.AlignLeft : (parent.al === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                Layout.topMargin: Tokens.s1
                implicitWidth: 112; implicitHeight: 20; radius: 10; color: Qt.rgba(0, 0, 0, 0.45)
                Text { anchors.centerIn: parent; text: (SystemService.weather.temp || 20) + "°C Weather"; font.family: Tokens.fontSans; font.pixelSize: 9; color: "#ffffff" }
            }
        }

        ColumnLayout {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom; anchors.bottomMargin: Tokens.s4; spacing: Tokens.s2
            Rectangle {
                visible: Config.lockscreen.show_media !== false
                Layout.alignment: Qt.AlignHCenter; Layout.preferredWidth: 160; Layout.preferredHeight: 24; radius: 8
                color: Qt.rgba(0, 0, 0, 0.55); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.16)
                Text { anchors.centerIn: parent; text: "Media Controls"; font.family: Tokens.fontSans; font.pixelSize: 9; color: "#ffffff" }
            }
            Rectangle {
                Layout.alignment: Qt.AlignHCenter; Layout.preferredWidth: 168; Layout.preferredHeight: 28; radius: 14
                color: Qt.rgba(0, 0, 0, 0.65); border.width: 1; border.color: Palette.accent
                Text { anchors.centerIn: parent; text: Config.lockscreen.show_fprint !== false ? "PAM + Fingerprint" : "PAM Password"; font.family: Tokens.fontSans; font.pixelSize: 9; color: "#ffffff" }
            }
        }
    }

    SectionCard {
        Layout.fillWidth: true
        Layout.fillHeight: true

        RowLayout {
            Layout.fillWidth: true; spacing: Tokens.s2
            Text { text: "Alignment"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted }
            PillButton { text: "Left"; compact: true; minHeight: 28; active: Config.lockscreen.clock_align === "left"; onClicked: Config.setValue("lockscreen.clock_align", "left") }
            PillButton { text: "Center"; compact: true; minHeight: 28; active: Config.lockscreen.clock_align === "center"; onClicked: Config.setValue("lockscreen.clock_align", "center") }
            PillButton { text: "Right"; compact: true; minHeight: 28; active: Config.lockscreen.clock_align === "right"; onClicked: Config.setValue("lockscreen.clock_align", "right") }
            Item { Layout.fillWidth: true }
            PillButton { text: "24h"; compact: true; minHeight: 28; active: Config.lockscreen.clock_format === "HH:mm"; onClicked: Config.setValue("lockscreen.clock_format", "HH:mm") }
            PillButton { text: "12h"; compact: true; minHeight: 28; active: Config.lockscreen.clock_format === "hh:mm AP"; onClicked: Config.setValue("lockscreen.clock_format", "hh:mm AP") }
        }

        SliderRow {
            label: "Clock Vertical Offset"; valueText: Math.round((Config.lockscreen.clock_y_ratio || 0.24) * 100) + "%"
            from: 0.08; to: 0.46; value: Config.lockscreen.clock_y_ratio || 0.24; liveUpdate: false
            onReleasedValue: v => Config.setValue("lockscreen.clock_y_ratio", Math.round(v * 100) / 100)
        }

        RowLayout {
            Layout.fillWidth: true; spacing: Tokens.s4
            SliderRow { label: "Clock Size"; valueText: (Config.lockscreen.clock_size || 84) + "px"; from: 48; to: 120; value: Config.lockscreen.clock_size || 84; liveUpdate: false; onReleasedValue: v => Config.setValue("lockscreen.clock_size", Math.round(v)) }
            SliderRow { label: "Backdrop Blur"; valueText: String(Config.lockscreen.blur_radius || 48); from: 0; to: 64; value: Config.lockscreen.blur_radius || 48; accent: Palette.secondary; liveUpdate: false; onReleasedValue: v => Config.setValue("lockscreen.blur_radius", Math.round(v)) }
        }

        Flow {
            Layout.fillWidth: true; spacing: Tokens.s2
            PillButton { text: "Clock"; compact: true; active: Config.lockscreen.show_clock !== false; onClicked: Config.setValue("lockscreen.show_clock", !(Config.lockscreen.show_clock !== false)) }
            PillButton { text: "Date"; compact: true; active: Config.lockscreen.show_date !== false; onClicked: Config.setValue("lockscreen.show_date", !(Config.lockscreen.show_date !== false)) }
            PillButton { text: "Weather"; compact: true; active: Config.lockscreen.show_weather !== false; onClicked: Config.setValue("lockscreen.show_weather", !(Config.lockscreen.show_weather !== false)) }
            PillButton { text: "Media"; compact: true; active: Config.lockscreen.show_media !== false; onClicked: Config.setValue("lockscreen.show_media", !(Config.lockscreen.show_media !== false)) }
            PillButton { text: "Fingerprint"; compact: true; active: Config.lockscreen.show_fprint !== false; onClicked: Config.setValue("lockscreen.show_fprint", !(Config.lockscreen.show_fprint !== false)) }
        }
    }
}
