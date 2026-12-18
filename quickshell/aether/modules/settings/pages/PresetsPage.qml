import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../../../theme"
import "../../../services"
import "../../../components"

ColumnLayout {
    id: root

    property var snapshots: []
    spacing: Tokens.s4

    function refresh() { listProc.running = true; }
    Component.onCompleted: refresh()

    Text { text: "Presets & Snapshots"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

    RowLayout {
        Layout.fillWidth: true; spacing: Tokens.s2

        Surface {
            Layout.fillWidth: true; Layout.preferredHeight: 36; elevation: 3; radius: Tokens.radiusControl
            TextInput {
                id: labelInput; anchors.fill: parent; anchors.margins: Tokens.s2
                color: Palette.fgPrimary; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: Tokens.s2
                visible: labelInput.text === ""
                text: "Snapshot label (e.g. coding-glass, minimal)..."
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted
            }
        }

        PillButton {
            icon: "save"; text: "Save Snapshot"; active: true; compact: true
            onClicked: {
                actProc.exec(["python3", Config.shellDir + "/tools/aether-config.py", "snapshot", labelInput.text || "manual"]);
                labelInput.text = "";
                refreshDelay.restart();
            }
        }

        PillButton {
            icon: "download"; text: "Export"; compact: true
            onClicked: {
                actProc.exec(["python3", Config.shellDir + "/tools/aether-config.py", "export", "~/Documents/aether-preset.toml"]);
                ShellState.showOsd("mode", "Exported ~/Documents/aether-preset.toml", 100);
            }
        }
    }

    ListView {
        Layout.fillWidth: true; Layout.fillHeight: true; clip: true; spacing: Tokens.s2
        model: root.snapshots
        delegate: Surface {
            required property var modelData
            width: ListView.view.width; height: 48
            elevation: 1; radius: Tokens.radiusControl; showHighlight: false

            RowLayout {
                anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s2; spacing: Tokens.s3
                Icon { name: "history"; size: Tokens.iconMd; color: Palette.accent }
                Text { Layout.fillWidth: true; text: modelData.name; font.family: Tokens.fontMono; font.pixelSize: Tokens.textSm; color: Palette.fgPrimary; elide: Text.ElideRight }
                PillButton { icon: "restart_alt"; text: "Restore"; compact: true; minHeight: 28; onClicked: rollbackProc.exec(["aether", "rollback", modelData.name]) }
            }
        }

        Text {
            anchors.centerIn: parent
            visible: root.snapshots.length === 0
            text: "No saved snapshots yet"
            font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; color: Palette.fgMuted
        }
    }

    Process { id: listProc; command: ["python3", Config.shellDir + "/tools/aether-config.py", "snapshots"]; stdout: StdioCollector { onStreamFinished: { try { root.snapshots = JSON.parse(text) || []; } catch (e) {} } } }
    Process { id: actProc }
    Process { id: rollbackProc }
    Timer { id: refreshDelay; interval: 220; onTriggered: root.refresh() }
}
