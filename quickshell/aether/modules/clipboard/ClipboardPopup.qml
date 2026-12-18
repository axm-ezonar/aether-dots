import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "clipboard"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-clipboard"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    function initOpen() {
        searchBox.text = "";
        ClipboardService.refresh("");
        searchBox.forceActiveFocus();
    }

    onIsOpenChanged: if (isOpen) initOpen()
    Component.onCompleted: if (isOpen) initOpen()

    Rectangle {
        anchors.fill: parent
        color: Colors.scrim
        MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() }
    }

    Surface {
        anchors.centerIn: parent
        width: 576
        height: 528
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
                Icon { name: "content_paste"; size: Tokens.iconLg; color: Colors.accent }
                Text { text: "Clipboard History"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Colors.fgPrimary }
                Item { Layout.fillWidth: true }
                PillButton { icon: "clear_all"; text: "Unpinned"; compact: true; onClicked: ClipboardService.clearAll(false) }
                PillButton { icon: "delete_sweep"; text: "All"; compact: true; accent: Colors.danger; onClicked: ClipboardService.clearAll(true) }
            }

            Surface {
                Layout.fillWidth: true
                Layout.preferredHeight: 40
                elevation: 3
                radius: Tokens.radiusControl

                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s3; spacing: Tokens.s2
                    Icon { name: "search"; size: Tokens.iconSm; color: Colors.fgMuted }
                    TextInput {
                        id: searchBox
                        Layout.fillWidth: true
                        color: Colors.fgPrimary
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd
                        onTextChanged: ClipboardService.refresh(text)
                        Keys.onEscapePressed: ShellState.closeAll()
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 36
                    visible: searchBox.text === ""
                    text: "Filter copied text or images..."
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Colors.fgMuted
                }
            }

            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: Tokens.s2
                model: ClipboardService.entries

                delegate: Surface {
                    id: clipCard
                    required property var modelData
                    width: ListView.view.width
                    elevation: 1
                    radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s4)
                    borderAccent: modelData.pinned ? Colors.alpha(Colors.accent, 0.55) : "transparent"
                    implicitHeight: modelData.kind === "image" ? 92 : Math.max(52, row.implicitHeight + Tokens.s4)

                    MouseArea {
                        anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                        onClicked: { ClipboardService.copyItem(clipCard.modelData.id); ShellState.closeAll(); }
                    }

                    RowLayout {
                        id: row
                        anchors.fill: parent; anchors.margins: Tokens.s2; spacing: Tokens.s3

                        Rectangle {
                            visible: clipCard.modelData.kind === "image" && clipCard.modelData.imagePath !== ""
                            Layout.preferredWidth: 104; Layout.preferredHeight: 72
                            radius: Tokens.radiusControl; clip: true
                            color: Colors.surfaceBase
                            Image {
                                anchors.fill: parent
                                source: clipCard.modelData.imagePath ? ("file://" + clipCard.modelData.imagePath) : ""
                                sourceSize: Qt.size(208, 144)
                                fillMode: Image.PreserveAspectCrop; asynchronous: true
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true; spacing: 2
                            Text {
                                Layout.fillWidth: true
                                text: clipCard.modelData.preview
                                font.family: clipCard.modelData.kind === "text" ? Tokens.fontMono : Tokens.fontSans
                                font.pixelSize: Tokens.textSm
                                color: Colors.fgPrimary
                                wrapMode: Text.WrapAnywhere; maximumLineCount: 3; elide: Text.ElideRight
                            }
                            Text {
                                text: (clipCard.modelData.pinned ? "Pinned · " : "") + clipCard.modelData.mime
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                                color: clipCard.modelData.pinned ? Colors.accent : Colors.fgMuted
                            }
                        }

                        IconButton {
                            icon: "push_pin"; filled: clipCard.modelData.pinned; active: clipCard.modelData.pinned; buttonSize: 32; iconSize: Tokens.iconSm
                            onClicked: ClipboardService.togglePin(clipCard.modelData.id)
                        }
                        IconButton {
                            icon: "delete"; accent: Colors.danger; buttonSize: 32; iconSize: Tokens.iconSm
                            onClicked: ClipboardService.deleteItem(clipCard.modelData.id)
                        }
                    }
                }

                Text {
                    anchors.centerIn: parent
                    visible: ClipboardService.entries.length === 0
                    text: "Clipboard history is empty"
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; color: Colors.fgMuted
                }
            }
        }
    }
}
