pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: svc

    property var pluginApi
    property bool kvmActive: false
    property bool daemonActive: false
    property bool micMuted: false
    property bool busy: false
    property bool _started: false

    function _ctl() {
        return (svc.pluginApi && svc.pluginApi.pluginDir)
            ? (svc.pluginApi.pluginDir + "/bin/sidebridge-ctl")
            : "";
    }

    function _run(action, markBusy) {
        var bin = svc._ctl();
        if (!bin || ctlProc.running)
            return;
        if (markBusy)
            svc.busy = true;
        ctlProc.command = [bin, action];
        ctlProc.running = true;
    }

    function refresh() { svc._run("status", false); }
    function openApp() { svc._run("open", false); }
    function restartKvm() { svc._run("restart-kvm", true); }
    function toggleMic() { svc._run("toggle-mic", true); }
    function openFiles() { svc._run("open-files", false); }

    function _apply(raw) {
        var txt = String(raw || "").trim();
        if (!txt)
            return;
        try {
            var d = JSON.parse(txt);
            if (!d || !d.ok)
                return;
            svc.kvmActive = Boolean(d.kvm);
            svc.daemonActive = Boolean(d.daemon);
            svc.micMuted = Boolean(d.micMuted);
        } catch (e) {}
    }

    onPluginApiChanged: {
        if (svc.pluginApi && !svc._started) {
            svc._started = true;
            svc.refresh();
        }
    }

    Timer {
        interval: 3000
        repeat: true
        running: svc._started
        onTriggered: svc.refresh()
    }

    Process {
        id: ctlProc
        stdout: StdioCollector {
            onStreamFinished: svc._apply(this.text)
        }
        onExited: function() {
            svc.busy = false;
        }
    }
}
