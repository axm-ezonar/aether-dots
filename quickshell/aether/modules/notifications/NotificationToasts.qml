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

    visible: NotificationService.activeToasts.length > 0 && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-notifications"
    WlrLayershell.layer: WlrLayer.Overlay
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; right: true }
    margins.top: Config.barHeight + Tokens.s4
    margins.right: Tokens.s3

    implicitWidth: 360
    implicitHeight: Math.min(600, col.implicitHeight + Tokens.s2)

    ColumnLayout {
        id: col
        anchors { top: parent.top; left: parent.left; right: parent.right }
        spacing: Tokens.s2

        Repeater {
            model: NotificationService.activeToasts
            delegate: Item {
                id: wrap
                required property var modelData
                readonly property bool critical: modelData.urgency === NotificationUrgency.Critical

                Layout.fillWidth: true
                implicitHeight: card.implicitHeight

                Surface {
                    id: card
                    width: parent.width
                    elevation: 2
                    radius: Tokens.radiusCard
                    borderAccent: wrap.critical ? Palette.danger : "transparent"
                    implicitHeight: inner.implicitHeight + Tokens.s6

                    DragHandler {
                        id: swipe
                        yAxis.enabled: false
                        xAxis.enabled: true
                        xAxis.minimum: 0
                        onActiveChanged: {
                            if (!active) {
                                if (card.x > 88) NotificationService.dismissToast(wrap.modelData.id);
                                else card.x = 0;
                            }
                        }
                    }

                    opacity: Math.max(0.15, 1.0 - (card.x / 180.0))
                    Behavior on x { enabled: !swipe.active && Motion.enabled; NumberAnimation { duration: Motion.fast; easing.type: Easing.OutCubic } }

                    Rectangle {
                        anchors { left: parent.left; top: parent.top; bottom: parent.bottom; margins: Tokens.s2 }
                        width: 3
                        radius: 2
                        color: wrap.critical ? Palette.danger : Palette.accent
                    }

                    ColumnLayout {
                        id: inner
                        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: Tokens.s5; rightMargin: Tokens.s3; topMargin: Tokens.s3 }
                        spacing: Tokens.s2

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Tokens.s2
                            AppIcon { size: 18; appId: wrap.modelData.appName; iconName: wrap.modelData.appIcon }
                            Text {
                                Layout.fillWidth: true
                                text: wrap.modelData.appName
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                                color: wrap.critical ? Palette.danger : Palette.accent; elide: Text.ElideRight
                            }
                            Text {
                                text: wrap.modelData.timeStr
                                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                                font.features: Tokens.tabularFeatures; color: Palette.fgMuted
                            }
                            Icon {
                                name: "close"; size: Tokens.iconSm; color: Palette.fgMuted
                                MouseArea { anchors.fill: parent; anchors.margins: -4; cursorShape: Qt.PointingHandCursor; onClicked: NotificationService.dismissToast(wrap.modelData.id) }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Tokens.s3

                            Rectangle {
                                visible: wrap.modelData.image !== ""
                                Layout.preferredWidth: 40; Layout.preferredHeight: 40
                                radius: Tokens.innerRadius(Tokens.radiusCard, Tokens.s2); clip: true
                                color: Palette.surfaceInteractive
                                Image { anchors.fill: parent; source: wrap.modelData.image; fillMode: Image.PreserveAspectCrop }
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 2
                                Text {
                                    Layout.fillWidth: true
                                    text: wrap.modelData.summary
                                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                                    color: Palette.fgPrimary; wrapMode: Text.WordWrap; maximumLineCount: 2; elide: Text.ElideRight
                                }
                                Text {
                                    Layout.fillWidth: true
                                    visible: wrap.modelData.body !== ""
                                    text: wrap.modelData.body
                                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                                    color: Palette.fgMuted; wrapMode: Text.WordWrap; maximumLineCount: 3; elide: Text.ElideRight
                                }
                            }
                        }

                        Flow {
                            Layout.fillWidth: true
                            spacing: Tokens.s2
                            visible: wrap.modelData.actions && wrap.modelData.actions.length > 0
                            Repeater {
                                model: wrap.modelData.actions
                                delegate: PillButton {
                                    required property var modelData
                                    text: modelData.text || "Open"
                                    compact: true
                                    minHeight: 28
                                    onClicked: NotificationService.invokeAction(wrap.modelData, modelData)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
