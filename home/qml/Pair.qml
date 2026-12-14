import QtQuick 2.6
import org.kde.bluezqt 1.0 as Bluez
import Sharan.Home 1.0

// A Bluetooth device wants to pair or to connect, see Pairing in questions.h
Question {
    id: pair

    property string what
    property string device
    property string code
    readonly property var its: device ? Bluez.Manager.deviceForUbi(device) : null
    readonly property string name: its && its.name || "this device"

    open: what !== ""
    onLeft: finish(false, {})
    function finish(yes, values) { agent.answer(yes, values.code || ""); what = "" }

    Pairing {
        id: agent
        onAsked: { pair.code = code; pair.device = device; pair.what = what }
        onOver: pair.what = ""
    }
    Connections {                           // the code was typed there
        target: pair.what === "type" ? pair.its : null
        ignoreUnknownSignals: true
        onPairedChanged: pair.what = ""
    }
    Ask {
        shown: pair.open
        title: pair.what === "connect" ? "Connect to " + pair.name + "?" : "Pair with " + pair.name + "?"
        text: ({ same: "Make sure it shows the same code.", type: "Type this code there, then press Enter.", pin: "Type the code of the device. Often it is 0000 or 1234.",
                 passkey: "Type the code that it shows.", connect: "It wants to connect to your phone.", pair: "It wants to pair with your phone." })[pair.what] || ""
        code: pair.what === "same" || pair.what === "type" ? pair.code : ""
        fields: pair.what === "pin" ? [{ name: "code", label: "Code", least: 1 }] : pair.what === "passkey" ? [{ name: "code", label: "Code", least: 1, digits: true }] : []
        words: pair.what === "type" ? ["Close"] : ["Cancel", pair.what === "connect" ? "Connect" : "Pair"]
        onDone: pair.finish(yes, values)
    }
}
