// node test_senders.js: which picture each kind of notification gets
const fs = require("fs"), assert = require("assert"), vm = require("vm")
const S = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/senders.js", "utf8").replace(".pragma library", ""), S)
const app = (file, title, icon) => ({ file: `/usr/share/applications/${file}.desktop`, title, icon })
const apps = [app("jolla-messages", "Messages", "icon-launcher-messaging"), app("voicecall-ui", "Phone", "icon-launcher-phone"), app("jolla-clock", "Clock", "icon-launcher-clock"),
              app("jolla-settings", "Settings", "icon-launcher-settings"), app("apkd_maps", "Maps", "/var/lib/maps.png")]
const table = [     // what is sent: icon, category, owner, name of the app -> what is shown
    ["SMS", "icon-lock-sms", "x-nemo.messaging.sms", "", "", "messaging"],
    ["chat", "", "im.received", "", "", "messaging"],
    ["message not sent", "icon-lock-information", "x-nemo.messaging.error", "", "", "messaging"],
    ["missed call", "icon-lock-missed-call", "x-nemo.call.missed", "", "", "phone"],
    ["voicemail", "icon-lock-voicemail", "x-nemo.messaging.voicemail", "", "", "phone"],
    ["call failed", "icon-system-warning", "x-jolla.cellular.error", "", "Warnings", "phone"],
    ["missed alarm", "icon-lock-alarm", "", "jolla-alarm-ui", "", "clock"],
    ["missed alarm without an icon", "icon-lock-information", "", "", "Clock", "clock"],
    ["calendar reminder", "icon-lock-calendar", "", "", "", "calendar"],
    ["email", "icon-lock-email", "x-nemo.email", "", "", "email"],
    ["updates in the store", "icon-launcher-jolla-apps", "x-nemo.software-update", "store-client", "", "store"],
    ["system update", "icon-lock-system-update", "x-nemo.system-update", "", "", "sailfish teal"],
    ["battery", "icon-system-charging", "x-nemo.battery", "", "", "battery green"],
    ["storage nearly full", "icon-lock-warning", "x-jolla.lipstick.diskspace", "", "", "storage orange"],
    ["lock code runs out", "icon-lock-settings", "x-jolla.lipstick.devicelock.expiry", "", "Security", "setting grey"],
    ["memory card", "icon-s-sd-card", "", "", "", "sd-card orange"],
    ["USB", "icon-system-usb", "", "", "", "usb blue"],
    ["Bluetooth", "icon-s-bluetooth", "", "", "", "bluetooth blue"],
    ["network", "icon-system-connection-wlan", "", "", "Settings", "wlan blue"],
    ["screenshot (see patch.py)", "icon-launcher-gallery", "", "", "", "gallery"],
    ["Android app on the home screen", "/data/icon.png", "", "", "Maps", "/var/lib/maps.png"],
    ["Android app not on the home screen", "/data/icon.png", "", "", "Other", "file:///data/icon.png"],
    ["a warning of nobody", "icon-system-warning", "", "", "", "warning orange"],
    ["nothing known", "", "", "", "", "about grey"],
    ["nothing known", "icon-lock-information", "", "", "Thing", "about grey"],
]
for (const [what, icon, category, owner, name, want] of table) {
    const f = S.face({ icon, category, owner, name }, apps)
    assert.strictEqual(f.tile ? f.tile.replace("icon-launcher-", "") : f.picture || f.sign + " " + f.hue, want, what)
}
console.log("ok,", table.length, "kinds of notifications")
