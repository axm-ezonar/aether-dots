pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Services.UPower

Singleton {
    id: root

    property string timeStr: Qt.formatTime(new Date(), "HH:mm")
    property string timeSecStr: Qt.formatTime(new Date(), "HH:mm:ss")
    property string dateStr: Qt.formatDate(new Date(), "ddd, MMM d")
    property string fullDateStr: Qt.formatDate(new Date(), "dddd, MMMM d, yyyy")

    property int cpuUsage: 0
    property int ramUsage: 0
    property real ramUsedGb: 0.0
    property real ramTotalGb: 32.0
    property int cpuTemp: 45
    property var cpuHistory: [12, 14, 11, 16, 15, 13, 12, 14, 15, 12, 14, 13, 15, 14, 12, 13]
    property var ramHistory: [24, 24, 25, 25, 25, 26, 26, 25, 25, 26, 26, 26, 26, 27, 26, 26]
    property var tempHistory: [45, 45, 46, 46, 47, 46, 45, 46, 47, 46, 46, 47, 47, 46, 46, 45]

    property real _prevIdle: 0
    property real _prevTotal: 0

    readonly property var batDev: UPower.displayDevice
    readonly property int batteryPercent: batDev ? Math.round((batDev.percentage || 0) * 100) : 100
    readonly property bool onBattery: UPower.onBattery
    readonly property bool batteryCharging: batDev ? (batDev.state === UPowerDeviceState.Charging) : false
    readonly property real batteryWatts: batDev ? Math.abs(batDev.changeRate || 0) : 0.0
    readonly property int batteryHealth: batDev && batDev.healthPercentage > 0 ? Math.round(batDev.healthPercentage) : 75

    readonly property int powerProfile: PowerProfiles.profile
    property int brightness: 80
    property int _maxBrightness: 24242

    property bool wifiEnabled: true
    property string wifiSsid: ""
    property int wifiSignal: 0
    property bool btPowered: false

    property var weather: ({
        ok: false, city: "Local", temp: 0, feelsLike: 0, humidity: 0, wind: 0,
        description: "Loading", icon: "partly_cloudy_day", forecast: []
    })

    property int screenTimeMinutes: 0

    readonly property string activeWindowTitle: {
        const tl = Hyprland.activeToplevel;
        return (tl && tl.title) ? tl.title : "Desktop";
    }
    readonly property string activeWindowClass: {
        const tl = Hyprland.activeToplevel;
        return (tl && tl.wayland && tl.wayland.appId) ? tl.wayland.appId : "";
    }

    function setPowerProfile(prof: int) {
        PowerProfiles.profile = prof;
        const label = prof === PowerProfile.PowerSaver ? "Power Saver"
            : (prof === PowerProfile.Performance ? "Performance" : "Balanced");
        ShellState.showOsd("mode", "Power: " + label, prof === PowerProfile.Performance ? 100 : (prof === PowerProfile.Balanced ? 60 : 25));
    }

    function setBrightness(pct: real) {
        const clamped = Math.max(5, Math.min(100, Math.round(pct)));
        brightness = clamped;
        brightSetProc.exec(["brightnessctl", "set", clamped + "%"]);
    }

    function refreshBrightness() {
        brightCurFile.reload();
    }

    function refreshWeather() {
        if (!Config.pluginEnabled("weather")) return;
        weatherProc.exec([
            "python3", Config.shellDir + "/tools/aether-sys.py", "weather",
            String(Config.weatherLat), String(Config.weatherLon), Config.weatherCity
        ]);
    }

    function syncRecordingStatus() {
        recStatusProc.running = true;
    }

    function pushHistory(arr, val: int) {
        const next = arr.slice(1);
        next.push(val);
        return next;
    }

    Timer {
        interval: 1000
        repeat: true
        running: true
        onTriggered: {
            const now = new Date();
            root.timeStr = Qt.formatTime(now, "HH:mm");
            root.timeSecStr = Qt.formatTime(now, "HH:mm:ss");
            root.dateStr = Qt.formatDate(now, "ddd, MMM d");
            root.fullDateStr = Qt.formatDate(now, "dddd, MMMM d, yyyy");
        }
    }

    Timer {
        interval: ShellState.activePanel === "dashboard" ? 2000 : 4000
        repeat: true
        running: !ShellState.gameMode && (!ShellState.isFullscreen || ShellState.activePanel === "dashboard")
        triggeredOnStart: true
        onTriggered: {
            statFile.reload();
            memFile.reload();
            tempFile.reload();
        }
    }

    FileView {
        id: statFile
        path: "/proc/stat"
        onLoaded: {
            const p = (text().split("\n")[0] || "").trim().split(/\s+/);
            if (p.length >= 5) {
                const idle = Number(p[4]) + (Number(p[5]) || 0);
                let total = 0;
                for (let i = 1; i < Math.min(p.length, 9); i++) total += Number(p[i]) || 0;
                if (root._prevTotal > 0 && total > root._prevTotal) {
                    const pct = Math.max(0, Math.min(100, Math.round((1 - (idle - root._prevIdle) / (total - root._prevTotal)) * 100)));
                    root.cpuUsage = pct;
                    root.cpuHistory = root.pushHistory(root.cpuHistory, pct);
                }
                root._prevIdle = idle;
                root._prevTotal = total;
            }
        }
    }

    FileView {
        id: memFile
        path: "/proc/meminfo"
        onLoaded: {
            let total = 0, avail = 0;
            for (const l of text().split("\n")) {
                if (l.startsWith("MemTotal:")) total = parseInt(l.split(/\s+/)[1], 10);
                else if (l.startsWith("MemAvailable:")) avail = parseInt(l.split(/\s+/)[1], 10);
            }
            if (total > 0) {
                const used = total - avail;
                const pct = Math.round((used / total) * 100);
                root.ramUsage = pct;
                root.ramUsedGb = Math.round((used / 1048576) * 10) / 10;
                root.ramTotalGb = Math.round((total / 1048576) * 10) / 10;
                root.ramHistory = root.pushHistory(root.ramHistory, pct);
            }
        }
    }

    FileView {
        id: tempFile
        path: "/sys/class/thermal/thermal_zone6/temp"
        onLoaded: {
            const v = parseInt(text().trim(), 10);
            if (!isNaN(v)) {
                const c = Math.round(v / 1000);
                root.cpuTemp = c;
                root.tempHistory = root.pushHistory(root.tempHistory, c);
            }
        }
    }

    // Event-driven sysfs backlight tracking avoids spawning brightnessctl on read.
    FileView {
        id: brightMaxFile
        path: "/sys/class/backlight/intel_backlight/max_brightness"
        blockLoading: true
        onLoaded: {
            const v = parseInt(text().trim(), 10);
            if (!isNaN(v) && v > 0) root._maxBrightness = v;
        }
    }

    FileView {
        id: brightCurFile
        path: "/sys/class/backlight/intel_backlight/brightness"
        watchChanges: true
        onLoaded: {
            const v = parseInt(text().trim(), 10);
            if (!isNaN(v) && root._maxBrightness > 0) {
                root.brightness = Math.round((v / root._maxBrightness) * 100);
            }
        }
        onFileChanged: reload()
    }

    Process { id: brightSetProc }

    Timer {
        interval: 20000
        repeat: true
        running: !ShellState.gameMode
        triggeredOnStart: true
        onTriggered: netProc.running = true
    }

    Process {
        id: netProc
        command: ["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    root.wifiEnabled = Boolean(d.enabled);
                    const active = (d.networks || []).find(n => n.active);
                    root.wifiSsid = active ? active.ssid : "";
                    root.wifiSignal = active ? active.signal : 0;
                } catch (e) {}
            }
        }
    }

    Timer {
        interval: 1200000
        repeat: true
        running: Config.pluginEnabled("weather")
        triggeredOnStart: true
        onTriggered: root.refreshWeather()
    }

    Process {
        id: weatherProc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const obj = JSON.parse(text);
                    if (obj) root.weather = obj;
                } catch (e) {}
            }
        }
    }

    Timer {
        interval: 60000
        repeat: true
        running: Config.wellbeingEnabled && Config.pluginEnabled("screentime") && !ShellState.screenLocked
        onTriggered: stTickProc.running = true
    }

    Process {
        id: stTickProc
        command: ["python3", Config.shellDir + "/tools/aether-sys.py", "screentime", "--tick"]
        stdout: StdioCollector { onStreamFinished: { try { root.screenTimeMinutes = JSON.parse(text).minutes || 0; } catch (e) {} } }
    }

    Process {
        id: stReadProc
        command: ["python3", Config.shellDir + "/tools/aether-sys.py", "screentime"]
        stdout: StdioCollector { onStreamFinished: { try { root.screenTimeMinutes = JSON.parse(text).minutes || 0; } catch (e) {} } }
    }

    Process {
        id: recStatusProc
        command: ["python3", Config.shellDir + "/tools/aether-screenshot.py", "record", "status"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    ShellState.isRecording = Boolean(d.recording);
                    ShellState.recordingStartEpoch = d.startedAt || 0;
                    if (!d.recording) ShellState.recordingSeconds = 0;
                } catch (e) {}
            }
        }
    }

    Timer {
        interval: 300000
        repeat: true
        running: Config.gammaAutoSchedule
        triggeredOnStart: true
        onTriggered: {
            const now = new Date();
            const cur = now.getHours() * 60 + now.getMinutes();
            const parseHM = s => { const p = (s || "20:00").split(":"); return (parseInt(p[0], 10) || 0) * 60 + (parseInt(p[1], 10) || 0); };
            const isNight = cur >= parseHM(Config.gammaSunset) || cur < parseHM(Config.gammaSunrise);
            gammaProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "gamma", isNight ? String(Config.gammaNightTemperature) : "off"]);
        }
    }
    Process { id: gammaProc }

    Component.onCompleted: {
        brightMaxFile.reload();
        brightCurFile.reload();
        stReadProc.running = true;
        syncRecordingStatus();
    }
}
