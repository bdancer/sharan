import QtQuick 2.6
import Connman 0.2
import Nemo.Configuration 1.0
import Nemo.DBus 2.0
import Nemo.Mce 1.0
import QOfono 0.2
import org.kde.bluezqt 1.0 as Bluez
import org.nemomobile.devicelock 1.0
import org.nemomobile.lipstick 0.1
import org.nemomobile.ofono 1.0
import org.nemomobile.systemsettings 1.0
import "signs.js" as Signs

// The phone's switches and signs, asked once for the status bar and the quick controls.
Item {
    id: system

    readonly property var before: [silent ? "status-silent" : "", quiet.value ? "status-do-not-disturb" : "", alarms.item && alarms.item.some ? "status-alarm" : ""].filter(Boolean)
    readonly property var after: [vpnOn ? "status-vpn" : "", bluetooth.connected ? "status-bluetooth-connected" : bluetooth.powered ? "status-bluetooth" : "", wifiSign]
        .concat(network.offlineMode ? ["status-airplane-mode"] : cells).concat([batterySign]).filter(Boolean)

    /* ---------- network ---------- */

    readonly property bool flight: network.offlineMode
    readonly property bool vpnOn: !!vpn && vpn.connected
    readonly property string wifiSign: wifi.tethering ? "status-data-share" : !wifi.powered ? "" : network.connectedWifi
        ? "status-wlan-" + Math.max(0, Math.min(4, Math.floor((network.connectedWifi.strength + 14) / 20))) : "status-wlan-no-signal"
    property var cells: []
    function readCells() { var r = []; for (var i = 0; i < modems.count; i++) r.push(modems.itemAt(i) ? modems.itemAt(i).sign : ""); cells = r }

    NetworkManager {
        id: network
        onTechnologiesChanged: system.find()
        onAvailabilityChanged: system.find()
        onCellularServicesChanged: system.find()
    }
    function find() {
        wifi.path = network.technologyPathForType("wifi") || ""
        mobile.path = network.servicesList("cellular")[0] || ""
    }
    Component.onCompleted: find()
    NetworkTechnology { id: wifi }
    NetworkService { id: mobile }
    OfonoModemManager { id: sims }
    Repeater {
        id: modems
        model: sims.availableModems
        onCountChanged: system.readCells()
        Item {
            readonly property string sign: !sims.ready ? "" : Signs.cell(net.status, net.strength, !!sims.presentSims[index], sims.presentSimCount, index)
            onSignChanged: system.readCells()
            OfonoNetworkRegistration { id: net; modemPath: modelData }
        }
    }
    property var vpn: null              // the one that is connected, otherwise the one that was used last
    Connections { target: VpnModel; onCountChanged: system.chooseVpn(); onConnectedChanged: system.chooseVpn() }
    function chooseVpn() {
        var used = null
        for (var i = 0; i < VpnModel.count; i++) {
            var one = VpnModel.vpnManager.get(i)
            if (one && (one.connected || !used || one.autoConnect && !used.connected)) used = one
        }
        vpn = used
    }
    DBusInterface { id: tunnel; bus: DBus.SystemBus; service: "net.connman.vpn"; path: system.vpn ? system.vpn.path : ""; iface: "net.connman.vpn.Connection" }
    QtObject {
        id: bluetooth
        readonly property var adapter: Bluez.Manager.usableAdapter || Bluez.Manager.adapters[0] || null
        readonly property bool powered: !!adapter && adapter.powered
        readonly property bool connected: powered && adapter.connected
    }

    /* ---------- battery, sound and the rest ---------- */

    // as full as it is, in tenths, never empty while there is some: green with a bolt while charging, red at 20% and less (Sign.qml)
    readonly property int tenths: Math.max(level.percent > 0 ? 1 : 0, Math.round(level.percent / 10))
    readonly property string batterySign: !level.valid ? (charging ? "status-charge" : "status-battery")
        : charging ? "status-battery-charge-" + Math.max(1, tenths) : level.percent <= 20 ? "status-battery-low-" + Math.max(1, tenths) : "status-battery-" + tenths
    readonly property bool charging: charger.charging
    readonly property alias battery: level
    readonly property bool silent: profile.profile === "silent"
    readonly property alias network: network
    readonly property alias sims: sims
    MceBatteryLevel { id: level }
    MceChargerState { id: charger }
    ProfileControl { id: profile }
    ConfigurationValue { id: quiet; key: "/lipstick/do_not_disturb"; defaultValue: false }
    LocationSettings { id: location }
    DisplaySettings { id: display }
    readonly property alias display: display
    Loader { id: alarms; source: "Alarms.qml" }
    DBusInterface {
        id: torch
        property bool on
        service: "org.sailfish.flashlight.provider"
        path: "/org/sailfish/flashlight/provider"
        iface: "org.sailfish.flashlight.provider"
        signalsEnabled: true
        function flashlightOnChanged(now) { on = now }
    }

    // The quick controls by the name of their drawing: what it is called, whether it can be used now, whether it is on, how it is changed.
    // "open": also without the lock code.
    readonly property bool hasSim: sims.presentSimCount > 0
    readonly property var controls: ({
        flight: { name: "Flight Mode", some: network.available, on: network.offlineMode },
        mobile: { name: "Mobile Data", some: !!mobile.path && !network.offlineMode, on: mobile.connected || mobile.autoConnect },
        wlan: { name: "Wi-Fi", some: !!wifi.path, on: wifi.powered },
        bt: { name: "Bluetooth", some: !!bluetooth.adapter, on: bluetooth.powered },
        rot: { name: "Rotation", some: true, on: !!display.orientationLock && display.orientationLock !== "dynamic", open: true },
        silent: { name: "Silent Mode", some: true, on: silent, open: true },
        dnd: { name: "Do Not Disturb", some: true, on: !!quiet.value, open: true },
        torch: { name: "Flashlight", some: true, on: torch.on, open: true },
        loc: { name: "Location", some: true, on: location.locationEnabled },
        hot: { name: "Hotspot", some: hasSim && !network.offlineMode && !!wifi.path, on: wifi.tethering },
        vpn: { name: "VPN", some: !!vpn, on: vpnOn },
        save: { name: "Battery Saver", some: true, on: display.powerSaveModeForced, open: true }
    })
    // their pages in Sharan Settings and in the original one
    readonly property var pages: ({ wlan: ["Wifi", "wlan"], bt: ["Bluetooth", "bluetooth"], mobile: ["Sim", "mobile"], vpn: ["Vpn", "vpn"], hot: ["Hotspot", "tethering"], loc: ["Location", "gps_and_location"] })
    function change(what) {
        var want = !controls[what].on
        switch (what) {
        case "flight": network.offlineMode = want; break
        case "mobile": mobile.autoConnect = want; if (want) mobile.requestConnect(); else mobile.requestDisconnect(); break
        case "wlan": wifi.powered = want; break
        case "bt": bluetooth.adapter.powered = want; break
        case "rot": display.orientationLock = want ? ["portrait", "landscape", "portrait-inverted", "landscape-inverted"][Lipstick.compositor.angle / 90] : "dynamic"; break
        case "silent": profile.profile = want ? "silent" : "general"; break
        case "dnd": quiet.value = want; break
        case "torch": torch.call("toggleFlashlight", []); break
        case "loc": location.locationEnabled = want; break
        case "hot": wifi.tethering = want; break
        case "vpn": tunnel.call(want ? "Connect" : "Disconnect", []); break
        case "save": display.powerSaveModeForced = want; break
        }
    }

    readonly property bool unlocked: DeviceLock.state === DeviceLock.Unlocked
    readonly property bool mayRead: unlocked || DeviceLock.state === DeviceLock.Locked && DeviceLock.showNotifications

    // The phone is turned off by dsme, which lets the person on the screen do it
    DBusInterface { id: dsme; bus: DBus.SystemBus; service: "com.nokia.dsme"; path: "/com/nokia/dsme/request"; iface: "com.nokia.dsme.request" }
    function powerOff() { dsme.call("req_shutdown", []) }
    function restart() { dsme.call("req_reboot", []) }
}
