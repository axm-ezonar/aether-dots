import QtQuick
import QtQuick.Layouts
import "../../../theme"
import "../../../services"
import "../../../components"

Flickable {
    id: root

    clip: true
    contentHeight: col.implicitHeight + Tokens.s4
    boundsBehavior: Flickable.StopAtBounds

    property string selectedModule: "workspaces"
    property string colorMode: "rgb"
    property int pickR: 140
    property int pickG: 184
    property int pickB: 232
    property int pickH: 211
    property int pickS: 68
    property int pickL: 73
    property string pickHex: ""

    readonly property var labels: ({
        launcher: "Launcher", workspaces: "Workspaces", active_window: "Active Window",
        dynamic_island: "Dynamic Island", telemetry: "Telemetry", wellbeing: "Wellbeing",
        tray: "System Tray", audio: "Audio", network: "Network",
        battery: "Battery", clock: "Clock", control_btn: "Control Center"
    })

    function toHex2(v: int): string {
        const s = Math.max(0, Math.min(255, v)).toString(16);
        return s.length < 2 ? ("0" + s) : s;
    }

    function loadModule(modId: string) {
        selectedModule = modId;
        const cur = (Config.barModuleAccents && Config.barModuleAccents[modId]) || "";
        pickHex = cur;
        const c = cur ? Qt.color(cur) : Palette.accent;
        pickR = Math.round(c.r * 255); pickG = Math.round(c.g * 255); pickB = Math.round(c.b * 255);
        syncHsl();
    }

    function syncHsl() {
        const r = pickR / 255, g = pickG / 255, b = pickB / 255;
        const max = Math.max(r, g, b), min = Math.min(r, g, b);
        let h = 0, s = 0, l = (max + min) / 2;
        if (max !== min) {
            const d = max - min;
            s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
            if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
            else if (max === g) h = (b - r) / d + 2;
            else h = (r - g) / d + 4;
            h *= 60;
        }
        pickH = Math.round(h); pickS = Math.round(s * 100); pickL = Math.round(l * 100);
        pickHex = "#" + toHex2(pickR) + toHex2(pickG) + toHex2(pickB);
    }

    function syncRgb() {
        const h = pickH / 360, s = pickS / 100, l = pickL / 100;
        function f(p, q, t) {
            if (t < 0) t += 1; if (t > 1) t -= 1;
            if (t < 1/6) return p + (q - p) * 6 * t;
            if (t < 1/2) return q;
            if (t < 2/3) return p + (q - p) * (2/3 - t) * 6;
            return p;
        }
        let r = l, g = l, b = l;
        if (s !== 0) {
            const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
            const p = 2 * l - q;
            r = f(p, q, h + 1/3); g = f(p, q, h); b = f(p, q, h - 1/3);
        }
        pickR = Math.round(r * 255); pickG = Math.round(g * 255); pickB = Math.round(b * 255);
        pickHex = "#" + toHex2(pickR) + toHex2(pickG) + toHex2(pickB);
    }

    function toggleVis(modId: string) {
        const arr = (Config.barHiddenModules || []).slice();
        const idx = arr.indexOf(modId);
        if (idx >= 0) arr.splice(idx, 1); else arr.push(modId);
        Config.setValue("bar.hidden_modules", arr);
    }

    function applyAccent(hex: string) {
        pickHex = hex;
        Config.setValue("bar.module_accents." + selectedModule, hex);
    }

    Component.onCompleted: loadModule(selectedModule)

    ColumnLayout {
        id: col
        width: parent.width - Tokens.s2
        spacing: Tokens.s4

        Text { text: "Top Bar & Modules"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }

        SectionCard {
            Layout.fillWidth: true
            title: "Module Visibility & Selection"
            subtitle: "Select a module to customize its accent color or toggle visibility"

            Flow {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: ["launcher", "workspaces", "active_window", "dynamic_island", "telemetry", "wellbeing", "tray", "audio", "network", "battery", "clock", "control_btn"]
                    delegate: Surface {
                        id: chip
                        required property string modelData
                        readonly property bool shown: Config.isModuleVisible(modelData)
                        readonly property bool sel: root.selectedModule === modelData
                        elevation: 3
                        radius: Tokens.radiusPill
                        borderAccent: sel ? Palette.accent : "transparent"
                        opacity: shown ? 1.0 : 0.45
                        implicitHeight: 34
                        implicitWidth: cRow.implicitWidth + Tokens.s5

                        RowLayout {
                            id: cRow; anchors.centerIn: parent; spacing: Tokens.s2
                            Rectangle { Layout.preferredWidth: 10; Layout.preferredHeight: 10; radius: 5; color: Config.moduleAccent(chip.modelData, Palette.accent) }
                            Text {
                                text: root.labels[chip.modelData] || chip.modelData
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.Medium; color: Palette.fgPrimary
                                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.loadModule(chip.modelData) }
                            }
                            Icon {
                                name: chip.shown ? "visibility" : "visibility_off"; size: Tokens.iconSm; color: chip.shown ? Palette.accent : Palette.danger
                                MouseArea { anchors.fill: parent; anchors.margins: -4; cursorShape: Qt.PointingHandCursor; onClicked: root.toggleVis(chip.modelData) }
                            }
                        }
                    }
                }
            }
        }

        SectionCard {
            Layout.fillWidth: true
            title: "Accent Color · " + (root.labels[root.selectedModule] || root.selectedModule)

            RowLayout {
                Layout.fillWidth: true; spacing: Tokens.s2
                Rectangle {
                    Layout.preferredWidth: 24; Layout.preferredHeight: 24; radius: 12
                    color: root.pickHex || Palette.accent; border.width: 1; border.color: Palette.borderHairline
                }
                PillButton { text: "RGB"; compact: true; minHeight: 28; active: root.colorMode === "rgb"; onClicked: root.colorMode = "rgb" }
                PillButton { text: "HSL"; compact: true; minHeight: 28; active: root.colorMode === "hsl"; onClicked: root.colorMode = "hsl" }
                PillButton { text: "Hex"; compact: true; minHeight: 28; active: root.colorMode === "hex"; onClicked: root.colorMode = "hex" }
                Item { Layout.fillWidth: true }
                PillButton { text: "Reset"; compact: true; minHeight: 28; accent: Palette.danger; onClicked: root.applyAccent("") }
            }

            ColumnLayout {
                visible: root.colorMode === "rgb"
                Layout.fillWidth: true; spacing: Tokens.s2
                SliderRow { label: "Red"; valueText: String(root.pickR); from: 0; to: 255; value: root.pickR; accent: "#e5737b"; onMoved: v => { root.pickR = Math.round(v); root.syncHsl(); } onReleasedValue: root.applyAccent(root.pickHex) }
                SliderRow { label: "Green"; valueText: String(root.pickG); from: 0; to: 255; value: root.pickG; accent: "#8fd19e"; onMoved: v => { root.pickG = Math.round(v); root.syncHsl(); } onReleasedValue: root.applyAccent(root.pickHex) }
                SliderRow { label: "Blue"; valueText: String(root.pickB); from: 0; to: 255; value: root.pickB; accent: "#8cb8e8"; onMoved: v => { root.pickB = Math.round(v); root.syncHsl(); } onReleasedValue: root.applyAccent(root.pickHex) }
            }

            ColumnLayout {
                visible: root.colorMode === "hsl"
                Layout.fillWidth: true; spacing: Tokens.s2
                SliderRow { label: "Hue"; valueText: root.pickH + "°"; from: 0; to: 360; value: root.pickH; onMoved: v => { root.pickH = Math.round(v); root.syncRgb(); } onReleasedValue: root.applyAccent(root.pickHex) }
                SliderRow { label: "Saturation"; valueText: root.pickS + "%"; from: 0; to: 100; value: root.pickS; onMoved: v => { root.pickS = Math.round(v); root.syncRgb(); } onReleasedValue: root.applyAccent(root.pickHex) }
                SliderRow { label: "Lightness"; valueText: root.pickL + "%"; from: 12; to: 90; value: root.pickL; onMoved: v => { root.pickL = Math.round(v); root.syncRgb(); } onReleasedValue: root.applyAccent(root.pickHex) }
            }

            RowLayout {
                visible: root.colorMode === "hex"
                Layout.fillWidth: true; spacing: Tokens.s2
                Surface {
                    Layout.preferredWidth: 144; Layout.preferredHeight: 36; elevation: 3; radius: Tokens.radiusControl; borderAccent: Palette.accent
                    TextInput {
                        id: hexField; anchors.fill: parent; anchors.margins: Tokens.s2
                        text: root.pickHex || "#8cb8e8"
                        color: Palette.fgPrimary; font.family: Tokens.fontMono; font.pixelSize: Tokens.textMd
                        onAccepted: if (/^#[0-9a-fA-F]{6}$/.test(text.trim())) root.applyAccent(text.trim())
                    }
                }
                PillButton { text: "Apply"; active: true; compact: true; onClicked: if (/^#[0-9a-fA-F]{6}$/.test(hexField.text.trim())) root.applyAccent(hexField.text.trim()) }
            }

            RowLayout {
                Layout.fillWidth: true; spacing: Tokens.s2
                Repeater {
                    model: ["#8cb8e8", "#a9c7a0", "#c7b2e8", "#e2a282", "#e5737b", "#9ec2cf", "#d9b5b0", "#e4e7ec"]
                    delegate: Rectangle {
                        required property string modelData
                        Layout.preferredWidth: 24; Layout.preferredHeight: 24; radius: 12; color: modelData
                        border.width: root.pickHex.toLowerCase() === modelData ? 2 : 1
                        border.color: Palette.fgPrimary
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: { root.applyAccent(modelData); root.loadModule(root.selectedModule); } }
                    }
                }
            }
        }
    }
}
