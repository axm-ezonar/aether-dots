import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "keybinds"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-keybinds"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property var allBinds: []
    property string searchQuery: ""
    property string selectedCategory: "All"

    readonly property var categories: ["All", "Shell", "Modes", "Capture", "Display", "Media", "Windows", "Workspaces", "System"]
    readonly property var filteredBinds: {
        const q = searchQuery.trim().toLowerCase();
        return allBinds.filter(b => {
            if (selectedCategory !== "All" && b.category !== selectedCategory) return false;
            if (!q) return true;
            return b.combo.toLowerCase().indexOf(q) >= 0 || b.description.toLowerCase().indexOf(q) >= 0 || b.category.toLowerCase().indexOf(q) >= 0;
        });
    }

    function initOpen() {
        searchBox.text = "";
        searchQuery = "";
        selectedCategory = "All";
        kbProc.running = true;
        searchBox.forceActiveFocus();
    }

    onIsOpenChanged: if (isOpen) initOpen()
    Component.onCompleted: if (isOpen) initOpen()

    Rectangle {
        anchors.fill: parent
        color: Palette.scrim
        MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() }
    }

    Surface {
        anchors.centerIn: parent
        width: Math.min(parent.width - Tokens.s8 * 2, 920)
        height: Math.min(parent.height - 96, 616)
        elevation: 2
        radius: Tokens.radiusOuter

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s5
            spacing: Tokens.s3

            RowLayout {
                Layout.fillWidth: true; spacing: Tokens.s2
                Icon { name: "keyboard"; size: Tokens.iconXl; color: Palette.accent }
                Text { text: "Keybind Reference"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }
                Item { Layout.fillWidth: true }
                Text { text: root.filteredBinds.length + " bindings"; font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.features: Tokens.tabularFeatures; color: Palette.fgMuted }
                IconButton { icon: "close"; buttonSize: 32; onClicked: ShellState.closeAll() }
            }

            Surface {
                Layout.fillWidth: true; Layout.preferredHeight: 40; elevation: 3; radius: Tokens.radiusControl
                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s3; spacing: Tokens.s2
                    Icon { name: "search"; size: Tokens.iconSm; color: Palette.fgMuted }
                    TextInput {
                        id: searchBox; Layout.fillWidth: true
                        color: Palette.fgPrimary; font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd
                        onTextChanged: root.searchQuery = text
                        Keys.onEscapePressed: ShellState.closeAll()
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 36
                    visible: searchBox.text === ""
                    text: "Search shortcut or action..."
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted
                }
            }

            Flow {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: root.categories
                    delegate: PillButton {
                        required property string modelData
                        text: modelData; compact: true; minHeight: 28
                        active: root.selectedCategory === modelData
                        onClicked: root.selectedCategory = modelData
                    }
                }
            }

            GridView {
                Layout.fillWidth: true; Layout.fillHeight: true; clip: true
                cellWidth: Math.floor(width / 2)
                cellHeight: 48
                model: root.filteredBinds

                delegate: Item {
                    required property var modelData
                    width: GridView.view.cellWidth; height: 44
                    Surface {
                        anchors.fill: parent; anchors.margins: Tokens.s1
                        elevation: 1; radius: Tokens.radiusControl; showHighlight: false
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: Tokens.s2; anchors.rightMargin: Tokens.s3; spacing: Tokens.s2
                            Rectangle {
                                implicitWidth: keyTxt.implicitWidth + Tokens.s3; implicitHeight: 24; radius: Tokens.s1
                                color: Palette.accentContainer; border.width: 1; border.color: Palette.alpha(Palette.accent, 0.35)
                                Text {
                                    id: keyTxt; anchors.centerIn: parent; text: modelData.combo
                                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold; color: Palette.fgOnAccentContainer
                                }
                            }
                            Text {
                                Layout.fillWidth: true; text: modelData.description
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgPrimary; elide: Text.ElideRight
                            }
                            Text { text: modelData.category; font.family: Tokens.fontMono; font.pixelSize: 10; color: Palette.fgMuted }
                        }
                    }
                }
            }
        }
    }

    Process {
        id: kbProc
        command: ["python3", Config.shellDir + "/tools/aether-keybinds.py"]
        stdout: StdioCollector { onStreamFinished: { try { root.allBinds = JSON.parse(text) || []; } catch (e) {} } }
    }
}
