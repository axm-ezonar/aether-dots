import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "../../theme"
import "../../services"
import "../../components"

PanelWindow {
    id: root

    readonly property bool isOpen: ShellState.activePanel === "settings"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-settings"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property string activePage: "appearance"

    readonly property var pageUrlMap: ({
        appearance: Qt.resolvedUrl("./pages/AppearancePage.qml"),
        bar: Qt.resolvedUrl("./pages/BarPage.qml"),
        cursor: Qt.resolvedUrl("./pages/CursorPage.qml"),
        display: Qt.resolvedUrl("./pages/DisplayPage.qml"),
        lockscreen: Qt.resolvedUrl("./pages/LockscreenPage.qml"),
        system: Qt.resolvedUrl("./pages/SystemPage.qml"),
        presets: Qt.resolvedUrl("./pages/PresetsPage.qml")
    })

    Item {
        anchors.fill: parent
        focus: root.isOpen
        Keys.onEscapePressed: ShellState.closeAll()
        Rectangle { anchors.fill: parent; color: Colors.scrim; MouseArea { anchors.fill: parent; onClicked: ShellState.closeAll() } }
    }

    Surface {
        anchors.centerIn: parent
        width: Math.min(parent.width - Tokens.s8 * 2, 1024)
        height: Math.min(parent.height - 96, 672)
        elevation: 2
        radius: Tokens.radiusOuter

        MouseArea { anchors.fill: parent }

        RowLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s4
            spacing: Tokens.s4

            ColumnLayout {
                Layout.fillWidth: false
                Layout.minimumWidth: 208
                Layout.preferredWidth: 208
                Layout.maximumWidth: 208
                Layout.fillHeight: true
                spacing: Tokens.s3

                RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Tokens.s2
                    spacing: Tokens.s2
                    Icon { name: "tune"; size: Tokens.iconXl; color: Colors.accent }
                    ColumnLayout {
                        spacing: 0
                        Text { text: "Aether"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textLg; font.weight: Font.DemiBold; color: Colors.fgPrimary }
                        Text { text: "Settings Studio"; font.family: Tokens.fontMono; font.pixelSize: 10; color: Colors.fgMuted }
                    }
                }

                TabRail {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    vertical: true
                    activeId: root.activePage
                    tabs: [
                        { id: "appearance", icon: "palette", label: "Appearance" },
                        { id: "bar", icon: "view_agenda", label: "Top Bar" },
                        { id: "cursor", icon: "mouse", label: "Cursor" },
                        { id: "display", icon: "display_settings", label: "Display & Idle" },
                        { id: "lockscreen", icon: "lock", label: "Lockscreen" },
                        { id: "system", icon: "extension", label: "Plugins & Dock" },
                        { id: "presets", icon: "history", label: "Presets" }
                    ]
                    onActivated: id => root.activePage = id
                }

                RowLayout {
                    Layout.fillWidth: true; spacing: Tokens.s2
                    PillButton { Layout.fillWidth: true; icon: "keyboard"; text: "Keys"; compact: true; onClicked: ShellState.openPanel("keybinds") }
                    IconButton { icon: "close"; buttonSize: 32; onClicked: ShellState.closeAll() }
                }
            }

            Loader {
                Layout.fillWidth: true
                Layout.minimumWidth: 560
                Layout.fillHeight: true
                source: root.pageUrlMap[root.activePage] || root.pageUrlMap.appearance
            }
        }
    }
}
