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

    readonly property bool isOpen: ShellState.activePanel === "procmon"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-procmon"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property string sortBy: "cpu"
    property string filterText: ""
    property var processes: []

    function refresh() {
        procList.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "processes", sortBy, filterText]);
    }

    function initOpen() { refresh(); searchBox.forceActiveFocus(); }

    onIsOpenChanged: if (isOpen) initOpen()
    Component.onCompleted: if (isOpen) initOpen()
    onSortByChanged: if (isOpen) refresh()

    Timer { interval: 2000; repeat: true; running: root.isOpen; onTriggered: root.refresh() }

    Item {
        anchors.fill: parent
        focus: root.isOpen
        Keys.onEscapePressed: ShellState.closeAll()
        Rectangle { anchors.fill: parent; color: Palette.scrim; MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() } }
    }

    Surface {
        anchors { top: parent.top; right: parent.right; topMargin: Config.barHeight + Tokens.s4; rightMargin: 96 }
        width: 528
        height: 480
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
                Icon { name: "monitoring"; size: Tokens.iconLg; color: Palette.accent }
                Text { text: "Process Monitor"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }
                Item { Layout.fillWidth: true }
                PillButton { text: "CPU"; compact: true; minHeight: 28; active: root.sortBy === "cpu"; onClicked: root.sortBy = "cpu" }
                PillButton { text: "RAM"; compact: true; minHeight: 28; active: root.sortBy === "mem"; onClicked: root.sortBy = "mem" }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s4
                Text { text: "CPU " + SystemService.cpuUsage + "%"; font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold; font.features: Tokens.tabularFeatures; color: Palette.accent }
                Text { text: "RAM " + SystemService.ramUsedGb + " / " + SystemService.ramTotalGb + " GB (" + SystemService.ramUsage + "%)"; font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.features: Tokens.tabularFeatures; color: Palette.secondary }
                Item { Layout.fillWidth: true }
                Text { text: SystemService.cpuTemp + "°C"; font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.features: Tokens.tabularFeatures; color: Palette.tertiary }
            }

            Surface {
                Layout.fillWidth: true; Layout.preferredHeight: 36; elevation: 3; radius: Tokens.radiusControl
                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s3; spacing: Tokens.s2
                    Icon { name: "search"; size: Tokens.iconSm; color: Palette.fgMuted }
                    TextInput {
                        id: searchBox; Layout.fillWidth: true
                        color: Palette.fgPrimary; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                        onTextChanged: { root.filterText = text; root.refresh(); }
                        Keys.onEscapePressed: ShellState.closeAll()
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 36
                    visible: searchBox.text === ""
                    text: "Filter running processes..."
                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted
                }
            }

            ListView {
                Layout.fillWidth: true; Layout.fillHeight: true; clip: true; spacing: Tokens.s1
                model: root.processes
                delegate: Rectangle {
                    required property var modelData
                    width: ListView.view.width; height: 44; radius: Tokens.radiusControl
                    color: pmMouse.containsMouse ? Palette.surfaceHover : Palette.surfaceRaised
                    border.width: 1; border.color: Palette.borderHairline

                    MouseArea { id: pmMouse; anchors.fill: parent; hoverEnabled: true }

                    RowLayout {
                        anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s2; spacing: Tokens.s2
                        ColumnLayout {
                            Layout.fillWidth: true; spacing: 1
                            Text {
                                Layout.fillWidth: true; text: modelData.name + " [" + modelData.pid + "]"
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.Medium
                                color: Palette.fgPrimary; elide: Text.ElideRight
                            }
                            Text {
                                Layout.fillWidth: true; text: modelData.cmd
                                font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                                color: Palette.fgMuted; elide: Text.ElideRight
                            }
                        }
                        Text {
                            Layout.preferredWidth: 48; horizontalAlignment: Text.AlignRight
                            text: modelData.cpu.toFixed(1) + "%"
                            font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs; font.weight: Font.DemiBold
                            font.features: Tokens.tabularFeatures; color: modelData.cpu > 25 ? Palette.danger : Palette.accent
                        }
                        Text {
                            Layout.preferredWidth: 64; horizontalAlignment: Text.AlignRight
                            text: modelData.rssMb.toFixed(0) + " MB"
                            font.family: Tokens.fontMono; font.pixelSize: Tokens.textXs
                            font.features: Tokens.tabularFeatures; color: Palette.secondary
                        }
                        IconButton {
                            icon: "close"; accent: Palette.danger; buttonSize: 28; iconSize: Tokens.iconSm
                            onClicked: {
                                killProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "kill", String(modelData.pid)]);
                                killDelay.restart();
                            }
                        }
                    }
                }
            }
        }
    }

    Process { id: procList; stdout: StdioCollector { onStreamFinished: { try { root.processes = JSON.parse(text) || []; } catch (e) {} } } }
    Process { id: killProc }
    Timer { id: killDelay; interval: 350; onTriggered: root.refresh() }
}
