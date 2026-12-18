pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.Notifications

Singleton {
    id: root

    property var activeToasts: []
    property var history: []
    property int unreadCount: 0

    NotificationServer {
        id: server
        keepOnReload: true
        persistenceSupported: true
        bodySupported: true
        bodyMarkupSupported: false
        bodyImagesSupported: true
        actionsSupported: true
        imageSupported: true

        onNotification: n => {
            n.tracked = true;
            const entry = {
                id: n.id,
                notif: n,
                appName: n.appName || "System",
                appIcon: n.appIcon || "",
                image: n.image || "",
                summary: n.summary || "Notification",
                body: n.body || "",
                urgency: n.urgency,
                actions: n.actions || [],
                timeStr: Qt.formatTime(new Date(), "HH:mm")
            };

            root.history = [entry].concat(root.history).slice(0, Config.notifHistoryLimit);
            root.unreadCount += 1;

            const critical = n.urgency === NotificationUrgency.Critical;
            if (!Config.pluginEnabled("notifications")) return;
            if ((Config.dnd || ShellState.gameMode) && !critical) return;

            ShellState.pulseIslandNotice(entry.summary, entry.body);
            root.activeToasts = [entry].concat(root.activeToasts).slice(0, Config.notifMaxToasts);

            const timeout = critical ? 9000 : (n.expireTimeout > 0 ? Math.min(12000, n.expireTimeout) : Config.notifTimeoutMs);
            root.scheduleExpire(entry.id, timeout);
        }
    }

    function scheduleExpire(nid: int, ms: int) {
        const t = Qt.createQmlObject("import QtQuick; Timer { repeat: false }", root);
        t.interval = ms;
        t.triggered.connect(function() {
            root.dismissToast(nid);
            t.destroy();
        });
        t.start();
    }

    function dismissToast(nid: int) {
        activeToasts = activeToasts.filter(item => item.id !== nid);
    }

    function dismissHistoryItem(nid: int) {
        const found = history.find(item => item.id === nid);
        if (found && found.notif) { try { found.notif.dismiss(); } catch (e) {} }
        history = history.filter(item => item.id !== nid);
        activeToasts = activeToasts.filter(item => item.id !== nid);
    }

    function clearHistory() {
        for (const item of history) {
            if (item.notif) { try { item.notif.dismiss(); } catch (e) {} }
        }
        history = [];
        activeToasts = [];
        unreadCount = 0;
    }

    function invokeAction(item, action) {
        if (action) { try { action.invoke(); } catch (e) {} }
        dismissToast(item.id);
    }
}
