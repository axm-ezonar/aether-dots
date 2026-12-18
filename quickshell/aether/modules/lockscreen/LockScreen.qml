import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import Quickshell
import Quickshell.Wayland
import Quickshell.Io
import Quickshell.Services.Pam
import "../../theme"
import "../../services"
import "../../components"

Scope {
    id: root

    property string statusMsg: ""
    property bool authError: false
    property bool fprintChecking: false
    property string passwordBuffer: ""

    WlSessionLock {
        id: sessionLock
        locked: ShellState.screenLocked

        onLockStateChanged: {
            if (locked) {
                root.statusMsg = "";
                root.authError = false;
                root.passwordBuffer = "";
                if (Config.lockscreen.show_fprint !== false) fprintProc.running = true;
            } else {
                fprintProc.running = false;
                if (pam.active) pam.abort();
            }
        }

        WlSessionLockSurface {
            id: surface
            color: Palette.bg

            readonly property var ls: Config.lockscreen || ({})
            readonly property string alignMode: ls.clock_align || "center"
            readonly property real yRatio: ls.clock_y_ratio !== undefined ? ls.clock_y_ratio : 0.24
            readonly property int clockPx: ls.clock_size || 84

            Image {
                id: wpBg
                anchors.fill: parent
                source: Config.wallpaperCurrent ? ("file://" + Config.wallpaperCurrent) : ""
                fillMode: Image.PreserveAspectCrop
                visible: !blurFx.visible
            }

            MultiEffect {
                id: blurFx
                anchors.fill: parent
                source: wpBg
                visible: wpBg.status === Image.Ready && (surface.ls.blur_radius || 48) > 0
                blurEnabled: true
                blur: 1.0
                blurMax: Math.max(8, Math.min(64, surface.ls.blur_radius || 48))
                autoPaddingEnabled: false
            }

            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    GradientStop { position: 0.0; color: Qt.rgba(0, 0, 0, 0.30) }
                    GradientStop { position: 0.5; color: Qt.rgba(0, 0, 0, 0.42) }
                    GradientStop { position: 1.0; color: Qt.rgba(0, 0, 0, 0.62) }
                }
            }

            ColumnLayout {
                y: Math.round(parent.height * surface.yRatio)
                x: {
                    if (surface.alignMode === "left") return 72;
                    if (surface.alignMode === "right") return parent.width - width - 72;
                    return Math.round((parent.width - width) / 2);
                }
                spacing: Tokens.s2

                Text {
                    visible: surface.ls.show_clock !== false
                    Layout.alignment: surface.alignMode === "left" ? Qt.AlignLeft : (surface.alignMode === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                    text: Qt.formatTime(new Date(), surface.ls.clock_format || "HH:mm")
                    font.family: Tokens.fontSans; font.pixelSize: surface.clockPx; font.weight: Font.Bold
                    font.features: Tokens.tabularFeatures; color: "#ffffff"
                }

                Text {
                    visible: surface.ls.show_date !== false
                    Layout.alignment: surface.alignMode === "left" ? Qt.AlignLeft : (surface.alignMode === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                    text: SystemService.fullDateStr
                    font.family: Tokens.fontSans; font.pixelSize: 18; font.weight: Font.Medium
                    color: Qt.rgba(1, 1, 1, 0.86)
                }

                Surface {
                    visible: surface.ls.show_weather !== false && SystemService.weather.ok
                    Layout.alignment: surface.alignMode === "left" ? Qt.AlignLeft : (surface.alignMode === "right" ? Qt.AlignRight : Qt.AlignHCenter)
                    Layout.topMargin: Tokens.s2
                    elevation: 1; radius: Tokens.radiusPill
                    implicitWidth: wRow.implicitWidth + Tokens.s6; implicitHeight: 36
                    RowLayout {
                        id: wRow; anchors.centerIn: parent; spacing: Tokens.s2
                        Icon { name: SystemService.weather.icon || "partly_cloudy_day"; size: Tokens.iconMd; color: Palette.accent }
                        Text {
                            text: SystemService.weather.temp + "°C · " + SystemService.weather.description + " · " + SystemService.weather.city
                            font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.Medium; color: "#ffffff"
                        }
                    }
                }
            }

            Surface {
                visible: surface.ls.show_media !== false && MediaService.hasPlayer
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: authCard.top
                anchors.bottomMargin: Tokens.s4
                width: 344; height: 64
                elevation: 2; radius: Tokens.radiusCard

                RowLayout {
                    anchors.fill: parent; anchors.margins: Tokens.s2; spacing: Tokens.s3
                    Rectangle {
                        Layout.preferredWidth: 44; Layout.preferredHeight: 44; radius: Tokens.radiusControl; clip: true
                        color: Palette.accentContainer
                        Image { anchors.fill: parent; source: MediaService.artUrl; fillMode: Image.PreserveAspectCrop; visible: MediaService.artUrl !== "" }
                        Icon { anchors.centerIn: parent; visible: MediaService.artUrl === ""; name: "music_note"; size: Tokens.iconLg; color: Palette.fgOnAccentContainer }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true; spacing: 2
                        Text { Layout.fillWidth: true; text: MediaService.title; font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; font.weight: Font.DemiBold; color: Palette.fgPrimary; elide: Text.ElideRight }
                        Text { Layout.fillWidth: true; text: MediaService.artist; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; color: Palette.fgMuted; elide: Text.ElideRight }
                    }
                    IconButton { icon: "skip_previous"; buttonSize: 30; iconSize: Tokens.iconSm; onClicked: MediaService.previous() }
                    IconButton { icon: MediaService.isPlaying ? "pause" : "play_arrow"; active: true; buttonSize: 30; iconSize: Tokens.iconSm; onClicked: MediaService.togglePlay() }
                    IconButton { icon: "skip_next"; buttonSize: 30; iconSize: Tokens.iconSm; onClicked: MediaService.next() }
                }
            }

            Surface {
                id: authCard
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: parent.bottom; anchors.bottomMargin: 72
                width: 344; implicitHeight: authCol.implicitHeight + Tokens.s8
                elevation: 2; radius: Tokens.radiusOuter
                borderAccent: root.authError ? Palette.danger : Palette.alpha(Palette.accent, 0.45)

                transform: Translate { id: shakeTx; x: 0 }
                SequentialAnimation {
                    id: shakeAnim
                    NumberAnimation { target: shakeTx; property: "x"; to: -10; duration: 45 }
                    NumberAnimation { target: shakeTx; property: "x"; to: 10; duration: 50 }
                    NumberAnimation { target: shakeTx; property: "x"; to: -6; duration: 45 }
                    NumberAnimation { target: shakeTx; property: "x"; to: 6; duration: 45 }
                    NumberAnimation { target: shakeTx; property: "x"; to: 0; duration: 40 }
                }

                ColumnLayout {
                    id: authCol
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: Tokens.s4 }
                    spacing: Tokens.s3

                    RowLayout {
                        Layout.fillWidth: true; spacing: Tokens.s3
                        Rectangle {
                            Layout.preferredWidth: 36; Layout.preferredHeight: 36; radius: 18; color: Palette.accent
                            Text {
                                anchors.centerIn: parent; text: (Quickshell.env("USER") || "U").slice(0, 1).toUpperCase()
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textLg; font.weight: Font.Bold; color: Palette.fgOnAccent
                            }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true; spacing: 2
                            Text { text: Quickshell.env("USER") || "user"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold; color: Palette.fgPrimary }
                            Text {
                                text: root.statusMsg || (root.fprintChecking ? "Touch fingerprint sensor or enter password" : "Enter password to unlock")
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs
                                color: root.authError ? Palette.danger : Palette.fgMuted
                            }
                        }
                        Icon { visible: surface.ls.show_fprint !== false; name: "fingerprint"; size: Tokens.iconXl; color: root.fprintChecking ? Palette.accent : Palette.fgMuted }
                    }

                    Surface {
                        Layout.fillWidth: true; Layout.preferredHeight: 40; elevation: 3; radius: Tokens.radiusPill
                        borderAccent: root.authError ? Palette.danger : Palette.accent
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: Tokens.s4; anchors.rightMargin: Tokens.s1; spacing: Tokens.s2
                            TextInput {
                                id: passInput; Layout.fillWidth: true; focus: true; echoMode: TextInput.Password
                                color: Palette.fgPrimary; font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd
                                onAccepted: {
                                    if (!text) return;
                                    root.passwordBuffer = text; text = "";
                                    root.authError = false; root.statusMsg = "Authenticating...";
                                    pam.start();
                                }
                            }
                            IconButton { icon: "arrow_forward"; active: true; buttonSize: 32; iconSize: Tokens.iconSm; onClicked: passInput.accepted() }
                        }
                    }
                }
            }

            Connections { target: root; function onAuthErrorChanged() { if (root.authError) shakeAnim.restart(); } }
        }
    }

    PamContext {
        id: pam
        user: Quickshell.env("USER") || "user"
        config: "login"
        onResponseRequiredChanged: if (responseRequired) { respond(root.passwordBuffer); root.passwordBuffer = ""; }
        onCompleted: result => {
            if (result === PamResult.Success) { root.statusMsg = "Unlocked"; ShellState.screenLocked = false; }
            else { root.authError = true; root.statusMsg = "Authentication failed"; }
        }
    }

    Process {
        id: fprintProc
        command: ["fprintd-verify"]
        onStarted: root.fprintChecking = true
        stdout: SplitParser {
            onRead: line => {
                if (line.indexOf("verify-match") >= 0) ShellState.screenLocked = false;
                else if (line.indexOf("verify-no-match") >= 0) { root.authError = true; root.statusMsg = "Fingerprint mismatch"; }
            }
        }
        onExited: root.fprintChecking = false
    }
}
