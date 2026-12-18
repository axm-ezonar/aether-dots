import QtQuick
import QtMultimedia
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"

PanelWindow {
    id: root

    visible: true
    WlrLayershell.namespace: "aether-wallpaper"
    WlrLayershell.layer: WlrLayer.Background
    exclusionMode: ExclusionMode.Ignore
    color: Palette.bg

    anchors { top: true; bottom: true; left: true; right: true }

    property string currentPath: Config.wallpaperCurrent
    property string prevPath: ""
    property bool transitioning: false
    property real transitionProgress: 1.0

    function isVideoPath(p: string): bool {
        if (!p) return false;
        const l = p.toLowerCase();
        return l.endsWith(".mp4") || l.endsWith(".webm") || l.endsWith(".mkv") || l.endsWith(".mov") || l.endsWith(".m4v");
    }

    readonly property bool isVideo: isVideoPath(currentPath)
    readonly property bool shouldPauseVideo: !isVideo
        || ShellState.gameMode
        || ShellState.focusMode
        || (Config.videoPauseOnBattery && SystemService.onBattery)
        || (Config.videoPauseOnFullscreen && ShellState.isFullscreen)

    readonly property real shaderMode: {
        switch (Config.wallpaperTransition) {
            case "wave": return 1.0;
            case "dissolve": return 2.0;
            case "fade": return 3.0;
            default: return 0.0;
        }
    }

    Connections {
        target: Config
        function onWallpaperCurrentChanged() {
            const next = Config.wallpaperCurrent;
            if (!next || next === root.currentPath) return;
            if (root.isVideoPath(next) || root.isVideoPath(root.currentPath) || ShellState.cullEffects || !Motion.enabled) {
                root.prevPath = "";
                root.currentPath = next;
                root.transitioning = false;
                root.transitionProgress = 1.0;
            } else {
                root.prevPath = root.currentPath;
                root.currentPath = next;
                root.transitionProgress = 0.0;
                root.transitioning = true;
                transAnim.restart();
            }
        }
    }

    NumberAnimation {
        id: transAnim
        target: root
        property: "transitionProgress"
        from: 0.0
        to: 1.0
        duration: Config.wallpaperTransitionMs
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Motion.easeMorph
        onFinished: {
            root.transitioning = false;
            root.prevPath = "";
        }
    }

    Image {
        id: newImg
        anchors.fill: parent
        visible: !root.isVideo && !shaderEffect.visible
        source: (!root.isVideo && root.currentPath) ? ("file://" + root.currentPath) : ""
        fillMode: Image.PreserveAspectCrop
        smooth: true
        cache: true
        layer.enabled: root.transitioning
    }

    Image {
        id: oldImg
        anchors.fill: parent
        visible: false
        source: (root.transitioning && root.prevPath) ? ("file://" + root.prevPath) : ""
        fillMode: Image.PreserveAspectCrop
        smooth: true
        layer.enabled: root.transitioning
    }

    ShaderEffect {
        id: shaderEffect
        anchors.fill: parent
        visible: root.transitioning && !root.isVideo && !ShellState.cullEffects && oldImg.status === Image.Ready && newImg.status === Image.Ready
        property variant oldTex: oldImg
        property variant newTex: newImg
        property real progress: root.transitionProgress
        property real mode: root.shaderMode
        property real aspect: width / Math.max(1, height)
        fragmentShader: "file://" + Config.shellDir + "/shaders/wallpaper_transition.frag.qsb"
    }

    // Lazy loader avoids initializing FFmpeg/QtMultimedia when displaying static images.
    Loader {
        anchors.fill: parent
        active: root.isVideo
        sourceComponent: Item {
            anchors.fill: parent
            MediaPlayer {
                id: player
                source: "file://" + root.currentPath
                loops: MediaPlayer.Infinite
                videoOutput: vidOut
                audioOutput: AudioOutput { muted: true; volume: 0.0 }
                Component.onCompleted: if (!root.shouldPauseVideo) play()
            }
            Connections {
                target: root
                function onShouldPauseVideoChanged() {
                    if (root.shouldPauseVideo) player.pause();
                    else player.play();
                }
            }
            VideoOutput {
                id: vidOut
                anchors.fill: parent
                fillMode: VideoOutput.PreserveAspectCrop
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: ShellState.focusMode
        color: Palette.alpha(Palette.bg, 0.72)
    }
}
