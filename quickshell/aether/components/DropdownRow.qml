import QtQuick
import QtQuick.Layouts
import "../theme"

ColumnLayout {
    id: root

    required property string title
    property string subtitle: ""
    property var options: []
    property string currentValue: ""
    property bool expanded: false

    signal selected(string value)

    Layout.fillWidth: true
    spacing: Tokens.s2

    function labelFor(val: string): string {
        for (let i = 0; i < options.length; i++) {
            const o = options[i];
            if (typeof o === "string") {
                if (o === val) return o;
            } else if (o.id === val) {
                return o.label;
            }
        }
        return val;
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Tokens.s3

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                text: root.title
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textMd
                font.weight: Font.Medium
                color: Palette.fgPrimary
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Text {
                visible: root.subtitle !== ""
                text: root.subtitle
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textXs
                color: Palette.fgMuted
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        PillButton {
            text: root.labelFor(root.currentValue)
            icon: root.expanded ? "expand_less" : "expand_more"
            compact: true
            onClicked: root.expanded = !root.expanded
        }
    }

    Surface {
        visible: root.expanded
        Layout.fillWidth: true
        elevation: 2
        radius: Tokens.radiusControl
        implicitHeight: optFlow.implicitHeight + Tokens.s4

        Flow {
            id: optFlow
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: Tokens.s2
            spacing: Tokens.s2

            Repeater {
                model: root.options
                delegate: PillButton {
                    required property var modelData
                    readonly property string optId: typeof modelData === "string" ? modelData : modelData.id
                    readonly property string optLabel: typeof modelData === "string" ? modelData : modelData.label
                    text: optLabel
                    compact: true
                    active: root.currentValue === optId
                    onClicked: {
                        root.expanded = false;
                        root.selected(optId);
                    }
                }
            }
        }
    }
}
