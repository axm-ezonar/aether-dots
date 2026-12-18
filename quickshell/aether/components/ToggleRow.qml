import QtQuick
import QtQuick.Layouts
import "../theme"

Item {
    id: root

    required property string title
    property string subtitle: ""
    property bool checked: false
    property color accent: Colors.accent

    signal toggled(bool nextValue)

    implicitHeight: Math.max(Tokens.touchTarget, row.implicitHeight + Tokens.s1)
    Layout.fillWidth: true

    RowLayout {
        id: row
        anchors.fill: parent
        spacing: Tokens.s3

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                text: root.title
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textMd
                font.weight: Font.Medium
                color: Colors.fgPrimary
                elide: Text.ElideRight
                Layout.fillWidth: true
            }

            Text {
                visible: root.subtitle !== ""
                text: root.subtitle
                font.family: Tokens.fontSans
                font.pixelSize: Tokens.textXs
                color: Colors.fgMuted
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        Rectangle {
            id: track
            Layout.preferredWidth: 44
            Layout.preferredHeight: 24
            radius: 12
            color: root.checked ? root.accent : Colors.surfaceInteractive
            border.width: 1
            border.color: root.checked ? Colors.alpha(root.accent, 0.8) : Colors.borderHairline

            Behavior on color { enabled: Motion.enabled; ColorAnimation { duration: Motion.fast } }

            Rectangle {
                width: 18
                height: 18
                radius: 9
                anchors.verticalCenter: parent.verticalCenter
                x: root.checked ? (parent.width - width - 3) : 3
                color: root.checked ? Colors.fgOnAccent : Colors.fgMuted

                Behavior on x {
                    enabled: Motion.enabled
                    NumberAnimation { duration: Motion.fast; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo }
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: root.toggled(!root.checked)
    }
}
