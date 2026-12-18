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

    ColumnLayout {
        id: col
        width: parent.width - Tokens.s2
        spacing: Tokens.s4

        Text { text: "Appearance"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

        SectionCard {
            Layout.fillWidth: true
            title: "Surface Style & Color Palette"
            subtitle: "Atomically themes Aether, Hyprland, Kitty, Fish, btop, GTK, and Qt"

            RowLayout {
                Layout.fillWidth: true; spacing: Tokens.s2
                PillButton { Layout.fillWidth: true; icon: "blur_on"; text: "Glass"; active: Config.profile === "glass"; onClicked: Config.setValue("general.profile", "glass") }
                PillButton { Layout.fillWidth: true; icon: "layers"; text: "Solid"; active: Config.profile === "solid"; onClicked: Config.setValue("general.profile", "solid") }
                PillButton { Layout.fillWidth: true; icon: "crop_square"; text: "Minimal"; active: Config.profile === "minimal"; onClicked: Config.setValue("general.profile", "minimal") }
                IconButton { icon: Palette.isDark ? "dark_mode" : "light_mode"; active: true; onClicked: Palette.apply(Palette.isDark ? "light" : "dark", "") }
            }

            Flow {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: [
                        { id: "adaptive", label: "Adaptive" },
                        { id: "obsidian", label: "Obsidian" },
                        { id: "slate", label: "Slate" },
                        { id: "dusk", label: "Dusk" },
                        { id: "parchment", label: "Parchment" },
                        { id: "ember", label: "Ember" }
                    ]
                    delegate: PillButton {
                        required property var modelData
                        text: modelData.label; compact: true
                        active: Palette.preset === modelData.id
                        onClicked: Palette.apply(modelData.id, "")
                    }
                }
            }

            DropdownRow {
                title: "Wallpaper Extraction Algorithm"
                subtitle: "Active when Adaptive palette is selected"
                currentValue: Config.matugenScheme
                options: [
                    { id: "scheme-expressive", label: "Expressive" },
                    { id: "scheme-tonal-spot", label: "Tonal Spot" },
                    { id: "scheme-vibrant", label: "Vibrant" },
                    { id: "scheme-fidelity", label: "Fidelity" },
                    { id: "scheme-content", label: "Content" },
                    { id: "scheme-neutral", label: "Neutral" },
                    { id: "scheme-monochrome", label: "Monochrome" }
                ]
                onSelected: val => Palette.apply("scheme", val)
            }

            RowLayout {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: [
                        { label: "Accent", col: Palette.accent, fg: Palette.fgOnAccent },
                        { label: "Secondary", col: Palette.secondary, fg: Palette.fgOnAccent },
                        { label: "Tertiary", col: Palette.tertiary, fg: Palette.fgOnAccent },
                        { label: "Raised", col: Palette.surfaceRaised, fg: Palette.fgPrimary },
                        { label: "Danger", col: Palette.danger, fg: Palette.fgOnDanger }
                    ]
                    delegate: Rectangle {
                        required property var modelData
                        Layout.fillWidth: true; Layout.preferredHeight: 28; radius: Tokens.radiusControl
                        color: modelData.col; border.width: 1; border.color: Palette.borderHairline
                        Text { anchors.centerIn: parent; text: modelData.label; font.family: Tokens.fontMono; font.pixelSize: 10; font.weight: Font.DemiBold; color: modelData.fg }
                    }
                }
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Geometry & Translucency"

            SliderRow {
                label: "Corner Radius (Hyprland Sync)"
                valueText: Config.rounding + " px"
                from: 0; to: 20; value: Config.rounding; liveUpdate: false
                onReleasedValue: v => Config.setValue("general.rounding", Math.round(v))
            }

            SliderRow {
                label: "Glass Surface Opacity"
                valueText: Math.round(Config.glassOpacity * 100) + "%"
                from: 0.45; to: 0.96; value: Config.glassOpacity; liveUpdate: false
                onReleasedValue: v => Config.setValue("theme.glass_opacity", Math.round(v * 100) / 100)
            }

            SliderRow {
                label: "Hairline Border Contrast"
                valueText: Math.round(Config.borderOpacity * 100) + "%"
                from: 0.08; to: 0.22; value: Config.borderOpacity; liveUpdate: false
                onReleasedValue: v => Config.setValue("theme.border_opacity", Math.round(v * 100) / 100)
            }

            ToggleRow { title: "Floating Top Bar"; checked: Config.barFloating; onToggled: v => Config.setValue("bar.floating", v) }
            ToggleRow { title: "Auto-Hide Top Bar"; checked: Config.barAutohide; onToggled: v => Config.setValue("bar.autohide", v) }
            ToggleRow { title: "Animations"; checked: Config.animationsEnabled; onToggled: v => Config.setValue("general.animations_enabled", v) }
            ToggleRow { title: "Touchscreen Ergonomics"; subtitle: "Larger hit targets and edge swipe gestures"; checked: Config.touchMode; onToggled: v => Config.setValue("general.touch_mode", v) }
        }
    }
}
