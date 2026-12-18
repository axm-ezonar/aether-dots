pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../services"

Singleton {
    id: root

    readonly property string palettePath: Config.shellDir + "/palette.json"
    property var raw: ({})
    property var c: raw.colors || ({})

    readonly property string mode: raw.mode || Config.themeMode
    readonly property string preset: raw.preset || Config.themePreset
    readonly property bool isDark: mode !== "light"
    readonly property bool isGlass: Config.profile === "glass" && !ShellState.focusMode && !ShellState.gameMode

    readonly property color bg: c.background || "#0f141c"
    readonly property color surf0: c.surface_lowest || "#0a0e14"
    readonly property color surf1: c.surface || "#131922"
    readonly property color surf2: c.surface_container || "#1d2735"
    readonly property color surf3: c.surface_high || "#253142"
    readonly property color surf4: c.surface_highest || "#303e52"

    readonly property real baseAlpha: {
        if (ShellState.focusMode) return 0.96;
        if (ShellState.gameMode) return 0.94;
        if (!isGlass) return 0.92;
        return Config.glassOpacity;
    }

    // 4-step tonal elevation hierarchy.
    readonly property color surfaceBase: alpha(surf1, baseAlpha)
    readonly property color surfaceRaised: alpha(surf2, Math.min(0.96, baseAlpha + 0.06))
    readonly property color surfaceOverlay: alpha(surf1, Math.min(0.96, baseAlpha + 0.14))
    readonly property color surfaceInteractive: alpha(surf3, Math.min(0.98, baseAlpha + 0.10))
    readonly property color surfaceHover: alpha(surf4, Math.min(0.98, baseAlpha + 0.14))

    readonly property color accent: c.primary || "#8cb8e8"
    readonly property color fgOnAccent: c.on_primary || "#0c131d"
    readonly property color accentContainer: c.primary_container || "#223b57"
    readonly property color fgOnAccentContainer: c.on_primary_container || "#d9ecff"

    readonly property color secondary: c.secondary || "#95adc9"
    readonly property color tertiary: c.tertiary || "#a5b8d9"
    readonly property color danger: c.error || "#e5737b"
    readonly property color fgOnDanger: c.on_error || "#1a0b0d"

    readonly property color fgPrimary: c.on_surface || "#e5ecf5"
    readonly property color fgMuted: c.on_surface_variant || "#96a6ba"
    readonly property color outline: c.outline || "#5a6b82"
    readonly property color outlineSubtle: c.outline_variant || "#2f3d50"

    readonly property color borderHairline: isDark
        ? Qt.rgba(1.0, 1.0, 1.0, Math.min(0.16, Math.max(0.08, Config.borderOpacity)))
        : Qt.rgba(0.0, 0.0, 0.0, Math.min(0.14, Math.max(0.08, Config.borderOpacity)))
    readonly property color highlightTop: isDark
        ? Qt.rgba(1.0, 1.0, 1.0, isGlass ? 0.14 : 0.05)
        : Qt.rgba(1.0, 1.0, 1.0, isGlass ? 0.45 : 0.15)
    readonly property color scrim: Qt.rgba(0.0, 0.0, 0.0, isDark ? 0.36 : 0.22)

    function alpha(col: color, a: real): color {
        return Qt.rgba(col.r, col.g, col.b, Math.max(0.0, Math.min(1.0, a)));
    }

    function apply(arg: string, extra: string) {
        const cmd = ["python3", Config.shellDir + "/tools/aether-theme.py", arg];
        if (extra && extra.length > 0) cmd.push(extra);
        themeProc.exec(cmd);
    }

    function loadPalette() {
        try {
            const txt = paletteFile.text();
            if (txt && txt.trim().length > 0) raw = JSON.parse(txt);
        } catch (e) {}
    }

    FileView {
        id: paletteFile
        path: root.palettePath
        watchChanges: true
        blockLoading: true
        onLoaded: root.loadPalette()
        onFileChanged: reload()
    }

    Process { id: themeProc }

    Component.onCompleted: loadPalette()
}
