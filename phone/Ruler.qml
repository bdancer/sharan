import QtQuick 2.6
import Sailfish.Silica 1.0
import Sailfish.Silica.private 1.0 as Parts

// Test copy only: measures what is on the screen against DESIGN.md. measure(item) names what breaks a rule, in units of 2.5 pixels.
// bench.py puts one into Remote.qml and one into every app (see parts()), where it runs what is written to app.js.
Item {
    id: ruler
    property Item window
    readonly property real k: Theme.paddingSmall / 4
    readonly property var steps: [0, 4, 8, 12, 16, 24, 32, 48]
    readonly property real gutter: Theme.horizontalPageMargin / k
    readonly property var insets: steps.concat([gutter, 2 * gutter, gutter + 8, gutter + 32 + 12, gutter + 24 + 12, 2 * gutter + 32 + 12, 2 * gutter + 24 + 12])
    function near(list, v) { return list.some(function (s) { return Math.abs(s - v) < .7 }) }
    function n(v) { return Math.round(v * 10) / 10 }
    function what(b) { return (b.kind === "text" ? "'" + b.item.text.replace(/<[^>]*>/g, "").replace(/\n/g, " ").slice(0, 28) + "'" : b.item.toString().replace(/_QML.*|\(.*/g, "") + (b.item.source ? " " + b.item.source.toString().split("/").pop() : "")) + "@" + [b.x, b.y, b.r - b.x, b.b - b.y].map(Math.round) }
    function arrow(b) { return b.item.text === "›" }        // its ink is much smaller than its line
    function inside(a, b) { return a.x > b.x - 1 && a.r < b.r + 1 && a.y > b.y - 1 && a.b < b.b + 1 }

    function area(b) { return (b.r - b.x) * (b.b - b.y) }
    function holds(a, b) { for (; b; b = b.parent) if (b === a) return true; return false }

    function collect(root) {
        var out = [], W = root.width / k, H = root.height / k
        var look = function (item, clip, seen) {
            if (!item.visible || item.opacity < .05 || item === ruler || item.objectName === "edge") return
            seen *= item.opacity
            var p = item.mapToItem(root, 0, 0), q = item.mapToItem(root, item.width, item.height)
            var box = { item: item, x: Math.min(p.x, q.x) / k, y: Math.min(p.y, q.y) / k, r: Math.max(p.x, q.x) / k, b: Math.max(p.y, q.y) / k }
            var shown = !(box.r <= clip.x + .5 || box.x >= clip.r - .5 || box.b <= clip.y + .5 || box.y >= clip.b - .5)
            if (item.clip) { if (!shown) return; clip = { x: Math.max(clip.x, box.x), y: Math.max(clip.y, box.y), r: Math.min(clip.r, box.r), b: Math.min(clip.b, box.b), list: clip.list || item.contentY !== undefined && box.b - box.y > H / 3 } }      // list: there is more when it is scrolled
            if (shown && box.r - box.x > .5 && box.b - box.y > .5) {
                var z = p.x < q.x ? 1 : 0
                if (item.text !== undefined && item.contentWidth !== undefined && item.font !== undefined && item.wrapMode !== undefined) {
                    if (item.text !== "" && item.color.a > .05) {
                        // the ink: without the paddings and where the alignment puts it
                        var w = item.contentWidth * item.scale / k, h = item.contentHeight * item.scale / k, l = item.horizontalAlignment, v = item.verticalAlignment, t = (item.topPadding || 0) / k, d = (item.bottomPadding || 0) / k
                        var lp = (item.leftPadding || 0) / k, rp = (item.rightPadding || 0) / k
                        if (item.readOnly === undefined && w < box.r - box.x + 1) { var fx = l === Text.AlignRight ? box.r - rp - w : l === Text.AlignHCenter ? (box.x + lp + box.r - rp - w) / 2 : box.x + lp; box.x = fx; box.r = fx + w }
                        // longer than its place, and neither cut nor faded
                        box.wide = item.readOnly === undefined && w > (item.width * item.scale) / k + 1 && !item.truncationMode && !item.elide
                        var fy = v === Text.AlignBottom ? box.b - d - h : v === Text.AlignVCenter ? (box.y + t + box.b - d - h) / 2 : box.y + t
                        box.y = fy; box.b = fy + h
                        box.kind = "text"
                    }
                } else if (item.containsMouse !== undefined && item.drag !== undefined) {
                    // not the areas which only catch what is beside something, nor whole pages
                    if (item.enabled && !(box.r - box.x > W * .9 && box.b - box.y > H * .3)) box.kind = "tap"
                } else if (item.radius !== undefined && item.gradient !== undefined) {
                    if (item.color.a > .03 && seen > .1 && box.b - box.y > 4 && box.r - box.x > 4) { box.kind = "card"; if (box.y < clip.y) box.y = clip.y; if (box.b > clip.b) box.b = clip.b; if (box.x < clip.x) box.x = clip.x; if (box.r > clip.r) box.r = clip.r }
                } else if (item.source !== undefined && item.status !== undefined && item.progress !== undefined && item.source != "" && item.width < root.width * .5) box.kind = "icon"
                if (box.kind) { box.clip = clip; out.push(box) }
                // what is painted over by something solid is not on the screen
                if (box.kind === "card" && item.color.a * seen > .9 && area(box) > 1500) out = out.filter(function (o) {
                    return o === box || (Math.min(o.r, box.r) - Math.max(o.x, box.x)) * (Math.min(o.b, box.b) - Math.max(o.y, box.y)) < area(o) * .5 || o.r < box.x || o.b < box.y || o.x > box.r || o.y > box.b || holds(o.item, item)
                })
            }
            var kids = [], list = item.visibleChildren          // not children: Silica's BackgroundItem has a property of its own with that name
            for (var i = 0; i < list.length; i++) kids.push({ n: i, i: list[i] })
            kids.sort(function (a, b) { return a.i.z - b.i.z || a.n - b.n }).forEach(function (c) { look(c.i, clip, seen) })
        }
        look(root, { x: 0, y: 0, r: W, b: H }, 1)
        return out
    }

    function measure(root) {
        var all = collect(root), W = root.width / k, H = root.height / k, bad = {}, say = function (t) { bad[t] = 1 }
        var of = function (kind) { return all.filter(function (b) { return b.kind === kind }) }
        var texts = of("text"), icons = of("icon"), taps = of("tap"), cards = of("card").filter(function (c) { return c.r - c.x < W + 1 && !(c.r - c.x > W - 1 && c.b - c.y > H * .8) })
        var screen = { x: 0, y: 0, r: W, b: H }
        var home = function (b) {         // the smallest card around it, or the screen
            var best = screen
            cards.forEach(function (c) { if (c !== b && inside(b, c) && area(c) > area(b) * 1.02 && area(c) < area(best)) best = c })
            return best
        }
        var visible = function (b) { return b.y > b.clip.y - 1 && b.b < b.clip.b + 1 }
        // 0. lines: a path is never broken, and the last line has more than one word (texts.py puts hard spaces there)
        texts.forEach(function (b) {
            var t = String(b.item.text)
            if (!(b.item.lineCount > 1) || b.item.readOnly !== undefined) return
            if (/ [|›]|[|›] /.test(t)) say("PATH broken over two lines: " + what(b))
            if (/^.{14,} [^ <>%]{1,14} [^ \u00a0<>%]{1,14}$/.test(t.split("\n").pop()) && !/^\d|\d$/.test(t)) say("LAST WORD may stand alone: " + what(b))
        })
        // 1. edges
        texts.concat(icons).concat(cards).forEach(function (b) {
            if (!visible(b) || b.x < 0 || b.r > W || arrow(b)) return
            if (b.kind === "card" && b.item.radius > 0 && b.item.radius >= b.item.height / 2 - 1 && b.r - b.x < 33 && Math.abs(b.item.width - b.item.height) < 2) return     // knobs of switches and sliders
            var c = home(b), l = b.x - c.x, r = c.r - b.r
            if (c !== screen && c.b - c.y < 26) return        // a part of a bar
            if (near(insets, l) || near(insets, r) || Math.abs(l - r) < 1.2) return
            // in the middle of something it can be tapped with, or a step away from what is left or right of it
            if (taps.some(function (t) { return inside(b, t) && area(t) < area(c) && Math.abs((b.x + b.r) - (t.x + t.r)) < 1.5 })) return
            if (all.some(function (o) { return o !== b && o.kind !== "tap" && o.y < b.b && o.b > b.y && (arrow(o) && o.x > b.r - 1 && o.x < b.r + 14 || near(steps, b.x - o.r) || near(steps, o.x - b.r) || Math.abs(b.x - o.x) < .7 && o.kind !== "text") })) return
            if (all.some(function (o) { return o !== b && o.kind === b.kind && (o.b <= b.y + 1 || o.y >= b.b - 1) && (Math.abs(o.x - b.x) < .7 || Math.abs(o.r - b.r) < .7 || Math.abs(o.x + o.r - b.x - b.r) < 1) })) return
            say("EDGE " + what(b) + " is " + n(l) + " from the left and " + n(r) + " from the right of " + (c === screen ? "the screen" : what(c)))
        })
        // a heading: 8 above its card
        texts.forEach(function (t) {
            if (t.item.font.pixelSize > Theme.fontSizeSmall) return
            cards.forEach(function (c) {
                var gap = c.y - t.b
                if (c.r - c.x > 200 && gap > -1 && gap < 40 && Math.abs(t.x - c.x - gutter) < 1 && Math.abs(gap - 8) > 2.5 && visible(t) && visible(c) && home(t) === screen
                        && !texts.concat(icons).concat(cards).some(function (o) { return o !== t && o !== c && o.y >= t.b - 2 && o.b <= c.y + 2 && o.b > o.y })) say("HEADING " + n(gap) + " above its card " + what(t))
            })
        })
        // the page's title: 8 above what follows
        texts.forEach(function (t) {
            if (t.item.font.pixelSize < Theme.fontSizeLarge || t.y > 80 || Math.abs(t.x - gutter) > 1 || home(t) !== screen) return
            var next = null
            texts.concat(icons).concat(cards).forEach(function (o) { if (o.y >= t.b - 2 && o.r - o.x > 20 && (!next || o.y < next.y)) next = o })
            var beside = icons.filter(function (i) { return i.y < t.b && i.b > t.b && i.x > t.r })[0]       // an app's large icon: 8 below it
            if (beside && next && near([8], next.y - beside.b)) return
            if (next && next.kind === "card" && next.y - t.b < 60 && Math.abs(next.y - t.b - 8) > 1.5) say("TITLE " + n(next.y - t.b) + " above " + what(next))
        })
        // text which leaves the card it begins in, or which something on the page cuts off; Jolla's icons in rows are 24
        texts.forEach(function (t) {
            if (arrow(t)) return
            var c = null
            cards.forEach(function (o) { if (t.x >= o.x - 1 && t.r <= o.r + 1 && t.y >= o.y - 1 && t.y < o.b - 2 && (!c || area(o) < area(c))) c = o })
            if (c && t.b > c.b + 1.5 && c.b < H - 2 && !(t.clip.list && c.b > t.clip.b - 1)) say("LEAVES " + what(t) + " by " + n(t.b - c.b) + " " + what(c))
            if (!t.clip.list) if (t.b > t.clip.b + 2 && t.clip.b < H - 4 || t.y < t.clip.y - 2 && t.clip.y > 4) say("TRIMMED " + what(t))
        })
        icons.forEach(function (i) {
            var c = home(i)
            if (c !== screen && c.r - c.x > W * .7 && c.b - c.y < 200 && /icon-[ml]-/.test(String(i.item.source)) && i.b - i.y > 28) say("ICON " + n(i.b - i.y) + " high " + what(i))
        })
        // 2. gaps between cards one below the other
        cards.forEach(function (a) {
            if (a.b - a.y < 10) return          // dots
            var next = null
            cards.forEach(function (b) { if (b !== a && b.b - b.y > 10 && b.y > a.b - .5 && b.x < a.r && b.r > a.x && home(a) === home(b) && (!next || b.y < next.y)) next = b })
            if (next && next.y - a.b < 50 && !near(steps, next.y - a.b) && !texts.concat(icons).some(function (t) { return t.y > a.b - 1 && t.b < next.y + 1 })) say("GAP " + n(next.y - a.b) + " between " + what(a) + " and " + what(next))
        })
        // 3. touch
        taps.forEach(function (a, i) {
            if (!visible(a)) return
            var w = a.r - a.x, h = a.b - a.y
            if (w < 47 || h < 47) say("SMALL " + n(w) + "x" + n(h) + " " + what(a))
            var face = function (t) { var f = cards.concat(icons).filter(function (c) { return inside(c, t) && area(c) > area(t) * .2 }).sort(function (p, q) { return area(q) - area(p) })[0]; return f || t }
            for (var j = i + 1; j < taps.length; j++) {
                var b = taps[j]
                if (Math.min(a.r - a.x, b.r - b.x) > W * .85 || inside(a, b) || inside(b, a) || a.item.more !== undefined || b.item.more !== undefined /* the arrow of a row */ || !visible(b) || holds(a.item, b.item) || holds(b.item, a.item) || /^TabButton/.test(a.item) && /^TabButton/.test(b.item)) continue
                var f = face(a), g = face(b), dx = Math.max(f.x - g.r, g.x - f.r), dy = Math.max(f.y - g.b, g.y - f.b)
                if (Math.abs(dy) < 1 && Math.abs(f.x - g.x) < 1 && Math.abs(f.r - g.r) < 1) continue          // rows of a list
                if (Math.max(dx, dy) < 7.3) say("CLOSE " + n(Math.max(dx, dy)) + " " + what(a) + " and " + what(b))
            }
        })
        var key = function (b) { var c = home(b); return c !== screen && c.item.radius >= c.item.height / 2 - 1 && Math.abs(c.r - c.x - c.b + c.y) < 1 }       // of a number pad
        // 4. texts
        texts.forEach(function (t, i) {
            if (t.item.truncated) say("CUT " + what(t))
            if (t.wide) say("WIDE " + what(t))
            if (t.x < -1 || t.r > W + 1) { if (t.x < W && t.r > 0) say("OUT " + what(t)) }
            if (t.item.font.pixelSize / k < 12 && !/^Tile/.test(t.item.parent.parent)) say("TINY " + n(t.item.font.pixelSize / k) + " " + what(t))
            // a title and the smaller text below it: 4 between them (8 in a dialog)
            texts.forEach(function (o) {
                var gap = o.y - t.b
                if (o !== t && gap < 3.5 && gap > -6 && o.b > t.b && Math.min(t.r, o.r) - Math.max(t.x, o.x) > 8 && t.item.font.pixelSize !== o.item.font.pixelSize && o.item.font.pixelSize < Theme.fontSizeHuge && !/^Tile/.test(t.item.parent.parent) && home(t) === home(o) && !key(t) && visible(t) && visible(o))
                    say("GLUED " + n(gap) + " between " + what(t) + " and " + what(o))
            })
            texts.slice(i + 1).concat(icons).forEach(function (o) {
                if (Math.min(t.r, o.r) - Math.max(t.x, o.x) > 2 && Math.min(t.b, o.b) - Math.max(t.y, o.y) > 4 && visible(t) && visible(o) && !inside(t, o) && !arrow(t) && !arrow(o) && !(key(t) && home(t) === home(o))) say("OVER " + what(t) + " and " + what(o))
            })
        })
        // text in something round (the group of a digit and its letters is measured by its ink and not by its lines): the corners of its ink 6 inside the curve
        texts.forEach(function (t) {
            var c = null
            cards.forEach(function (o) { if (inside(t, { x: o.x - 6, y: o.y - 6, r: o.r + 6, b: o.b + 6 }) && (t.x + t.r) / 2 > o.x && (t.x + t.r) / 2 < o.r && area(o) > area(t) * .8 && (!c || area(o) < area(c))) c = o })
            if (!c || c.item.radius < c.item.height / 2 - 1 || c.b - c.y < 20 || !visible(t)) return
            var size = t.item.font.pixelSize * t.item.scale / k, base = t.y + t.item.baselineOffset / k - (t.item.topPadding || 0) / k, R = (c.b - c.y) / 2, my = (c.y + c.b) / 2
            var top = base - .73 * size, low = base + (/[gjpqy]/.test(t.item.text) ? .2 * size : 0)
            var room = Math.min.apply(null, [[t.x, top], [t.r, top], [t.x, low], [t.r, low]].map(function (p) {
                var dx = p[0] < c.x + R ? c.x + R - p[0] : p[0] > c.r - R ? p[0] - c.r + R : 0, dy = p[1] - my
                return R - Math.sqrt(dx * dx + dy * dy)
            }))
            if (room < 6) say("CURVE " + n(room) + " inside " + what(t) + " in " + what(c))
        })
        // something in a tile or card with round corners: as far from the curve as from the sides
        var round = function (b) { return b.kind === "card" ? Math.min(b.item.radius / k, (b.r - b.x) / 2, (b.b - b.y) / 2) : /^Tile/.test(b.item.parent) ? (b.r - b.x) * 17 / 62 : 0 }
        cards.concat(icons).forEach(function (b) {
            var c = null
            cards.forEach(function (o) { if (o !== b && inside(b, o) && area(o) > area(b) * 1.02 && (!c || area(o) < area(c))) c = o })
            if (!c || !visible(b) || b.b - b.y < 8 || b.kind === "icon" && !round(b)) return       // signs have no corners
            var R = round(c), r = round(b), near = [];
            [[b.x - c.x, b.y - c.y], [c.r - b.r, b.y - c.y], [b.x - c.x, c.b - b.b], [c.r - b.r, c.b - b.b]].forEach(function (d) {
                var x = R - d[0] - r, y = R - d[1] - r, side = Math.min(d[0], d[1])
                if (side > 2 && x > 0 && y > 0) near.push(side - (R - r - Math.sqrt(x * x + y * y)))
            })
            if (near.length && Math.max.apply(null, near) > 1.5) say("ROUND " + n(Math.max.apply(null, near)) + " nearer to the round corner than to the sides: " + what(b) + " in " + what(c))
        })
        // 5. round corners of the glass: 8 from the edges and the curve
        var R = Math.max(Screen.topLeftCorner.radius, Screen.topRightCorner.radius) / k
        texts.concat(icons).concat(cards).forEach(function (b) {
            if (b.r - b.x > W * .8 || b.y > R || !visible(b)) return
            var round = b.kind === "card" ? Math.min(b.item.radius / k, (b.r - b.x) / 2, (b.b - b.y) / 2) : 0
            var left = b.x + b.r < W, x = (left ? b.x : W - b.r) + round, y = b.y + (b.kind === "text" ? (b.b - b.y) * .26 : 0) + round      // text: from the top of its capitals
            if (x - round < 7.5 || y - round < 7 || x < R && y < R && Math.sqrt((R - x) * (R - x) + (R - y) * (R - y)) > R - round - 7.5) say("CORNER " + what(b))
        })
        // 6. beside the notch everything ends 4 before its shoulder, below the shoulder 4 before the notch
        var hole = Screen.topCutout
        if (Screen.hasCutouts && W < H) texts.concat(icons).concat(cards).forEach(function (b) {
            if (b.r - b.x > W / 2 || !visible(b)) return
            var top = b.y + (b.kind === "text" ? (b.b - b.y) * .2 : 0), out = 4 + (top * k < 38 ? 38 / k : 0)
            var gap = top - (hole.y + hole.height) / k
            if (b.kind === "text" && gap > -.5 && gap < 15.5 && b.r > hole.x / k && b.x < (hole.x + hole.width) / k) say("UNDER " + n(gap) + " under the notch: " + what(b))
            if (top < (hole.y + hole.height) / k - .5 && b.r > hole.x / k - out + .5 && b.x < (hole.x + hole.width) / k + out - .5) say("NOTCH " + what(b))
        })
        return Object.keys(bad)
    }

    // Taps the row with this name
    function click(text, item) {
        item = item || window
        if (item.text === text && item.visible) for (var up = item; up; up = up.parent) if (up.clicked) { up.clicked(null); return true }
        for (var i = 0; i < item.visibleChildren.length; i++) if (click(text, item.visibleChildren[i])) return true
        return false
    }
    function scroll(y, item) {          // the flickable of the page in front
        item = item || window.pageStack.currentPage
        if (item.contentY !== undefined && item.height > window.height / 2) { item.contentY = y < 0 ? Math.max(item.originY || 0, (item.originY || 0) + item.contentHeight - item.height) : y; return item.contentHeight / k }
        for (var i = 0; i < item.visibleChildren.length; i++) { var r = scroll(y, item.visibleChildren[i]); if (r) return r }
        return 0
    }
    // JSON.stringify would walk through an item's parents, children and windows without end
    function plain(v) {
        if (v === null || v === undefined || typeof v !== "object") return typeof v === "function" ? "function" : v
        if (Object.prototype.toString.call(v) === "[object Array]") return v.map(plain)
        if (v.objectName !== undefined || v.destroyed !== undefined || v.constructor !== Object) return String(v)
        var out = {}
        for (var k in v) out[k] = plain(v[k])
        return out
    }
    // ---------- a whole list in one go, see "all" in bench.py ----------
    // Each job [name, code, picture?] runs its code, waits until everything is loaded and nothing has moved for three frames, is
    // measured, photographed, and starts the next one. A name with "-" in front is only a step on the way: nothing is measured.
    property var host: ruler            // in the home screen: Remote.qml
    property var jobs: []
    property int at: -1
    property bool busy
    property int still
    property real sign
    property double since
    property double hold                // nothing is measured before this time; a job may set it, for what loads out of sight
    property real frame                 // changes with every drawn frame, and only while the window is shown
    readonly property bool working: at >= 0 && at < jobs.length
    NumberAnimation on frame { running: ruler.working; from: 0; to: 1e8; duration: 1e9 }
    onFrameChanged: {
        if (!working || busy || Date.now() < hold) return
        var s = host.idle() ? state(host.stage()) : -1
        still = s >= 0 && Math.abs(s - sign) < .01 ? still + 1 : 0
        sign = s
        if (still >= 2) finish("")
    }
    Timer { interval: 100; repeat: true; running: ruler.working && !ruler.busy; onTriggered: if (Date.now() - ruler.since > 2000) ruler.finish(ruler.sign < 0 ? "STILL LOADING after 2 s" : "STILL MOVING after 2 s, or not shown") }
    function go(list) { jobs = list; at = -1; busy = false; next(); return "started" }
    function next() {
        at++
        if (!working) { console.log("JOBS DONE"); return }
        console.log("JOB == " + jobs[at][0])
        still = 0; sign = -1; since = Date.now(); busy = false
        try { var said = host.run(jobs[at][1]); if (/^WRONG/.test(said)) console.log("JOB", JSON.stringify([jobs[at][0], 0, [said]])) } catch (e) { console.log("JOB", JSON.stringify([jobs[at][0], 0, ["ERROR " + e]])) }
    }
    function finish(why) {
        busy = true
        var job = jobs[at], took = Date.now() - since, out = []
        if (job[0][0] !== "-") try { out = host.measure_() } catch (e) { out = ["ERROR " + e] }
        console.log("JOB", JSON.stringify([job[0], took, (why ? [why] : []).concat(out), Date.now() - since - took]))
        if (job[2]) host.save(job[0], next); else next()
    }
    // a number which changes when something moves, comes or goes; below 0 while a part or picture is still being loaded
    function state(root) {
        var sum = 0, loading = false
        var walk = function (i, d) {
            if (!i.visible || i.opacity < .01) return
            if (i.progress !== undefined && i.source !== undefined && i.status === Loader.Loading) loading = true
            sum += (i.x + 2 * i.y + 3 * i.width + 5 * i.height + 100 * i.opacity) * (1 + d % 7) + (i.text !== undefined ? String(i.text).length : 0)
            for (var n = 0, list = i.visibleChildren; n < list.length; n++) walk(list[n], d + 1)
        }
        walk(root, 0)
        return loading ? -1 : Math.abs(sum)
    }
    // the same for an app
    function stage() { return window }
    readonly property bool dressed: !Parts.Skin.c.page || String(Theme.primaryColor) === "#" + Parts.Skin.c.on.slice(-6).toLowerCase()     // the theme's colors come a moment later, see Dress.qml
    function idle() { var p = window.pageStack; return dressed && ( !p || !p.busy && (!p.currentPage || p.currentPage.status === PageStatus.Active)) }
    function run(code) { return eval(code) }
    function measure_() { return measure(window) }
    property Item back
    function save(name, done) {
        for (var top = window; top.parent && top.parent.parent;) top = top.parent     // the one above all is not QML's: no picture
        if (!back) back = Qt.createQmlObject("import QtQuick 2.6; import Sailfish.Silica.private 1.0; Rectangle { objectName: 'edge'; z: -1e6; width: parent.width; height: parent.height; color: Skin.c.page || 'black' }", top)      // the home screen's, see Cover.qml
        window._backgroundColor = Parts.Skin.c.page || "black"        // the bars at the top are a hole in the window: here nothing is behind it
        var can = top.grabToImage(function (r) { r.saveToFile("/home/defaultuser/phone-home/shots/all/" + name + ".bmp"); done() }, Qt.size(top.width, top.height))
        if (!can) { console.log("JOB", JSON.stringify([name, 0, ["NO PICTURE"]])); done() }
    }
    // a page of Settings by its name, or the settings of an app
    function page(name) {
        var full = "system_settings/" + name
        var entry = window._mainPage.objectForPath(full)        // without a SIM card Settings leaves these three out
        window.showSettingsPage(full, entry ? entry.data()["params"]["source"]
            : "/tmp/phone-settings/pages/" + { mobile: "mobile/mainpage", pin_code: "pin/pin", tethering: "tethering/mainpage" }[name.split("/")[1]] + ".qml")
    }

    property string last
    Timer {
        id: ear
        property bool asked
        interval: 150; repeat: true
        running: !!ruler.window && Qt.application.active && Qt.application.arguments[0].indexOf("lipstick") < 0
        onTriggered: {
            if (!asked) {       // its list of jobs, if there is one
                asked = true
                var j = new XMLHttpRequest
                j.onreadystatechange = function () { if (j.readyState === XMLHttpRequest.DONE && j.responseText) ruler.go(JSON.parse(j.responseText)) }
                j.open("GET", "file:///home/defaultuser/phone-home/jobs/" + Qt.application.arguments[0].split("/").pop() + ".json")
                j.send()
            }
            var r = new XMLHttpRequest
            r.onreadystatechange = function () {
                if (r.readyState !== XMLHttpRequest.DONE || r.responseText === ruler.last || !r.responseText) return
                var first = ruler.last === ""
                ruler.last = r.responseText
                if (first) return           // left over from an earlier program
                var out
                try { out = eval(r.responseText) } catch (e) { out = "ERROR " + e }
                console.log("RULER", JSON.stringify(plain(out)))
            }
            r.open("GET", "file:///home/defaultuser/phone-home/app.js")
            r.send()
        }
    }
}
