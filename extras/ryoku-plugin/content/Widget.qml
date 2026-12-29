pragma ComponentBehavior: Bound
import QtQuick
import Ryoku.PluginKit.Singletons

// Top bar glyph for SideBridge.
// Left-click: open or focus SideBridge window.
// Right-click: toggle quick status & actions panel below the bar.
Item {
    id: root

    property var pluginApi
    property var screen
    property bool active: false
    property string density: "glyph"
    property real s: 1
    property real widthBudget: 0
    property bool open: false
    property real reveal: 0
    property bool tabActive: false
    signal requestClose()

    readonly property var service: pluginApi ? pluginApi.mainInstance : null
    readonly property bool kvmActive: service ? service.kvmActive : false
    readonly property bool micMuted: service ? service.micMuted : false

    readonly property color dotColor: {
        if (root.micMuted)
            return "#dc2626";
        if (root.kvmActive)
            return "#22c55e";
        return Theme.dim;
    }

    implicitWidth: root.widthBudget > 0 ? Math.min(row.implicitWidth, root.widthBudget) : row.implicitWidth
    implicitHeight: Math.max(row.implicitHeight, 24 * root.s)

    Row {
        id: row
        anchors.verticalCenter: parent.verticalCenter
        spacing: 5 * root.s

        Image {
            anchors.verticalCenter: parent.verticalCenter
            width: 22 * root.s
            height: 22 * root.s
            source: Qt.resolvedUrl("../assets/logo.png")
            smooth: true
            mipmap: true
            opacity: hoverArea.containsMouse ? 1.0 : 0.88
            Behavior on opacity { NumberAnimation { duration: 120 } }
        }

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            width: 5 * root.s
            height: 5 * root.s
            radius: 2.5 * root.s
            color: root.dotColor
            Behavior on color { ColorAnimation { duration: 160 } }
        }
    }

    MouseArea {
        id: hoverArea
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        cursorShape: Qt.PointingHandCursor
        onClicked: function(mouse) {
            if (!root.pluginApi)
                return;
            if (mouse.button === Qt.RightButton) {
                if (root.open) {
                    root.requestClose();
                } else if (root.pluginApi.togglePanel) {
                    if (root.service)
                        root.service.refresh();
                    root.pluginApi.togglePanel();
                }
                return;
            }
            if (root.service)
                root.service.openApp();
        }
    }
}
