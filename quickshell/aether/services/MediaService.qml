pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris

Singleton {
    id: root

    readonly property var players: Mpris.players.values || []
    readonly property MprisPlayer activePlayer: {
        if (!players || players.length === 0) return null;
        for (let i = 0; i < players.length; i++) {
            if (players[i] && players[i].isPlaying) return players[i];
        }
        return players[0] || null;
    }

    readonly property bool hasPlayer: activePlayer !== null && (isPlaying || Boolean(activePlayer.trackTitle && activePlayer.trackTitle.trim().length > 0))
    readonly property bool isPlaying: activePlayer ? activePlayer.isPlaying : false
    readonly property string title: (activePlayer && activePlayer.trackTitle) ? activePlayer.trackTitle : "Nothing Playing"
    readonly property string artist: (activePlayer && activePlayer.trackArtist) ? activePlayer.trackArtist : ""
    readonly property string album: (activePlayer && activePlayer.trackAlbum) ? activePlayer.trackAlbum : ""
    readonly property string artUrl: (activePlayer && activePlayer.trackArtUrl) ? activePlayer.trackArtUrl : ""
    readonly property real length: (activePlayer && activePlayer.length > 0) ? activePlayer.length : 0
    property real position: activePlayer ? (activePlayer.position || 0) : 0

    property var bars: [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]
    readonly property bool visualizerWanted: Config.pluginEnabled("visualizer")
        && !ShellState.cullEffects
        && isPlaying
        && (ShellState.islandExpanded || ShellState.activePanel === "dashboard")

    function togglePlay() { if (activePlayer) activePlayer.togglePlaying(); }
    function next() { if (activePlayer) activePlayer.next(); }
    function previous() { if (activePlayer) activePlayer.previous(); }
    function seekTo(sec: real) {
        if (!activePlayer || !activePlayer.canSeek) return;
        activePlayer.seek(sec - (activePlayer.position || 0));
        position = sec;
    }

    function formatTime(sec: real): string {
        if (!sec || sec < 0) return "0:00";
        const s = Math.floor(sec);
        const m = Math.floor(s / 60);
        const r = s % 60;
        return m + ":" + (r < 10 ? "0" : "") + r;
    }

    Timer {
        interval: 500
        repeat: true
        running: root.isPlaying && (ShellState.islandExpanded || ShellState.activePanel === "dashboard" || ShellState.screenLocked)
        onTriggered: if (root.activePlayer) root.position = root.activePlayer.position || 0
    }

    onActivePlayerChanged: position = activePlayer ? (activePlayer.position || 0) : 0

    Process {
        id: visProc
        command: [Config.shellDir + "/tools/aether-vis"]
        running: root.visualizerWanted
        stdout: SplitParser {
            onRead: line => {
                const parts = line.trim().split(" ");
                if (parts.length >= 16) {
                    const out = [];
                    for (let i = 0; i < 24; i++) out.push(i < parts.length ? (parseFloat(parts[i]) || 0) : 0);
                    root.bars = out;
                }
            }
        }
    }

    onVisualizerWantedChanged: {
        if (!visualizerWanted) bars = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
    }
}
