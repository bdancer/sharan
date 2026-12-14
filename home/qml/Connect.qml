import QtQuick 2.6
import Connman 0.2
import Nemo.DBus 2.0
import Nemo.Notifications 1.0 as Nemo
import org.nemomobile.lipstick 0.1
import Sharan.Home 1.0

// A program needs the internet: the Wi-Fi networks to choose from, and the password of one. The questions come from connectionagent
// (the phone's agent of connman), the wish for a network from any program, see Networks in questions.h.
Question {
    id: connect

    readonly property var system: Lipstick.compositor.system
    readonly property var network: system.network
    property bool tapped                    // mobile data, here
    property bool listed                    // the networks, and not only a password that somebody else's connection needs
    property string type                    // "wifi", "cellular" or "": what the program asked for
    property string chosen                  // the network that was tapped last
    property string asking                  // the one whose password is needed
    property bool answered
    property var paths: []
    property string trouble
    readonly property bool wifi: type !== "cellular"

    open: listed || asking !== ""
    onLeft: cancel()

    Networks {
        id: door
        onAsked: connect.show(type)
        onPasswordAsked: { connect.show("wifi"); connect.join(service) }        // the old one is wrong: connman asks for another when it connects
    }
    DBusInterface {
        id: agent
        service: "com.jolla.Connectiond"; path: "/Connectiond"; iface: "com.jolla.Connectiond"
        signalsEnabled: true
        watchServiceStatus: true
        function userInputRequested(service, fields) {
            password.fields = password.describe(fields)
            connect.answered = false
            connect.asking = service
        }
        function userInputCanceled() { connect.asking = "" }
        function errorReported(service, error) {
            if (service === connect.chosen || connect.listed) connect.trouble = /invalid-key|passphrase/i.test(error) ? "Wrong password for " + one.name : "Could not connect" + (one.name ? " to " + one.name : "")
        }
        function requestBrowser(url, name) { portal.url = url; portal.previewBody = name; portal.body = name; portal.publish() }
    }
    function reply(values) { agent.typedCall("sendUserReply", [{ type: "a{sv}", value: values }]); answered = true; asking = "" }

    function show(what) { type = what; trouble = ""; chosen = ""; tapped = false; listed = true; read(); scan() }
    function join(path) { chosen = path; trouble = ""; one.requestConnect() }
    function cancel() { if (asking) { if (!answered) reply({}); chosen = "" } else if (listed) close(false) }
    function close(connected) { listed = false; chosen = ""; door.connectionSelectorClosed(connected) }
    function scan() { if (wifi && technology.path && technology.powered) technology.scan() }
    function read() { if (listed) paths = network.servicesList("wifi") }
    onVisibleChanged: if (!visible) type = ""

    Connections { target: connect.network; onServicesListChanged: connect.read(); onTechnologiesChanged: connect.read() }
    NetworkTechnology { id: technology; path: connect.listed ? connect.network.technologyPathForType("wifi") : ""; onPoweredChanged: connect.scan() }
    Timer { interval: 12000; repeat: true; running: connect.shown && connect.listed && !connect.asking; onTriggered: connect.scan() }
    NetworkService { id: one; path: connect.chosen; onConnectedChanged: if (connected && connect.listed) connect.close(true) }
    NetworkService { id: needy; path: connect.asking }
    readonly property bool mobile: listed && type !== "wifi" && system.controls.mobile.on && !!network.connected
    onMobileChanged: if (mobile && tapped) close(true)

    // A network that wants a page to be read and agreed to first
    Nemo.Notification {
        id: portal
        property string url
        appName: "Wi-Fi"
        appIcon: "icon-lock-information"
        summary: "Sign In to Wi-Fi"
        previewSummary: summary
        remoteActions: [{ name: "default", displayName: "Sign In" }]
        onClicked: browser.typedCall("openUrl", [{ type: "as", value: [url] }])
    }
    DBusInterface { id: browser; service: "org.sailfishos.captiveportal"; path: "/"; iface: "org.sailfishos.captiveportal" }

    Ask {
        visible: connect.asking === ""
        title: connect.wifi ? "Choose a Network" : "Connect to the Internet"
        bad: connect.trouble
        words: ["Cancel"]
        onDone: connect.cancel()
        Column {
            width: parent.width
            Toggle {
                visible: connect.type !== "wifi" && connect.system.controls.mobile.some
                width: parent.width; text: "Mobile Data"; on: connect.system.controls.mobile.on
                onClicked: { connect.tapped = !on; connect.system.change("mobile") }
            }
            Toggle {
                visible: connect.wifi && connect.system.controls.wlan.some
                width: parent.width; text: "Wi-Fi"; on: connect.system.controls.wlan.on
                onClicked: connect.system.change("wlan")
            }
            Label {
                visible: connect.wifi && connect.system.controls.wlan.on && !list.count
                x: look.gutter; height: look.s48; verticalAlignment: Text.AlignVCenter
                text: "Looking for networks"; color: look.c.sub; font { family: look.medium; pixelSize: look.body }
            }
            ListView {
                id: list
                visible: connect.wifi && connect.system.controls.wlan.on
                width: parent.width; height: Math.min(contentHeight, 7.5 * look.s48)
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: connect.paths
                delegate: MouseArea {
                    id: row
                    readonly property bool locked: service.securityType !== NetworkService.SecurityNone
                    readonly property string state_: service.connected ? "Connected" : service.connecting ? "Connecting" : service.saved ? "Saved" : ""
                    width: list.width; height: service.name ? look.s48 : 0      // one that hides its name can only be added in Settings
                    visible: height > 0
                    onClicked: if (service.connected) connect.close(true); else connect.join(modelData)
                    NetworkService { id: service; path: modelData }
                    Rectangle { anchors.fill: parent; color: look.c.press; visible: row.pressed }
                    Rectangle { x: look.gutter; width: parent.width - 2 * x; height: 1; color: look.c.line }
                    Sign { id: waves; x: look.gutter; anchors.verticalCenter: parent.verticalCenter; sign: "status-wlan-" + Math.max(0, Math.min(4, Math.floor((service.strength + 14) / 20))); color: look.c.on }
                    Label {
                        anchors { left: waves.right; leftMargin: look.s12; right: side.left; rightMargin: look.s8; verticalCenter: parent.verticalCenter }
                        elide: Text.ElideRight; text: service.name; color: look.c.on; font { family: look.medium; pixelSize: look.body }
                    }
                    Row {
                        id: side
                        anchors { right: parent.right; rightMargin: look.gutter; verticalCenter: parent.verticalCenter }
                        spacing: look.s8
                        Label { anchors.verticalCenter: parent.verticalCenter; text: row.state_; color: look.c.sub }
                        Glyph { visible: row.locked; anchors.verticalCenter: parent.verticalCenter; width: look.s16; file: "icons/icon-m-device-lock.png"; color: look.c.sub }
                    }
                }
            }
        }
    }
    Ask {
        id: password
        visible: connect.asking !== ""
        shown: connect.asking !== ""
        title: needy.name ? "Password for " + needy.name : "Password of the Network"
        bad: connect.trouble
        words: ["Cancel", "Connect"]
        onDone: if (yes) { connect.trouble = ""; connect.reply(values) } else connect.cancel()
    }
}
