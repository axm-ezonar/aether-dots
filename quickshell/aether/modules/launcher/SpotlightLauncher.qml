import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "launcher"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-launcher"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property string modeTab: "apps"
    property string query: ""
    property int selectedIndex: 0
    property var freqMap: ({})
    property var wallpapers: []

    readonly property var webPrefixes: ({
        "g ": { name: "Google", url: "https://www.google.com/search?q=", icon: "travel_explore" },
        "gh ": { name: "GitHub", url: "https://github.com/search?q=", icon: "code" },
        "aw ": { name: "Arch Wiki", url: "https://wiki.archlinux.org/index.php?search=", icon: "menu_book" },
        "yt ": { name: "YouTube", url: "https://www.youtube.com/results?search_query=", icon: "smart_display" },
        "ddg ": { name: "DuckDuckGo", url: "https://duckduckgo.com/?q=", icon: "search" }
    })

    function fuzzyScore(text: string, needle: string): real {
        if (!needle) return 1;
        const t = text.toLowerCase(), n = needle.toLowerCase();
        if (t === n) return 1000;
        if (t.startsWith(n)) return 600;
        const idx = t.indexOf(n);
        if (idx >= 0) return 350 - idx;
        let qi = 0, score = 0;
        for (let i = 0; i < t.length && qi < n.length; i++) {
            if (t[i] === n[qi]) { qi++; score += 15; }
        }
        return qi === n.length ? score : -1;
    }

    function evalMath(raw: string): string {
        const s = raw.startsWith("=") ? raw.slice(1).trim() : raw.trim();
        if (!s || !/^[0-9+\-*/().%\s^]+$/.test(s) || !/[+\-*/%^]/.test(s)) return "";
        try {
            const val = Function('"use strict"; return (' + s.replace(/\^/g, "**") + ')')();
            if (typeof val === "number" && isFinite(val)) {
                return Number.isInteger(val) ? String(val) : String(Math.round(val * 100000) / 100000);
            }
        } catch (e) {}
        return "";
    }

    readonly property var results: {
        const q = query.trim();
        const out = [];
        if (modeTab === "wallpapers") return [];

        if (q.startsWith(">")) {
            const cmd = q.slice(1).trim();
            out.push({ kind: "shell", title: cmd || "Run shell command", subtitle: "Execute in background session", cmd: cmd, icon: "terminal" });
            return out;
        }

        for (const pfx in webPrefixes) {
            if (query.toLowerCase().startsWith(pfx)) {
                const rest = query.slice(pfx.length).trim();
                const cfg = webPrefixes[pfx];
                out.push({ kind: "web", title: cfg.name + ": " + (rest || "..."), subtitle: cfg.url + rest, url: cfg.url + encodeURIComponent(rest), icon: cfg.icon });
            }
        }

        const calc = evalMath(q);
        if (calc !== "") {
            out.push({ kind: "calc", title: "= " + calc, subtitle: "Press Enter to copy result", value: calc, icon: "calculate" });
        }

        const apps = DesktopEntries.applications.values || [];
        const scored = [];
        for (let i = 0; i < apps.length; i++) {
            const app = apps[i];
            if (!app || app.noDisplay) continue;
            const name = app.name || "";
            const desc = app.genericName || app.comment || "";
            const best = Math.max(fuzzyScore(name, q), q ? fuzzyScore(desc + " " + (app.id || ""), q) * 0.5 : 0);
            if (best < 0) continue;
            scored.push({
                kind: "app", score: best + (freqMap[app.id] || 0) * 45,
                title: name, subtitle: desc || app.id,
                app: app, appId: app.id, iconName: app.icon || ""
            });
        }
        scored.sort((a, b) => b.score - a.score);
        return out.concat(scored.slice(0, 32));
    }

    function activateItem(item) {
        if (!item) return;
        if (item.kind === "app" && item.app) {
            const nextMap = Object.assign({}, freqMap);
            nextMap[item.appId] = (nextMap[item.appId] || 0) + 1;
            freqMap = nextMap;
            saveFreqProc.exec(["python3", "-c",
                "import os,pathlib,sys; p=pathlib.Path(os.environ.get('XDG_CACHE_HOME',str(pathlib.Path.home()/'.cache')))/'aether/app-freq.json'; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(sys.argv[1])",
                JSON.stringify(nextMap)]);
            item.app.execute();
        } else if (item.kind === "calc") {
            copyProc.exec(["wl-copy", item.value]);
            ShellState.showOsd("mode", "Copied " + item.value, 100);
        } else if (item.kind === "shell" && item.cmd) {
            runProc.exec(["setsid", "-f", "bash", "-lc", item.cmd]);
        } else if (item.kind === "web" && item.url) {
            runProc.exec(["setsid", "-f", "xdg-open", item.url]);
        }
        ShellState.closeAll();
    }

    function initOpen() {
        query = "";
        searchInput.text = "";
        selectedIndex = 0;
        modeTab = "apps";
        loadFreqProc.running = true;
        searchInput.forceActiveFocus();
    }

    onIsOpenChanged: if (isOpen) initOpen()
    Component.onCompleted: if (isOpen) initOpen()
    onModeTabChanged: {
        selectedIndex = 0;
        if (modeTab === "wallpapers" && wallpapers.length === 0) {
            wpProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "wallpapers", Config.wallpaperDir]);
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Palette.scrim
        MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() }
    }

    Surface {
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.isOpen ? 104 : 72
        width: 660
        height: 496
        elevation: 2
        radius: Tokens.radiusOuter

        Behavior on y { enabled: Motion.enabled; NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo } }

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            spacing: Tokens.s3

            Surface {
                Layout.fillWidth: true
                Layout.preferredHeight: 48
                elevation: 3
                radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)
                borderAccent: Palette.alpha(Palette.accent, 0.55)

                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: Tokens.s4; anchors.rightMargin: Tokens.s3; spacing: Tokens.s3
                    Icon { name: "search"; size: Tokens.iconLg; color: Palette.accent }
                    TextInput {
                        id: searchInput
                        Layout.fillWidth: true
                        color: Palette.fgPrimary
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textLg; font.weight: Font.Medium
                        selectionColor: Palette.accent; selectedTextColor: Palette.fgOnAccent
                        onTextChanged: { root.query = text; root.selectedIndex = 0; }
                        Keys.onEscapePressed: ShellState.closeAll()
                        Keys.onDownPressed: root.selectedIndex = Math.min(Math.max(0, root.results.length - 1), root.selectedIndex + 1)
                        Keys.onUpPressed: root.selectedIndex = Math.max(0, root.selectedIndex - 1)
                        Keys.onReturnPressed: root.activateItem(root.results[root.selectedIndex])
                        Keys.onTabPressed: root.modeTab = root.modeTab === "apps" ? "wallpapers" : "apps"
                    }
                    Icon {
                        visible: searchInput.text !== ""
                        name: "close"; size: Tokens.iconSm; color: Palette.fgMuted
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: searchInput.text = "" }
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 48
                    visible: searchInput.text === ""
                    text: "Applications, math (=2*16), >command, g/gh/aw search..."
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; color: Palette.fgMuted
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s2
                PillButton { icon: "apps"; text: "Applications"; compact: true; active: root.modeTab === "apps"; onClicked: root.modeTab = "apps" }
                PillButton { icon: "wallpaper"; text: "Wallpapers"; compact: true; active: root.modeTab === "wallpapers"; onClicked: root.modeTab = "wallpapers" }
                Item { Layout.fillWidth: true }
                Text { text: "Tab to switch · Esc to close"; font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; color: Palette.fgMuted }
            }

            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.modeTab !== "wallpapers"
                clip: true
                spacing: Tokens.s1
                model: root.results
                currentIndex: root.selectedIndex

                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    width: ListView.view.width
                    height: 48
                    radius: Tokens.radiusControl
                    readonly property bool selected: index === root.selectedIndex
                    color: selected ? Palette.accentContainer : (rm.containsMouse ? Palette.surfaceHover : "transparent")
                    border.width: selected ? 1 : 0
                    border.color: Palette.alpha(Palette.accent, 0.45)

                    RowLayout {
                        anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s3; spacing: Tokens.s3
                        Loader {
                            sourceComponent: modelData.kind === "app" ? appIconComp : symComp
                            property var itemData: modelData
                        }
                        ColumnLayout {
                            Layout.fillWidth: true; spacing: 2
                            Text {
                                Layout.fillWidth: true; text: modelData.title
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.Medium
                                color: selected ? Palette.fgOnAccentContainer : Palette.fgPrimary; elide: Text.ElideRight
                            }
                            Text {
                                Layout.fillWidth: true; text: modelData.subtitle
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                                color: Palette.fgMuted; elide: Text.ElideRight
                            }
                        }
                        Icon { visible: selected; name: "keyboard_return"; size: Tokens.iconSm; color: Palette.accent }
                    }

                    MouseArea {
                        id: rm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onEntered: root.selectedIndex = index
                        onClicked: root.activateItem(modelData)
                    }
                }
            }

            GridView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.modeTab === "wallpapers"
                clip: true
                cellWidth: 156; cellHeight: 104
                model: {
                    const q = root.query.trim().toLowerCase();
                    return (q ? root.wallpapers.filter(w => w.name.toLowerCase().indexOf(q) >= 0) : root.wallpapers).slice(0, 48);
                }
                delegate: Item {
                    required property var modelData
                    width: 152; height: 100
                    Rectangle {
                        anchors.fill: parent; anchors.margins: Tokens.s1; radius: Tokens.radiusControl; clip: true
                        color: Palette.surfaceRaised
                        border.width: modelData.path === Config.wallpaperCurrent ? 2 : 1
                        border.color: modelData.path === Config.wallpaperCurrent ? Palette.accent : Palette.borderHairline
                        Image { anchors.fill: parent; source: modelData.thumb ? ("file://" + modelData.thumb) : ""; sourceSize: Qt.size(300, 200); fillMode: Image.PreserveAspectCrop; asynchronous: true }
                        MouseArea {
                            anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                            onClicked: { Config.setValue("wallpaper.current", modelData.path); Palette.apply("adaptive", modelData.path); ShellState.closeAll(); }
                        }
                    }
                }
            }
        }
    }

    Component { id: appIconComp; AppIcon { size: 28; appId: itemData.appId; iconName: itemData.iconName } }
    Component {
        id: symComp
        Rectangle {
            width: 28; height: 28; radius: Tokens.radiusControl; color: Palette.accentContainer
            Icon { anchors.centerIn: parent; name: itemData.icon || "search"; size: Tokens.iconMd; color: Palette.fgOnAccentContainer }
        }
    }

    Process {
        id: loadFreqProc
        command: ["sh", "-c", "cat \"${XDG_CACHE_HOME:-$HOME/.cache}/aether/app-freq.json\" 2>/dev/null || echo '{}'"]
        stdout: StdioCollector { onStreamFinished: { try { root.freqMap = JSON.parse(text) || {}; } catch (e) {} } }
    }
    Process { id: saveFreqProc }
    Process { id: copyProc }
    Process { id: runProc }
    Process { id: wpProc; stdout: StdioCollector { onStreamFinished: { try { root.wallpapers = JSON.parse(text) || []; } catch (e) {} } } }
}
