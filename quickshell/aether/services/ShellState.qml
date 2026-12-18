pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland

Singleton {
    id: root

    property string activePanel: ""
    property bool islandExpanded: false
    property bool screenLocked: false
    property bool regionSelectorOpen: false
    property string regionSelectorMode: "screenshot"

    property bool gameMode: Config.gameMode
    property bool focusMode: Config.focusMode
    property bool caffeineActive: false

    property bool isRecording: false
    property int recordingStartEpoch: 0
    property int recordingSeconds: 0

    readonly property bool isFullscreen: {
        const ws = Hyprland.focusedWorkspace;
        return ws ? Boolean(ws.hasFullscreen) : false;
    }

    readonly property bool cullEffects: isFullscreen || gameMode || focusMode
    readonly property bool anyPopupOpen: activePanel !== "" || islandExpanded || regionSelectorOpen

    property bool osdVisible: false
    property string osdKind: "volume"
    property string osdLabel: ""
    property int osdValue: 0

    property string islandNoticeTitle: ""
    property string islandNoticeBody: ""
    property bool islandNoticeActive: false

    function togglePanel(name: string) {
        if (activePanel === name) {
            activePanel = "";
        } else {
            islandExpanded = false;
            activePanel = name;
        }
    }

    function openPanel(name: string) {
        islandExpanded = false;
        activePanel = name;
    }

    function closeAll() {
        activePanel = "";
        islandExpanded = false;
        regionSelectorOpen = false;
    }

    function showOsd(kind: string, label: string, value: int) {
        if (!Config.pluginEnabled("osd")) return;
        osdKind = kind;
        osdLabel = label;
        osdValue = Math.max(0, Math.min(150, value));
        osdVisible = true;
        osdTimer.restart();
    }

    function pulseIslandNotice(title: string, body: string) {
        if (Config.dnd || gameMode) return;
        islandNoticeTitle = title;
        islandNoticeBody = body;
        islandNoticeActive = true;
        noticeTimer.restart();
    }

    Timer {
        id: osdTimer
        interval: 2000
        onTriggered: root.osdVisible = false
    }

    Timer {
        id: noticeTimer
        interval: 3200
        onTriggered: root.islandNoticeActive = false
    }

    Timer {
        interval: 1000
        repeat: true
        running: root.isRecording
        onTriggered: {
            if (root.recordingStartEpoch > 0) {
                root.recordingSeconds = Math.max(0, Math.floor(Date.now() / 1000) - root.recordingStartEpoch);
            } else {
                root.recordingSeconds += 1;
            }
        }
    }
}
