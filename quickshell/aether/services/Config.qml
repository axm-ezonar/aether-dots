pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property string homeDir: Quickshell.env("HOME")
    readonly property string xdgConfig: Quickshell.env("XDG_CONFIG_HOME") || (homeDir + "/.config")
    readonly property string shellDir: xdgConfig + "/quickshell/aether"
    readonly property string configJsonPath: shellDir + "/config.json"
    readonly property string configTomlPath: shellDir + "/config.toml"

    property var raw: ({})
    property bool loaded: false

    readonly property string profile: (raw.general && raw.general.profile) || "glass"
    readonly property int rounding: (raw.general && raw.general.rounding !== undefined) ? raw.general.rounding : 12
    readonly property string fontSans: (raw.general && raw.general.font_sans) || "Inter"
    readonly property string fontMono: (raw.general && raw.general.font_mono) || "JetBrainsMono Nerd Font"
    readonly property string fontIcons: (raw.general && raw.general.font_icons) || "Material Symbols Rounded"
    readonly property bool animationsEnabled: (raw.general && raw.general.animations_enabled !== undefined) ? raw.general.animations_enabled : true
    readonly property bool touchMode: (raw.general && raw.general.touch_mode !== undefined) ? raw.general.touch_mode : true

    readonly property string themeMode: (raw.theme && raw.theme.mode) || "dark"
    readonly property string themePreset: (raw.theme && raw.theme.preset) || "adaptive"
    readonly property string matugenScheme: (raw.theme && raw.theme.matugen_scheme) || "scheme-expressive"
    readonly property real glassOpacity: (raw.theme && raw.theme.glass_opacity !== undefined) ? raw.theme.glass_opacity : 0.78
    readonly property real borderOpacity: (raw.theme && raw.theme.border_opacity !== undefined) ? raw.theme.border_opacity : 0.14

    readonly property string cursorTheme: (raw.cursor && raw.cursor.theme) || "Bibata-Modern-Classic"
    readonly property int cursorSize: (raw.cursor && raw.cursor.size) || 24

    readonly property string screenShader: (raw.display && raw.display.screen_shader) || "none"
    readonly property int idleDimSec: (raw.display && raw.display.idle_dim_sec) || 240
    readonly property int idleLockSec: (raw.display && raw.display.idle_lock_sec) || 360
    readonly property int idleDpmsSec: (raw.display && raw.display.idle_dpms_sec) || 480

    readonly property string wallpaperDir: expandHome((raw.wallpaper && raw.wallpaper.directory) || "~/Pictures/Wallpapers")
    readonly property string wallpaperCurrent: expandHome((raw.wallpaper && raw.wallpaper.current) || "~/Pictures/Wallpapers/daniel-leone-v7daTKlZzaw-unsplash.jpg")
    readonly property string wallpaperTransition: (raw.wallpaper && raw.wallpaper.transition) || "radial"
    readonly property int wallpaperTransitionMs: (raw.wallpaper && raw.wallpaper.transition_ms) || 600
    readonly property var wallpaperFavorites: (raw.wallpaper && raw.wallpaper.favorites) || []
    readonly property bool videoPauseOnBattery: (raw.wallpaper && raw.wallpaper.video_pause_on_battery !== undefined) ? raw.wallpaper.video_pause_on_battery : true
    readonly property bool videoPauseOnFullscreen: (raw.wallpaper && raw.wallpaper.video_pause_on_fullscreen !== undefined) ? raw.wallpaper.video_pause_on_fullscreen : true

    readonly property bool barEnabled: (raw.bar && raw.bar.enabled !== undefined) ? raw.bar.enabled : true
    readonly property int barHeight: (raw.bar && raw.bar.height) || 40
    readonly property bool barFloating: (raw.bar && raw.bar.floating !== undefined) ? raw.bar.floating : true
    readonly property int barMargin: (raw.bar && raw.bar.margin !== undefined) ? raw.bar.margin : 8
    readonly property bool barAutohide: (raw.bar && raw.bar.autohide !== undefined) ? raw.bar.autohide : false
    readonly property var barModulesLeft: (raw.bar && raw.bar.modules_left) || ["launcher", "workspaces", "active_window"]
    readonly property var barModulesRight: (raw.bar && raw.bar.modules_right) || ["telemetry", "wellbeing", "tray", "audio", "network", "battery", "clock", "control_btn"]
    readonly property var barHiddenModules: (raw.bar && raw.bar.hidden_modules) || []
    readonly property var barModuleAccents: (raw.bar && raw.bar.module_accents) || ({})

    readonly property bool dockEnabled: (raw.dock && raw.dock.enabled !== undefined) ? raw.dock.enabled : true
    readonly property bool dockAutohide: (raw.dock && raw.dock.autohide !== undefined) ? raw.dock.autohide : true
    readonly property int dockHeight: (raw.dock && raw.dock.height) || 56
    readonly property int dockIconSize: (raw.dock && raw.dock.icon_size) || 36
    readonly property real dockMagnification: (raw.dock && raw.dock.magnification) || 1.28
    readonly property var dockPinnedApps: (raw.dock && raw.dock.pinned_apps) || ["kitty", "brave-origin", "vesktop", "antigravity"]

    readonly property string weatherCity: (raw.dashboard && raw.dashboard.weather_city) || "Auto"
    readonly property real weatherLat: (raw.dashboard && raw.dashboard.weather_lat) || 0.0
    readonly property real weatherLon: (raw.dashboard && raw.dashboard.weather_lon) || 0.0

    readonly property bool gammaEnabled: (raw.gamma && raw.gamma.enabled) || false
    readonly property int gammaTemperature: (raw.gamma && raw.gamma.temperature) || 6500
    readonly property int gammaNightTemperature: (raw.gamma && raw.gamma.night_temperature) || 4000
    readonly property bool gammaAutoSchedule: (raw.gamma && raw.gamma.auto_schedule) || false
    readonly property string gammaSunrise: (raw.gamma && raw.gamma.sunrise) || "07:00"
    readonly property string gammaSunset: (raw.gamma && raw.gamma.sunset) || "20:00"

    readonly property bool dnd: (raw.notifications && raw.notifications.dnd) || false
    readonly property int notifTimeoutMs: (raw.notifications && raw.notifications.timeout_ms) || 5000
    readonly property int notifMaxToasts: (raw.notifications && raw.notifications.max_toasts) || 4
    readonly property int notifHistoryLimit: (raw.notifications && raw.notifications.history_limit) || 50

    readonly property bool wellbeingEnabled: (raw.wellbeing && raw.wellbeing.enabled !== undefined) ? raw.wellbeing.enabled : true
    readonly property int wellbeingGoalMinutes: (raw.wellbeing && raw.wellbeing.daily_goal_minutes) || 360

    readonly property var lockscreen: raw.lockscreen || ({
        show_clock: true, show_date: true, show_weather: true, show_media: true, show_fprint: true,
        clock_align: "center", clock_y_ratio: 0.24, clock_size: 84, clock_format: "HH:mm", blur_radius: 48
    })

    readonly property var plugins: raw.plugins || ({
        visualizer: true, screentime: true, weather: true, clipboard: true,
        dock: true, notifications: true, osd: true, touch_gestures: true
    })

    readonly property bool gameMode: (raw.modes && raw.modes.game_mode) || false
    readonly property bool focusMode: (raw.modes && raw.modes.focus_mode) || false

    function expandHome(p: string): string {
        if (!p) return "";
        return p.startsWith("~/") ? (homeDir + p.slice(1)) : p;
    }

    function moduleAccent(modId: string, fallbackColor: color): color {
        const custom = barModuleAccents && barModuleAccents[modId];
        return (custom && custom.length >= 4) ? Qt.color(custom) : fallbackColor;
    }

    function isModuleVisible(modId: string): bool {
        return !barHiddenModules || barHiddenModules.indexOf(modId) === -1;
    }

    function pluginEnabled(name: string): bool {
        return !plugins || plugins[name] !== false;
    }

    function setValue(dottedKey: string, val) {
        setterProc.exec(["python3", shellDir + "/tools/aether-config.py", "set", dottedKey, JSON.stringify(val)]);
    }

    function parseConfig() {
        try {
            const txt = jsonView.text();
            if (txt && txt.trim().length > 0) {
                raw = JSON.parse(txt);
                loaded = true;
            }
        } catch (e) {}
    }

    FileView {
        id: jsonView
        path: root.configJsonPath
        watchChanges: true
        blockLoading: true
        onLoaded: root.parseConfig()
        onFileChanged: reload()
    }

    FileView {
        id: tomlWatcher
        path: root.configTomlPath
        watchChanges: true
        onFileChanged: syncProc.running = true
    }

    Process { id: syncProc; command: ["python3", root.shellDir + "/tools/aether-config.py", "sync"] }
    Process { id: setterProc }

    Component.onCompleted: parseConfig()
}
