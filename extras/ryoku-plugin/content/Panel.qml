pragma ComponentBehavior: Bound
import QtQuick
import Ryoku.PluginKit.Singletons

Item {
    id: root

    property var pluginApi
    property string density: "full"
    property real s: 1
    property real widthBudget: 260
    property bool active: false

    readonly property var service: pluginApi ? pluginApi.mainInstance : null
    readonly property bool kvmActive: service ? service.kvmActive : false
    readonly property bool daemonActive: service ? service.daemonActive : false
    readonly property bool micMuted: service ? service.micMuted : false

    onActiveChanged: {
        if (root.active && root.service)
            root.service.refresh();
    }

    implicitWidth: root.widthBudget
    implicitHeight: col.implicitHeight + 16 * root.s

    Column {
        id: col
        x: 8 * root.s
        y: 8 * root.s
        width: root.implicitWidth - 16 * root.s
        spacing: 8 * root.s

        // Header
        Row {
            width: parent.width
            spacing: 8 * root.s

            Image {
                anchors.verticalCenter: parent.verticalCenter
                width: 18 * root.s
                height: 18 * root.s
                source: Qt.resolvedUrl("../assets/logo.png")
                smooth: true
                mipmap: true
            }

            Column {
                anchors.verticalCenter: parent.verticalCenter
                spacing: 1 * root.s

                Text {
                    text: "SideBridge"
                    color: Theme.bright
                    font.pixelSize: 13 * root.s
                    font.weight: Font.DemiBold
                }

                Text {
                    text: "made by TalArc"
                    color: Theme.dim
                    font.pixelSize: 10 * root.s
                }
            }
        }

        // Status rows
        Rectangle {
            width: parent.width
            height: statusCol.implicitHeight + 12 * root.s
            radius: 8 * root.s
            color: Qt.rgba(Theme.bright.r, Theme.bright.g, Theme.bright.b, 0.05)

            Column {
                id: statusCol
                x: 10 * root.s
                y: 6 * root.s
                width: parent.width - 20 * root.s
                spacing: 6 * root.s

                Item {
                    width: parent.width
                    height: 18 * root.s
                    Text {
                        anchors.left: parent.left
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Lan Mouse KVM"
                        color: Theme.dim
                        font.pixelSize: 11.5 * root.s
                    }
                    Text {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.kvmActive ? "Running" : "Stopped"
                        color: root.kvmActive ? "#22c55e" : Theme.dim
                        font.family: Theme.mono
                        font.pixelSize: 11 * root.s
                    }
                }

                Item {
                    width: parent.width
                    height: 18 * root.s
                    Text {
                        anchors.left: parent.left
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Clipboard Sync"
                        color: Theme.dim
                        font.pixelSize: 11.5 * root.s
                    }
                    Text {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.daemonActive ? ":14244" : "Offline"
                        color: root.daemonActive ? Theme.bright : Theme.dim
                        font.family: Theme.mono
                        font.pixelSize: 11 * root.s
                    }
                }

                Item {
                    width: parent.width
                    height: 18 * root.s
                    Text {
                        anchors.left: parent.left
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Microphone"
                        color: Theme.dim
                        font.pixelSize: 11.5 * root.s
                    }
                    Text {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.micMuted ? "Muted" : "Live"
                        color: root.micMuted ? "#ef4444" : Theme.bright
                        font.family: Theme.mono
                        font.pixelSize: 11 * root.s
                    }
                }
            }
        }

        // Quick actions
        Repeater {
            model: [
                { "id": "open", "label": "Open SideBridge" },
                { "id": "mic", "label": root.micMuted ? "Unmute Microphone" : "Mute Microphone" },
                { "id": "kvm", "label": "Restart Lan Mouse" },
                { "id": "files", "label": "Open Received Files" }
            ]

            delegate: Rectangle {
                id: btn
                required property var modelData
                width: col.width
                height: 30 * root.s
                radius: 7 * root.s
                color: btnArea.containsMouse
                    ? Qt.rgba(Theme.bright.r, Theme.bright.g, Theme.bright.b, 0.12)
                    : Qt.rgba(Theme.bright.r, Theme.bright.g, Theme.bright.b, 0.06)

                Text {
                    anchors.left: parent.left
                    anchors.leftMargin: 10 * root.s
                    anchors.verticalCenter: parent.verticalCenter
                    text: btn.modelData.label
                    color: Theme.bright
                    font.pixelSize: 12 * root.s
                }

                MouseArea {
                    id: btnArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (!root.service)
                            return;
                        if (btn.modelData.id === "open") root.service.openApp();
                        else if (btn.modelData.id === "mic") root.service.toggleMic();
                        else if (btn.modelData.id === "kvm") root.service.restartKvm();
                        else if (btn.modelData.id === "files") root.service.openFiles();
                    }
                }
            }
        }
    }
}
