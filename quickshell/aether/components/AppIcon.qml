import QtQuick
import Quickshell
import "../theme"

Item {
    id: root

    property string appId: ""
    property string iconName: ""
    property int size: 20

    implicitWidth: size
    implicitHeight: size

    readonly property string resolvedPath: {
        let candidate = iconName;
        if (!candidate && appId) {
            const entry = DesktopEntries.heuristicLookup(appId);
            if (entry && entry.icon) candidate = entry.icon;
            else candidate = appId.toLowerCase();
        }
        if (!candidate) return "";
        if (candidate.startsWith("/") || candidate.startsWith("file://")) return candidate;
        return Quickshell.iconPath(candidate, true) || "";
    }

    Image {
        id: img
        anchors.fill: parent
        source: root.resolvedPath
        sourceSize: Qt.size(root.size * 2, root.size * 2)
        smooth: true
        mipmap: true
        fillMode: Image.PreserveAspectFit
        visible: status === Image.Ready && root.resolvedPath !== ""
    }

    Rectangle {
        anchors.fill: parent
        radius: Math.max(4, Math.round(root.size * 0.25))
        visible: !img.visible
        color: Palette.accentContainer
        border.width: 1
        border.color: Palette.alpha(Palette.accent, 0.30)

        Text {
            anchors.centerIn: parent
            text: (root.appId || root.iconName || "A").trim().slice(0, 1).toUpperCase()
            font.family: Tokens.fontSans
            font.pixelSize: Math.max(10, Math.round(root.size * 0.48))
            font.weight: Font.Bold
            color: Palette.fgOnAccentContainer
        }
    }
}
