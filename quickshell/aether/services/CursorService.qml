pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    property var themes: ["Bibata-Modern-Classic", "Bibata-Modern-Ice", "Adwaita"]

    function refresh() {
        listProc.running = true;
    }

    function apply(theme: string, size: int) {
        applyProc.exec(["python3", Config.shellDir + "/tools/aether-cursor.py", "set", theme, String(size)]);
        ShellState.showOsd("mode", "Cursor: " + theme + " (" + size + "px)", 100);
    }

    Process {
        id: listProc
        command: ["python3", Config.shellDir + "/tools/aether-cursor.py", "list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const parsed = JSON.parse(text);
                    if (parsed && parsed.length > 0) root.themes = parsed;
                } catch (e) {}
            }
        }
    }

    Process { id: applyProc }
    Component.onCompleted: refresh()
}
