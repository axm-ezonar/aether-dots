import QtQuick
import "../theme"
import "../services"

Rectangle {
    id: root

    // 0: surfaceBase, 1: surfaceRaised, 2: surfaceOverlay, 3: surfaceInteractive
    property int elevation: 0
    property color borderAccent: "transparent"
    property bool hovered: false
    property bool showHighlight: true

    radius: Tokens.radiusCard
    color: {
        if (hovered && elevation >= 3) return Palette.surfaceHover;
        switch (elevation) {
            case 1: return Palette.surfaceRaised;
            case 2: return Palette.surfaceOverlay;
            case 3: return Palette.surfaceInteractive;
            default: return Palette.surfaceBase;
        }
    }
    border.width: 1
    border.color: borderAccent.a > 0.01 ? borderAccent : Palette.borderHairline

    Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }
    Behavior on border.color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

    // 1px luminous top inner edge on glass surfaces; culled in fullscreen or game mode.
    Rectangle {
        visible: root.showHighlight && Palette.isGlass && !ShellState.cullEffects && root.elevation <= 2
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.leftMargin: Math.min(root.radius, Tokens.s4)
        anchors.rightMargin: Math.min(root.radius, Tokens.s4)
        anchors.topMargin: 1
        height: 1
        color: Palette.highlightTop
    }
}
