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

    readonly property bool isOpen: ShellState.activePanel === "wallpaper"
    visible: isOpen && !ShellState.screenLocked
    WlrLayershell.namespace: "aether-wallpaper-picker"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: isOpen ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    anchors { top: true; bottom: true; left: true; right: true }

    property var allWallpapers: []
    property string searchQuery: ""
    property string viewMode: "grid"
    property bool favoritesOnly: false

    readonly property var filteredWallpapers: {
        const q = searchQuery.trim().toLowerCase();
        const favs = Config.wallpaperFavorites || [];
        return allWallpapers.filter(w => {
            if (favoritesOnly && favs.indexOf(w.path) === -1) return false;
            if (!q) return true;
            return w.name.toLowerCase().indexOf(q) >= 0 || w.filename.toLowerCase().indexOf(q) >= 0;
        });
    }

    function isFavorite(path: string): bool { return (Config.wallpaperFavorites || []).indexOf(path) >= 0; }
    function toggleFavorite(path: string) {
        const next = (Config.wallpaperFavorites || []).slice();
        const idx = next.indexOf(path);
        if (idx >= 0) next.splice(idx, 1);
        else next.push(path);
        Config.setValue("wallpaper.favorites", next);
    }

    function selectWallpaper(w) {
        if (!w || !w.path) return;
        Config.setValue("wallpaper.current", w.path);
        Palette.apply("adaptive", w.path);
        ShellState.showOsd("theme", "Wallpaper: " + w.name, 100);
    }

    function initOpen() {
        searchBox.text = "";
        searchQuery = "";
        scanProc.exec(["python3", Config.shellDir + "/tools/aether-sys.py", "wallpapers", Config.wallpaperDir]);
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
        width: Math.min(parent.width - Tokens.s8 * 2, 1120)
        height: Math.min(parent.height - 96, 672)
        elevation: 2
        radius: Tokens.radiusOuter

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Tokens.s5
            spacing: Tokens.s3

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s2

                Icon { name: "wallpaper"; size: Tokens.iconXl; color: Palette.accent }
                Text { text: "Wallpaper Studio"; font.family: Tokens.fontSans; font.pixelSize: Tokens.textXl; font.weight: Font.DemiBold; color: Palette.fgPrimary }
                Text {
                    text: String(root.filteredWallpapers.length)
                    font.family: Tokens.fontMono; font.pixelSize: Tokens.textSm; font.features: Tokens.tabularFeatures; color: Palette.fgMuted
                }

                Item { Layout.fillWidth: true }

                PillButton { icon: "grid_view"; text: "Grid"; compact: true; active: root.viewMode === "grid"; onClicked: root.viewMode = "grid" }
                PillButton { icon: "view_carousel"; text: "Gallery"; compact: true; active: root.viewMode === "gallery"; onClicked: root.viewMode = "gallery" }
                PillButton { icon: "star"; text: "Favorites"; compact: true; active: root.favoritesOnly; onClicked: root.favoritesOnly = !root.favoritesOnly }
                IconButton { icon: Palette.isDark ? "dark_mode" : "light_mode"; buttonSize: 32; onClicked: Palette.apply(Palette.isDark ? "light" : "dark", "") }
                IconButton { icon: "close"; buttonSize: 32; onClicked: ShellState.closeAll() }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Tokens.s2

                Surface {
                    Layout.preferredWidth: 264
                    Layout.preferredHeight: 36
                    elevation: 3
                    radius: Tokens.radiusControl

                    RowLayout {
                        anchors.fill: parent; anchors.leftMargin: Tokens.s3; anchors.rightMargin: Tokens.s3; spacing: Tokens.s2
                        Icon { name: "search"; size: Tokens.iconSm; color: Palette.fgMuted }
                        TextInput {
                            id: searchBox
                            Layout.fillWidth: true
                            color: Palette.fgPrimary
                            font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd
                            onTextChanged: root.searchQuery = text
                            Keys.onEscapePressed: ShellState.closeAll()
                        }
                    }
                    Text {
                        anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 36
                        visible: searchBox.text === ""
                        text: "Filter wallpapers..."
                        font.family: Tokens.fontSans; font.pixelSize: Tokens.textSm; color: Palette.fgMuted
                    }
                }

                Repeater {
                    model: ["radial", "wave", "dissolve", "fade"]
                    delegate: PillButton {
                        required property string modelData
                        text: modelData
                        compact: true
                        active: Config.wallpaperTransition === modelData
                        onClicked: Config.setValue("wallpaper.transition", modelData)
                    }
                }

                Item { Layout.fillWidth: true }

                Repeater {
                    model: [
                        { id: "adaptive", label: "Adaptive" },
                        { id: "obsidian", label: "Obsidian" },
                        { id: "slate", label: "Slate" },
                        { id: "dusk", label: "Dusk" },
                        { id: "parchment", label: "Parchment" },
                        { id: "ember", label: "Ember" }
                    ]
                    delegate: PillButton {
                        required property var modelData
                        text: modelData.label
                        compact: true
                        active: Palette.preset === modelData.id
                        onClicked: Palette.apply(modelData.id, "")
                    }
                }
            }

            GridView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.viewMode === "grid"
                clip: true
                flickDeceleration: 1800
                maximumFlickVelocity: 3200
                cellWidth: Math.floor(width / 4)
                cellHeight: 168
                model: root.filteredWallpapers

                delegate: Item {
                    id: card
                    required property var modelData
                    readonly property bool current: modelData.path === Config.wallpaperCurrent
                    readonly property bool fav: root.isFavorite(modelData.path)
                    width: GridView.view.cellWidth
                    height: 164

                    Rectangle {
                        anchors.fill: parent; anchors.margins: Tokens.s1
                        radius: Tokens.innerRadius(Tokens.radiusOuter, Tokens.s2); clip: true
                        color: Palette.surfaceRaised
                        border.width: card.current ? 2 : 1
                        border.color: card.current ? Palette.accent : Palette.borderHairline

                        Image {
                            anchors.fill: parent
                            source: card.modelData.thumb ? ("file://" + card.modelData.thumb) : ""
                            sourceSize: Qt.size(440, 260)
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                        }

                        MouseArea {
                            anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                            onClicked: root.selectWallpaper(card.modelData)
                        }

                        IconButton {
                            anchors { top: parent.top; right: parent.right; margins: Tokens.s2 }
                            icon: "star"
                            filled: card.fav
                            active: card.fav
                            buttonSize: 28
                            iconSize: Tokens.iconSm
                            onClicked: root.toggleFavorite(card.modelData.path)
                        }

                        Rectangle {
                            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                            height: 28
                            color: Qt.rgba(0, 0, 0, 0.58)
                            Text {
                                anchors.fill: parent; anchors.leftMargin: Tokens.s2; anchors.rightMargin: Tokens.s2
                                verticalAlignment: Text.AlignVCenter
                                text: card.modelData.name
                                font.family: Tokens.fontSans; font.pixelSize: Tokens.textXs; font.weight: card.current ? Font.DemiBold : Font.Normal
                                color: card.current ? Palette.accent : "#ffffff"; elide: Text.ElideRight
                            }
                        }
                    }
                }
            }

            ListView {
                id: gallery
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.viewMode === "gallery"
                orientation: ListView.Horizontal
                clip: true
                spacing: Tokens.s4
                snapMode: ListView.SnapToItem
                highlightRangeMode: ListView.StrictlyEnforceRange
                preferredHighlightBegin: width * 0.22
                preferredHighlightEnd: width * 0.78
                model: root.filteredWallpapers

                delegate: Item {
                    id: gCard
                    required property var modelData
                    required property int index
                    readonly property bool focused: ListView.isCurrentItem
                    width: focused ? 544 : 336
                    height: ListView.view.height - Tokens.s4
                    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                    Behavior on width { enabled: Motion.enabled; NumberAnimation { duration: Motion.normal; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.easeOutExpo } }

                    Rectangle {
                        anchors.fill: parent
                        anchors.topMargin: gCard.focused ? Tokens.s2 : Tokens.s8
                        anchors.bottomMargin: gCard.focused ? Tokens.s2 : Tokens.s8
                        radius: Tokens.radiusCard; clip: true
                        color: Palette.surfaceRaised
                        border.width: gCard.focused ? 2 : 1
                        border.color: gCard.focused ? Palette.accent : Palette.borderHairline
                        Behavior on anchors.topMargin { enabled: Motion.enabled; NumberAnimation { duration: Motion.normal; easing.type: Easing.OutCubic } }
                        Behavior on anchors.bottomMargin { enabled: Motion.enabled; NumberAnimation { duration: Motion.normal; easing.type: Easing.OutCubic } }

                        Image {
                            anchors.fill: parent
                            source: gCard.modelData.thumb ? ("file://" + gCard.modelData.thumb) : ""
                            sourceSize: Qt.size(960, 560)
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                        }

                        MouseArea {
                            anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (gallery.currentIndex === gCard.index) root.selectWallpaper(gCard.modelData);
                                else gallery.currentIndex = gCard.index;
                            }
                        }

                        Rectangle {
                            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                            height: 48
                            color: Qt.rgba(0, 0, 0, 0.64)
                            RowLayout {
                                anchors.fill: parent; anchors.leftMargin: Tokens.s4; anchors.rightMargin: Tokens.s3
                                Text {
                                    Layout.fillWidth: true; text: gCard.modelData.name
                                    font.family: Tokens.fontSans; font.pixelSize: Tokens.textMd; font.weight: Font.DemiBold
                                    color: "#ffffff"; elide: Text.ElideRight
                                }
                                PillButton { icon: "check"; text: "Apply"; active: true; compact: true; onClicked: root.selectWallpaper(gCard.modelData) }
                            }
                        }
                    }
                }
            }
        }
    }

    Process {
        id: scanProc
        stdout: StdioCollector { onStreamFinished: { try { root.allWallpapers = JSON.parse(text) || []; } catch (e) {} } }
    }
}
