import QtQuick
import QtQuick.Layouts
import "../../theme"
import "../../services"
import "../../components"

Surface {
    id: root

    property date viewMonth: new Date()

    function shiftMonth(delta: int) {
        viewMonth = new Date(viewMonth.getFullYear(), viewMonth.getMonth() + delta, 1);
    }

    readonly property var cells: {
        const y = viewMonth.getFullYear();
        const m = viewMonth.getMonth();
        const startOffset = (new Date(y, m, 1).getDay() + 6) % 7;
        const daysInMonth = new Date(y, m + 1, 0).getDate();
        const today = new Date();
        const sameMonth = today.getFullYear() === y && today.getMonth() === m;
        const out = [];
        for (let i = 0; i < startOffset; i++) out.push({ day: "", isToday: false });
        for (let d = 1; d <= daysInMonth; d++) out.push({ day: String(d), isToday: sameMonth && today.getDate() === d });
        while (out.length < 42) out.push({ day: "", isToday: false });
        return out;
    }

    elevation: 1
    radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Tokens.s4
        spacing: Tokens.s3

        RowLayout {
            Layout.fillWidth: true
            IconButton { icon: "chevron_left"; buttonSize: 28; iconSize: Tokens.iconSm; onClicked: root.shiftMonth(-1) }
            Text {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: Qt.formatDate(root.viewMonth, "MMMM yyyy")
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                color: Palette.fgPrimary
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.viewMonth = new Date() }
            }
            IconButton { icon: "chevron_right"; buttonSize: 28; iconSize: Tokens.iconSm; onClicked: root.shiftMonth(1) }
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 7
            columnSpacing: 2
            Repeater {
                model: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
                delegate: Text {
                    required property string modelData
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: modelData
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Medium
                    color: Palette.fgMuted
                }
            }
        }

        GridLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            columns: 7
            rowSpacing: Tokens.s1
            columnSpacing: 2

            Repeater {
                model: root.cells
                delegate: Rectangle {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: Tokens.radiusControl
                    color: modelData.isToday ? Palette.accent : "transparent"

                    Text {
                        anchors.centerIn: parent
                        text: modelData.day
                        font.family: Tokens.fontMono; font.pixelSize: Tokens.textSm
                        font.weight: modelData.isToday ? Font.Bold : Font.Normal
                        font.features: Tokens.tabularFeatures
                        color: modelData.isToday ? Palette.fgOnAccent : Palette.fgPrimary
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Tokens.s2
            PillButton {
                Layout.fillWidth: true; icon: "screenshot_region"; text: "Capture"; compact: true
                onClicked: { ShellState.closeAll(); ShellState.regionSelectorMode = "screenshot"; ShellState.regionSelectorOpen = true; }
            }
            PillButton {
                Layout.fillWidth: true; icon: "wallpaper"; text: "Wallpapers"; compact: true
                onClicked: ShellState.openPanel("wallpaper")
            }
        }
    }
}
