import QtQuick
import QtQuick.Layouts
import "../../../theme"
import "../../../services"
import "../../../components"

Flickable {
    id: root

    clip: true
    contentHeight: col.implicitHeight + Tokens.s4
    boundsBehavior: Flickable.StopAtBounds

    property int selectedSize: Config.cursorSize

    Component.onCompleted: CursorService.refresh()

    ColumnLayout {
        id: col
        width: parent.width - Tokens.s2
        spacing: Tokens.s4

        Text { text: "Cursor & Pointer"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

        SectionCard {
            Layout.fillWidth: true
            title: "Installed Cursor Themes"
            subtitle: "Syncs live to Hyprland, GTK3, GTK4, and XCURSOR environment"

            Flow {
                Layout.fillWidth: true
                spacing: Tokens.s2
                Repeater {
                    model: CursorService.themes
                    delegate: PillButton {
                        required property string modelData
                        icon: Config.cursorTheme === modelData ? "check_circle" : "mouse"
                        text: modelData
                        active: Config.cursorTheme === modelData
                        onClicked: CursorService.apply(modelData, root.selectedSize)
                    }
                }
            }

            SliderRow {
                label: "Cursor Size"
                valueText: root.selectedSize + " px"
                from: 16; to: 48; value: root.selectedSize
                liveUpdate: false
                onMoved: v => root.selectedSize = Math.round(v / 4) * 4
                onReleasedValue: v => {
                    const sz = Math.round(v / 4) * 4;
                    root.selectedSize = sz;
                    CursorService.apply(Config.cursorTheme, sz);
                }
            }
        }
    }
}
