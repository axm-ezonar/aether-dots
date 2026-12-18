import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

ColumnLayout {
    id: root

    property string mode: "wifi"
    property var wifiNetworks: []
    property var btDevices: []
    property string selectedSsid: ""
    property bool busy: false

    spacing: Tokens.s2

    function refresh() {
        busy = true;
        if (mode === "wifi") wifiListProc.running = true;
        else btListProc.running = true;
    }

    onModeChanged: refresh()
    Component.onCompleted: refresh()

    RowLayout {
        Layout.fillWidth: true
        spacing: Tokens.s2
        PillButton { icon: "wifi"; text: "Wi-Fi"; compact: true; active: root.mode === "wifi"; onClicked: root.mode = "wifi" }
        PillButton { icon: "bluetooth"; text: "Bluetooth"; compact: true; active: root.mode === "bt"; onClicked: root.mode = "bt" }
        Item { Layout.fillWidth: true }
        PillButton {
            icon: root.mode === "wifi" ? "refresh" : "bluetooth_searching"
            text: root.busy ? "Scanning" : "Scan"
            compact: true
            onClicked: {
                if (root.mode === "bt") btScanProc.running = true;
                root.refresh();
            }
        }
    }

    RowLayout {
        visible: root.mode === "wifi" && root.selectedSsid !== ""
        Layout.fillWidth: true
        spacing: Tokens.s2

        Surface {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            elevation: 3
            radius: Tokens.radiusControl
            borderAccent: Palette.accent

            TextInput {
                id: passInput
                anchors.fill: parent
                anchors.margins: Tokens.s2
                echoMode: TextInput.Password
                color: Palette.fgPrimary
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm
                onAccepted: {
                    wifiConnectProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-connect", root.selectedSsid, text]);
                    text = ""; root.selectedSsid = "";
                }
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: Tokens.s2
                visible: passInput.text === ""
                text: "Password for " + root.selectedSsid
                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; color: Palette.fgMuted
            }
        }

        PillButton {
            text: "Join"; active: true; compact: true
            onClicked: {
                wifiConnectProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-connect", root.selectedSsid, passInput.text]);
                passInput.text = ""; root.selectedSsid = "";
            }
        }
    }

    ListView {
        Layout.fillWidth: true
        Layout.fillHeight: true
        visible: root.mode === "wifi"
        clip: true
        spacing: Tokens.s2
        model: root.wifiNetworks
        delegate: PillButton {
            required property var modelData
            width: ListView.view.width
            icon: modelData.signal > 65 ? "wifi" : (modelData.signal > 35 ? "wifi_2_bar" : "wifi_1_bar")
            text: modelData.ssid + " (" + modelData.signal + "%)" + (modelData.active ? " · Connected" : "")
            active: modelData.active
            compact: true
            onClicked: {
                if (modelData.security && modelData.security !== "Open" && !modelData.active) {
                    root.selectedSsid = modelData.ssid;
                    passInput.forceActiveFocus();
                } else {
                    wifiConnectProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-connect", modelData.ssid]);
                }
            }
        }
    }

    ListView {
        Layout.fillWidth: true
        Layout.fillHeight: true
        visible: root.mode === "bt"
        clip: true
        spacing: Tokens.s2
        model: root.btDevices
        delegate: PillButton {
            required property var modelData
            width: ListView.view.width
            icon: modelData.connected ? "bluetooth_connected" : "bluetooth"
            text: modelData.name + (modelData.connected ? " · Connected" : (modelData.paired ? " · Paired" : ""))
            active: modelData.connected
            compact: true
            onClicked: {
                btActProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", modelData.connected ? "bt-disconnect" : "bt-connect", modelData.mac]);
                btDelay.restart();
            }
        }
    }

    Process {
        id: wifiListProc
        command: ["python3", Config.shellDir + "/tools/aether-sys.py", "wifi-list"]
        stdout: StdioCollector { onStreamFinished: { root.busy = false; try { root.wifiNetworks = JSON.parse(text).networks || []; } catch (e) {} } }
    }
    Process { id: wifiConnectProc; onExited: root.refresh() }
    Process {
        id: btListProc
        command: ["python3", Config.shellDir + "/tools/aether-sys.py", "bt-list"]
        stdout: StdioCollector { onStreamFinished: { root.busy = false; try { root.btDevices = JSON.parse(text).devices || []; } catch (e) {} } }
    }
    Process { id: btScanProc; command: ["python3", Config.shellDir + "/tools/aether-sys.py", "bt-scan"] }
    Process { id: btActProc }
    Timer { id: btDelay; interval: 900; onTriggered: root.refresh() }
}
