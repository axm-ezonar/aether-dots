pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    property var entries: []
    property string lastQuery: ""

    function refresh(query: string) {
        lastQuery = query;
        listProc.exec(["python3", Config.shellDir + "/tools/aether-clipd.py", "list", lastQuery]);
    }

    function copyItem(id: int) {
        actProc.exec(["python3", Config.shellDir + "/tools/aether-clipd.py", "copy", String(id)]);
        ShellState.showOsd("mode", "Copied to clipboard", 100);
    }

    function togglePin(id: int) {
        actProc.exec(["python3", Config.shellDir + "/tools/aether-clipd.py", "pin", String(id)]);
        delayedRefresh.restart();
    }

    function deleteItem(id: int) {
        actProc.exec(["python3", Config.shellDir + "/tools/aether-clipd.py", "delete", String(id)]);
        delayedRefresh.restart();
    }

    function clearAll(includePinned: bool) {
        const cmd = ["python3", Config.shellDir + "/tools/aether-clipd.py", "clear"];
        if (includePinned) cmd.push("--all");
        actProc.exec(cmd);
        delayedRefresh.restart();
    }

    Process {
        id: listProc
        stdout: StdioCollector {
            onStreamFinished: { try { root.entries = JSON.parse(text) || []; } catch (e) {} }
        }
    }

    Process { id: actProc }
    Timer { id: delayedRefresh; interval: 150; onTriggered: root.refresh(root.lastQuery) }
}
