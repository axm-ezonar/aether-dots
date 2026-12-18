import QtQuick
import QtQuick.Layouts
import "../theme"

Surface {
    id: root

    property var tabs: []
    property string activeId: ""
    property bool vertical: false

    signal activated(string tabId)

    elevation: 1
    radius: Tokens.radiusCard
    implicitWidth: vertical ? 200 : (rowLoader.item ? rowLoader.item.implicitWidth + Tokens.s2 : 200)
    implicitHeight: vertical ? (colLoader.item ? colLoader.item.implicitHeight + Tokens.s2 : 200) : 40

    Loader {
        id: rowLoader
        active: !root.vertical
        anchors.fill: parent
        anchors.margins: Tokens.s1
        sourceComponent: RowLayout {
            spacing: Tokens.s1
            Repeater {
                model: root.tabs
                delegate: PillButton {
                    required property var modelData
                    Layout.fillWidth: true
                    icon: modelData.icon || ""
                    text: modelData.label || ""
                    compact: true
                    active: root.activeId === modelData.id
                    onClicked: root.activated(modelData.id)
                }
            }
        }
    }

    Loader {
        id: colLoader
        active: root.vertical
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: Tokens.s2
        sourceComponent: ColumnLayout {
            spacing: Tokens.s1
            Repeater {
                model: root.tabs
                delegate: Rectangle {
                    id: navItem
                    required property var modelData
                    readonly property bool sel: root.activeId === modelData.id
                    Layout.fillWidth: true
                    Layout.preferredHeight: Tokens.touchTarget
                    radius: Tokens.innerRadius(Tokens.radiusCard, Tokens.s2)
                    color: sel ? Palette.accentContainer : (navMouse.containsMouse ? Palette.surfaceHover : "transparent")
                    border.width: sel ? 1 : 0
                    border.color: Palette.alpha(Palette.accent, 0.35)
                    Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: Tokens.s3
                        anchors.rightMargin: Tokens.s3
                        spacing: Tokens.s3
                        Icon {
                            name: navItem.modelData.icon || "circle"
                            size: Tokens.iconMd
                            filled: navItem.sel
                            color: navItem.sel ? Palette.fgOnAccentContainer : Palette.fgMuted
                        }
                        Text {
                            text: navItem.modelData.label || ""
                            font.family: Tokens.fontSans
                            font.pixelSize: Tokens.textMd
                            font.weight: navItem.sel ? Font.DemiBold : Font.Medium
                            color: navItem.sel ? Palette.fgOnAccentContainer : Palette.fgPrimary
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    MouseArea {
                        id: navMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.activated(navItem.modelData.id)
                    }
                }
            }
        }
    }
}
