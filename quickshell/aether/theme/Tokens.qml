pragma Singleton
import QtQuick
import Quickshell
import "../services"

Singleton {
    id: root

    // Strict 8pt spatial grid tokens.
    readonly property int s1: 4
    readonly property int s2: 8
    readonly property int s3: 12
    readonly property int s4: 16
    readonly property int s5: 20
    readonly property int s6: 24
    readonly property int s8: 32

    // Typography hierarchy.
    readonly property string fontSans: Config.fontSans
    readonly property string fontMono: Config.fontMono
    readonly property string fontIcons: Config.fontIcons
    readonly property var tabularFeatures: ({ "tnum": 1 })

    readonly property int textXs: 11
    readonly property int textSm: 12
    readonly property int textMd: 13
    readonly property int textLg: 15
    readonly property int textXl: 18
    readonly property int textDisplay: 28

    // Optical vector icon sizes.
    readonly property int iconSm: 16
    readonly property int iconMd: 18
    readonly property int iconLg: 20
    readonly property int iconXl: 24

    // Base corner radii synced with Hyprland rounding.
    readonly property bool sharp: Config.profile === "minimal" || ShellState.focusMode
    readonly property int radiusOuter: sharp ? 4 : Math.max(8, Config.rounding + 4)
    readonly property int radiusCard: sharp ? 4 : Math.max(6, Config.rounding)
    readonly property int radiusControl: sharp ? 4 : innerRadius(radiusCard, s1)
    readonly property int radiusPill: sharp ? 4 : 999

    readonly property int touchTarget: Config.touchMode ? 36 : 32

    function innerRadius(outerRadius: int, containerPadding: int): int {
        return Math.max(4, outerRadius - containerPadding);
    }
}
