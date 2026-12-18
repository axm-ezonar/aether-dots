pragma Singleton
import QtQuick
import Quickshell
import "../services"

Singleton {
    id: root

    readonly property bool enabled: Config.animationsEnabled && !ShellState.gameMode
    readonly property int fast: enabled ? 140 : 0
    readonly property int normal: enabled ? 240 : 0
    readonly property int slow: enabled ? 340 : 0

    // [c1x, c1y, c2x, c2y, 1, 1] control points for Qt6 Easing.BezierSpline.
    readonly property list<real> easeOutExpo: [0.16, 1.0, 0.3, 1.0, 1.0, 1.0]
    readonly property list<real> easeMorph: [0.4, 0.0, 0.2, 1.0, 1.0, 1.0]
}
