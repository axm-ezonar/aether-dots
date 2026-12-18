import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import "../../theme"
import "../../services"
import "../../components"

ColumnLayout {
    id: root

    property int gammaTemp: Config.gammaTemperature
    spacing: Tokens.s3

    ToggleRow {
        title: "Night Light"
        subtitle: "Color temperature filter via wlsunset / hyprsunset"
        checked: Config.gammaEnabled
        onToggled: next => {
            Config.setValue("gamma.enabled", next);
            gammaProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "gamma", next ? String(root.gammaTemp) : "off"]);
        }
    }

    SliderRow {
        label: "Color Temperature"
        valueText: root.gammaTemp + " K"
        icon: "wb_twilight"
        from: 2500
        to: 6500
        value: root.gammaTemp
        accent: Palette.tertiary
        liveUpdate: false
        onMoved: v => root.gammaTemp = Math.round(v / 100) * 100
        onReleasedValue: v => {
            const t = Math.round(v / 100) * 100;
            root.gammaTemp = t;
            Config.setValue("gamma.temperature", t);
            Config.setValue("gamma.enabled", t < 6450);
            gammaProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "gamma", t < 6450 ? String(t) : "off"]);
        }
    }

    Flow {
        Layout.fillWidth: true
        spacing: Tokens.s2
        Repeater {
            model: [
                { k: 6500, label: "Daylight" },
                { k: 4800, label: "Warm 4800K" },
                { k: 4000, label: "Evening 4000K" },
                { k: 3200, label: "Night 3200K" }
            ]
            delegate: PillButton {
                required property var modelData
                text: modelData.label; compact: true; minHeight: 28
                active: root.gammaTemp === modelData.k
                onClicked: {
                    root.gammaTemp = modelData.k;
                    Config.setValue("gamma.temperature", modelData.k);
                    Config.setValue("gamma.enabled", modelData.k < 6450);
                    gammaProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "gamma", modelData.k < 6450 ? String(modelData.k) : "off"]);
                }
            }
        }
    }

    ToggleRow {
        title: "Automatic Schedule"
        subtitle: "Warm " + Config.gammaNightTemperature + "K from " + Config.gammaSunset + " to " + Config.gammaSunrise
        checked: Config.gammaAutoSchedule
        onToggled: next => Config.setValue("gamma.auto_schedule", next)
    }

    Text { text: "Screen Shader"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgMuted }
    Flow {
        Layout.fillWidth: true
        spacing: Tokens.s2
        Repeater {
            model: ["none", "vibrance", "warm", "crt", "grayscale", "colorblind"]
            delegate: PillButton {
                required property string modelData
                text: modelData; compact: true; minHeight: 28
                active: Config.screenShader === modelData
                onClicked: shaderProc.exec(["aether", "ipc", "shader", modelData])
            }
        }
    }

    Item { Layout.fillHeight: true }

    Process { id: gammaProc }
    Process { id: shaderProc }
}
