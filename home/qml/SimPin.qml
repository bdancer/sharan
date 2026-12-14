import QtQuick 2.6
import Nemo.DBus 2.0
import QOfono 0.2
import org.nemomobile.lipstick 0.1

// Asks for the PIN of a SIM card, or its PUK after too many wrong ones. It comes when a card asks, and when the phone's settings do.
Item {
    id: query

    property var waiting: []                // modems whose card asks
    property var later: ({})                // those that were put off, until somebody asks for them
    readonly property string modem: waiting[0] || ""
    readonly property bool shown: modem !== "" && !Lipstick.compositor.locked
    property string puk                     // typed already, now the new PIN
    property string fresh                   // the new PIN, typed once: it is asked a second time, a slip would lock the card again
    property string said                    // about the last answer
    readonly property string tries: { var left = (sim.pinRetries || {})[sim.pinRequired]; return left > 0 ? left + (left === 1 ? " try left" : " tries left") : "" }
    visible: shown

    Repeater {
        model: Lipstick.compositor.system.sims.availableModems
        Item {
            readonly property bool asks: card.pinRequired === OfonoSimManager.SimPin || card.pinRequired === OfonoSimManager.SimPuk
            onAsksChanged: query.set(modelData, asks && !query.later[modelData])
            OfonoSimManager { id: card; modemPath: modelData }
        }
    }
    function set(path, asks) { var w = waiting.filter(function (p) { return p !== path }); if (asks) w.push(path); waiting = w; puk = ""; fresh = ""; said = ""; pad.bad = false; pad.clear() }
    function putOff() { later[modem] = true; set(modem, false) }

    // The settings ask for it when a card is switched on again
    DBusAdaptor {
        service: "com.jolla.lipstick"
        path: "/com/jolla/PinQuery"
        iface: "com.jolla.PinQuery"
        function requestSimPin(modemPath) { query.later = {}; query.set(modemPath || Lipstick.compositor.system.sims.availableModems[0] || "", true) }
    }

    OfonoSimManager {
        id: sim
        readonly property bool blocked: pinRequired === OfonoSimManager.SimPuk
        modemPath: query.modem
        onEnterPinComplete: query.answered(error)
        onResetPinComplete: query.answered(error)
    }
    function answered(error) {
        pad.waiting = false
        puk = ""
        fresh = ""
        if (error === OfonoSimManager.NoError) { set(modem, false); return }
        pad.bad = true
        said = "Wrong code" + (tries ? ", " + tries : "")
        pad.shake()
    }
    Rectangle { anchors.fill: parent; color: look.c.page || look.dark; opacity: look.c.page ? 1 : .94 }
    Pad {
        id: pad
        readonly property int number: Lipstick.compositor.system.sims.availableModems.indexOf(query.modem) + 1
        anchors.fill: parent
        title: !sim.blocked ? "Enter SIM PIN" : !query.puk ? "Enter PUK" : query.fresh ? "Repeat the New PIN" : "Choose a New PIN"
        note: query.said || (query.puk ? "" : query.tries)          // how many tries are left is said before the first one
        least: sim.blocked && !query.puk ? 8 : 4
        most: 8
        other: Lipstick.compositor.system.sims.availableModems.length > 1 ? "SIM " + number : ""
        onEntered: {
            if (!sim.blocked) { waiting = true; sim.enterPin(sim.pinRequired, code) }
            else if (!query.puk) { query.puk = code; query.said = ""; bad = false }
            else if (!query.fresh) { query.fresh = code; query.said = ""; bad = false }
            else if (code !== query.fresh) { query.fresh = ""; query.said = "The two PINs differ"; bad = true; shake() }
            else { waiting = true; sim.resetPin(sim.pinRequired, query.puk, code) }
            clear()
        }
        onLeft: query.putOff()
    }
}
