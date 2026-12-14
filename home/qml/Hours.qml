import QtQuick 2.6
import "weather.js" as W

// The next 24 hours: pictures, the line of the temperature in its colors, the chance of rain in bars. "reading" is the hour under the
// finger, -1 without one. Line and bars are painted once for a new answer or theme; reading only moves what lies on top.
Item {
    id: chart

    property var hours: []
    property var units
    property int reading: -1
    readonly property real k: height / 132              // of the drawing
    readonly property real step: width / Math.max(1, hours.length)
    readonly property real low: hours.reduce(function (m, h) { return Math.min(m, h.t) }, 99) - 1
    readonly property real high: hours.reduce(function (m, h) { return Math.max(m, h.t) }, -99) + 1
    readonly property bool light: !!look.c.light
    function cx(i) { return (i + .5) * step }
    function cy(t) { return (48 + (1 - (t - low) / (high - low)) * 36) * k }
    function hold(x, w) { return Math.max(0, Math.min(width - w, x - w / 2)) }          // centered on x, but not over the edge
    function at(x) { return Math.max(0, Math.min(hours.length - 1, Math.floor(x / step))) }

    height: look.chart
    onHoursChanged: paint()
    onVisibleChanged: if (visible) paint()
    Connections { target: look; onCChanged: chart.paint() }
    function paint() { line.requestPaint(); bars.requestPaint() }

    Canvas {
        id: bars
        anchors.fill: parent
        opacity: chart.reading < 0 ? .75 : .3
        onPaint: {
            var c = getContext("2d")
            c.clearRect(0, 0, width, height)
            c.fillStyle = String(look.rain)
            chart.hours.forEach(function (h, i) { if (h.rain) c.fillRect(i * chart.step + 2 * chart.k, (112 - h.rain * .2) * chart.k, chart.step - 4 * chart.k, h.rain * .2 * chart.k) })
        }
    }
    Rectangle {                                         // the bar of the hour that is read
        readonly property real rain: chart.reading < 0 ? 0 : chart.hours[chart.reading].rain
        visible: rain > 0
        x: chart.reading * chart.step + 2 * chart.k; y: (112 - rain * .2) * chart.k
        width: chart.step - 4 * chart.k; height: rain * .2 * chart.k
        color: look.rain
        opacity: .75
    }
    Rectangle { visible: chart.reading >= 0; x: chart.cx(chart.reading) - width / 2; y: 26 * chart.k; width: look.thin; height: 88 * chart.k; color: look.track }
    Canvas {
        id: line
        anchors.fill: parent
        onPaint: {
            var c = getContext("2d"), n = chart.hours.length
            c.clearRect(0, 0, width, height)
            if (n < 2) return
            var ink = c.createLinearGradient(0, 0, width, 0)
            chart.hours.forEach(function (h, i) { ink.addColorStop((i + .5) / n, String(look.warm(h.t))) })
            c.strokeStyle = ink; c.lineWidth = look.line; c.lineJoin = "round"; c.lineCap = "round"
            c.beginPath()
            chart.hours.forEach(function (h, i) { if (i) c.lineTo(chart.cx(i), chart.cy(h.t)); else c.moveTo(chart.cx(i), chart.cy(h.t)) })
            c.stroke()
        }
    }

    Component {
        id: mark
        Item {
            id: one
            property int i
            property bool large
            readonly property var hour: chart.hours[i] || { h: 0, t: 0, rain: 0, kind: "" }
            readonly property real x0: chart.cx(i)
            Sky { x: chart.hold(one.x0, width); width: look.s24; kind: one.hour.kind; light: chart.light }
            Label { x: chart.hold(one.x0, width); y: chart.cy(one.hour.t) - height - look.s4; text: W.temp(one.hour.t, chart.units); color: look.c.on; font.pixelSize: one.large ? look.small : look.tiny }
            Rectangle { x: one.x0 - width / 2; y: chart.cy(one.hour.t) - height / 2; width: one.large ? look.s8 + look.thin : look.s4 + look.thin; height: width; radius: width / 2; color: look.c.on }
            Label {
                x: chart.hold(one.x0, width); y: chart.height - height
                text: !one.i ? "Now" : one.large ? W.hour(one.hour.h, chart.units) : W.tick(one.hour.h, chart.units)
                color: look.c.sub; font { family: look.medium; pixelSize: look.tiny }
            }
        }
    }
    Repeater {
        model: { var out = []; chart.hours.forEach(function (h, i) { if (!i || i > 2 && i < 23 && h.h % 3 === 0) out.push(i) }); return out }
        Loader { visible: chart.reading < 0; sourceComponent: mark; onLoaded: item.i = modelData }
    }
    Loader { active: chart.reading >= 0; sourceComponent: mark; onLoaded: { item.large = true; item.i = Qt.binding(function () { return Math.max(0, chart.reading) }) } }
}
