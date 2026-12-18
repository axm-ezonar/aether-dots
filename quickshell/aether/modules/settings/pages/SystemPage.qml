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

        Text { text: "Plugins, Dock & Power Hygiene"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

        SectionCard {
            Layout.fillWidth: true
            title: "Subsystems"

            ToggleRow { title: "PipeWire Audio Spectrum"; subtitle: "Runs only when expanded and playing"; checked: Config.pluginEnabled("visualizer"); onToggled: v => Config.setValue("plugins.visualizer", v) }
            ToggleRow { title: "Wellbeing Screen-Time Ring"; checked: Config.pluginEnabled("screentime"); onToggled: v => Config.setValue("plugins.screentime", v) }
            ToggleRow { title: "Open-Meteo Weather"; checked: Config.pluginEnabled("weather"); onToggled: v => Config.setValue("plugins.weather", v) }
            ToggleRow { title: "Clipboard History"; checked: Config.pluginEnabled("clipboard"); onToggled: v => Config.setValue("plugins.clipboard", v) }
            ToggleRow { title: "Floating Dock"; checked: Config.pluginEnabled("dock"); onToggled: v => Config.setValue("plugins.dock", v) }
            ToggleRow { title: "Notification Toasts"; checked: Config.pluginEnabled("notifications"); onToggled: v => Config.setValue("plugins.notifications", v) }
            ToggleRow { title: "OSD Pills"; checked: Config.pluginEnabled("osd"); onToggled: v => Config.setValue("plugins.osd", v) }
            ToggleRow { title: "Touch Edge Swipe Gestures"; checked: Config.pluginEnabled("touch_gestures"); onToggled: v => Config.setValue("plugins.touch_gestures", v) }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Dock & Wallpaper Power Rules"

            ToggleRow { title: "Dock Auto-Hide"; checked: Config.dockAutohide; onToggled: v => Config.setValue("dock.autohide", v) }
            ToggleRow { title: "Pause Video Wallpapers on Battery"; checked: Config.videoPauseOnBattery; onToggled: v => Config.setValue("wallpaper.video_pause_on_battery", v) }
            ToggleRow { title: "Pause Video Wallpapers in Fullscreen"; checked: Config.videoPauseOnFullscreen; onToggled: v => Config.setValue("wallpaper.video_pause_on_fullscreen", v) }

            SliderRow {
                label: "Dock Hover Magnification"
                valueText: Config.dockMagnification.toFixed(2) + "x"
                from: 1.0; to: 1.5; value: Config.dockMagnification; liveUpdate: false
                onReleasedValue: v => Config.setValue("dock.magnification", Math.round(v * 100) / 100)
            }

            SliderRow {
                label: "Daily Screen-Time Goal"
                valueText: Math.round(Config.wellbeingGoalMinutes / 60) + " h"
                from: 60; to: 720; value: Config.wellbeingGoalMinutes; accent: Palette.tertiary; liveUpdate: false
                onReleasedValue: v => Config.setValue("wellbeing.daily_goal_minutes", Math.round(v / 30) * 30)
            }
        }
    }
}
