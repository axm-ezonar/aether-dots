import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Notifications
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "notifications"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-notifications"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    onVisibleChanged: if (visible) NotificationService.unreadCount = 0
    Component.onCompleted: if (visible) NotificationService.unreadCount = 0

    Item {
        anchors.fill: parent
        focus: root.isOpen
        Keys.onEscapePressed: ShellState.closeAll()
        MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() }
    }

    Surface {
        anchors {
            top: parent.top; right: parent.right; bottom: parent.bottom
            topMargin: Config.barHeight + Tokens.s4; rightMargin: Tokens.s3; bottomMargin: Tokens.s4
        }
        width: 384
        elevation: 2
        radius: Tokens.radiusOuter

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            spacing: Tokens.s3

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s2
                Text {
                    text: "Notifications"
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold
                    color: Palette.fgPrimary
                }
                Rectangle {
                    visible: NotificationService.history.length > 0
                    implicitWidth: cntTxt.implicitWidth + Tokens.s3; implicitHeight: 20; radius: 10
                    color: Palette.accentContainer
                    Text {
                        id: cntTxt; anchors.centerIn: parent
                        text: String(NotificationService.history.length)
                        font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.Bold
                        font.features: Tokens.tabularFeatures; color: Palette.fgOnAccentContainer
                    }
                }
                Item { Layout.fillWidth: true }
                PillButton {
                    icon: Config.dnd ? "notifications_off" : "notifications"
                    text: "DND"
                    active: Config.dnd
                    compact: true
                    onClicked: Config.setValue("notifications.dnd", !Config.dnd)
                }
                PillButton {
                    icon: "clear_all"
                    text: "Clear"
                    compact: true
                    onClicked: NotificationService.clearHistory()
                }
            }

            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: Tokens.s2
                model: NotificationService.history

                delegate: Surface {
                    id: histCard
                    required property var modelData
                    width: ListView.view.width
                    elevation: 1
                    radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)
                    borderAccent: modelData.urgency === NotificationUrgency.Critical ? Palette.danger : "transparent"
                    implicitHeight: hCol.implicitHeight + Tokens.s6

                    ColumnLayout {
                        id: hCol
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: Tokens.s3 }
                        spacing: Tokens.s1

                        RowLayout {
                            Layout.fillWidth: true; spacing: Tokens.s2
                            AppIcon { size: 16; appId: histCard.modelData.appName; iconName: histCard.modelData.appIcon }
                            Text {
                                Layout.fillWidth: true; text: histCard.modelData.appName
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                                color: Palette.accent; elide: Text.ElideRight
                            }
                            Text {
                                text: histCard.modelData.timeStr
                                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                                font.features: Tokens.tabularFeatures; color: Palette.fgMuted
                            }
                            Icon {
                                name: "close"; size: Tokens.iconSm; color: Palette.fgMuted
                                MouseArea { anchors.fill: parent; anchors.margins: -4; cursorShape: Qt.PointingHandCursor; onClicked: NotificationService.dismissHistoryItem(histCard.modelData.id) }
                            }
                        }
                        Text {
                            Layout.fillWidth: true; text: histCard.modelData.summary
                            font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                            color: Palette.fgPrimary; wrapMode: Text.WordWrap
                        }
                        Text {
                            Layout.fillWidth: true; visible: histCard.modelData.body !== ""
                            text: histCard.modelData.body
                            font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                            color: Palette.fgMuted; wrapMode: Text.WordWrap; maximumLineCount: 4; elide: Text.ElideRight
                        }
                    }
                }

                ColumnLayout {
                    anchors.centerIn: parent
                    visible: NotificationService.history.length === 0
                    spacing: Tokens.s2
                    Icon { Layout.alignment: Qt.AlignHCenter; name: "notifications_paused"; size: 32; color: Palette.fgMuted }
                    Text { Layout.alignment: Qt.AlignHCenter; text: "No notifications"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; color: Palette.fgMuted }
                }
            }
        }
    }
}
