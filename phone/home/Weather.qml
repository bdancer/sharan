import QtQuick 2.6
import Connman 0.2
import Nemo.Configuration 1.0
import org.nemomobile.lipstick 0.1
import "weather.js" as W

// The weather for the home and the lock screen: the chosen places, the last answer and when to ask again. What it means is in weather.js.
// Asked only while somebody looks at one of the two screens, and never before a city is chosen.
Item {
    id: weather

    property bool onHome            // these screens are in front, with the weather on them
    property bool onLock
    readonly property bool seen: (onHome || onLock) && Lipstick.compositor.visible
    readonly property var choice: W.chosen(saved.value)
    readonly property var places: W.places(choice)
    readonly property string main: places.length ? places[0].id : ""
    readonly property var units: ({ f: choice.f, wind: choice.wind, h12: hours.value !== "24" })
    readonly property var last: W.kept(answer.value)
    property double time: Date.now()
    readonly property double slot: Math.floor(time / (30 * 60000))      // hours begin with one of these everywhere
    readonly property var views: { var out = {}, t = slot && Date.now(); places.forEach(function (p) { out[p.id] = W.view(last, p.at, t) }); return out }
    readonly property var view: views[main] || null                     // the main place now, null when nothing is known

    property var request: null
    property double tried
    property double located
    property bool lost                                                  // it can't be found out where the phone is
    readonly property bool allowed: !here.item || here.item.allowed     // the phone's Location switch
    readonly property bool offline: network.available && !network.connected
    function trouble(place) {                                           // why there is nothing to show for it
        if (place.id === "own" && !place.at) return !allowed ? "Location Is Off" : lost ? "Location Not Found" : "Finding Your Location"
        return request ? "Loading" : "No Connection"
    }

    function put(change) { var c = choice; for (var k in change) c[k] = change[k]; saved.value = JSON.stringify(c); soon.restart() }

    function ask(now) {
        time = Date.now()
        var ats = places.map(function (p) { return p.at }).filter(function (a, i, all) { return a && all.indexOf(a) === i })
        if (request || !seen && !now || here.item && here.item.asking) return
        if (choice.own && here.item && time - located > W.ASK) { here.item.ask(); if (here.item.asking) return }
        if (now || !offline && W.due(last, ats, time) && time - tried > W.AGAIN) fetch(ats)
    }
    function fetch(ats) {
        tried = Date.now()
        request = get(W.url(ats), function (text) {
            request = null
            if (text) try { answer.value = JSON.stringify({ time: Date.now(), say: W.parse(text, ats) }) } catch (e) { console.log("weather:", e) }
            time = Date.now()
        })
    }
    // done(text), "" when there was no good answer. Nothing about the person or the phone goes with it, not even the language.
    function get(url, done) {
        var r = new XMLHttpRequest, timer = patience.createObject(weather), end = function (text) { if (!timer) return; timer.destroy(); timer = null; done(text) }
        r.onreadystatechange = function () { if (r.readyState === XMLHttpRequest.DONE) end(r.status === 200 ? r.responseText : "") }
        timer.triggered.connect(function () { end(""); r.abort() })
        r.open("GET", url)
        r.setRequestHeader("Accept-Language", "en")
        r.send()
        return r
    }
    Component { id: patience; Timer { interval: 15000; running: true } }

    onSeenChanged: if (!seen && here.item) here.item.stop()
    onOfflineChanged: if (!offline) { tried = 0; ask() }
    Timer { interval: 60000; repeat: true; triggeredOnStart: true; running: weather.seen; onTriggered: weather.ask() }
    Timer { id: soon; interval: 50; onTriggered: { weather.tried = 0; weather.ask() } }       // after a change, when everything that hangs on it is there

    Loader { id: here; active: weather.choice.own; source: "Here.qml"; onActiveChanged: { weather.located = 0; weather.lost = false } }
    Connections {
        target: here.item
        onFound: { weather.located = Date.now(); weather.lost = false; weather.put({ here: W.at(lat, lon) }) }
        onLost: { weather.located = Date.now(); weather.lost = true; soon.restart() }          // with the place it had before, if any
        onAllowedChanged: { weather.located = 0; weather.ask() }
    }
    NetworkManager { id: network }
    // "undo" leaves these alone: they are the person's choice and no change of the system
    ConfigurationValue { id: saved; key: "/apps/phone-home/weather"; defaultValue: "" }
    ConfigurationValue { id: answer; key: "/apps/phone-home/weather-last"; defaultValue: "" }
    ConfigurationValue { id: hours; key: "/sailfish/i18n/lc_timeformat24h" }
}
