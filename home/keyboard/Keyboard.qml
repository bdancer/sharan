import QtQuick 2.6
import Nemo.Configuration 1.0
import com.meego.maliitquick 1.0
import "../themes.js" as Themes
import "engine.js" as Engine
import "layouts.js" as Layouts
import "emoji.js" as Emoji

// Sharan's keyboard, for the open keyboard program Maliit: plugin/sharan-keyboard.qml loads it. The keys are no items that take touches:
// engine.js says where they are, one area takes every finger, and this file decides what a finger means. What is typed goes to the app at
// once, and "before" is our own copy of the text in front of the cursor, because the app's comes later.
Item {
    id: kb
    readonly property QtObject im: MInputMethodQuick            // what the keyboard program gives to its keyboard
    width: im.screenWidth
    height: im.screenHeight

    /* ---------- sizes and colors: 387 units are the short side; the theme is the home screen's ---------- */

    readonly property real u: Math.min(im.screenWidth, im.screenHeight) / 387
    readonly property int angle: im.appOrientation
    readonly property bool wide: angle % 180 !== 0
    readonly property real notch: { var c = cutouts.value; return wide && c && c.length && c[0].length === 4 && !c[0][1] ? c[0][3] / u : 0 }
    readonly property real thin: Math.max(1, Math.round(u))
    readonly property var c: Themes.get(home.theme)
    readonly property bool light: !!c.light
    readonly property bool glass: !c.page                       // that theme's keys are veils on the wallpaper; here they lie on its sheet
    function solid(x) { return "#" + x.slice(-6) }
    readonly property color back: solid(light ? c.line : c.sheet)
    readonly property color face: glass ? c.chip : light ? c.menu : c.line
    readonly property color plain: glass ? c.press : light ? Qt.darker(c.line, 1.12) : c.menu   // the keys without a letter
    readonly property color card: glass ? c.menu : face                                         // what floats above the keys
    readonly property color onCard: glass ? c.onMenu : c.on
    readonly property color sub: light ? c.on : c.sub
    readonly property color down: light ? c.sub : c.on                                          // under the finger, and a shift that is on
    readonly property color onDown: glass ? "#15181d" : solid(light ? c.menu : c.page)
    readonly property color shade: light ? "#33000000" : "#66000000"
    readonly property string family: letters.name
    FontLoader { id: letters; source: "../fonts/Medium.ttf" }

    /* ---------- settings ---------- */

    ConfigurationGroup { id: home; path: "/apps/phone-home"; property string theme: "tokyo-night" }
    ConfigurationValue { id: cutouts; key: "/desktop/sailfish/silica/cutouts" }
    ConfigurationGroup {
        id: set
        path: "/apps/phone-keyboard"
        property bool comma: true
        property bool numbers: false
        property bool correct: false
        property bool vibrate: true
        property int hold: 350                  // ms until a held key shows what else it has
        property string recent_emoji
    }
    // The phone's Settings and ours write these: "xx.qml". What we do not have is left out, and there is always one
    ConfigurationGroup { id: chosen; path: "/sailfish/text_input"; property var enabled_layouts; property string active_layout }
    readonly property var codes: Engine.enabled(chosen.enabled_layouts, Layouts.all, Qt.locale().name)
    readonly property string code: { var a = Engine.plain(chosen.active_layout); return codes.filter(function (c) { return c.toLowerCase() === a })[0] || codes[0] }
    readonly property var layout: Layouts.all[code]
    function use(code) { chosen.active_layout = code + ".qml" }

    /* ---------- what is to be seen ---------- */

    readonly property bool shown: im.active
    readonly property int type: seeking ? 0 : im.contentType
    readonly property bool secret: im.hiddenText
    readonly property bool pad: type === Engine.NUMBER || type === Engine.PHONE
    property string page: "letters"             // letters, signs, more
    property int shift                          // 1: the next letter, 2: all of them
    property string query                       // what is looked for among the emoji
    property bool seeking                       // the keys write into that query
    property bool emoji                         // the emoji stand where the keys were
    property var found: []
    readonly property bool upper: shift > 0 && page === "letters" && !pad
    readonly property var board: Engine.keys(layout, { w: turned.width / u, wide: wide, page: page, type: type, numbers: set.numbers, comma: set.comma,
                                                       globe: codes.length > 1, emoji: !secret && !seeking, pad: notch })
    readonly property real bar: pad ? 0 : Math.round((wide ? 46 : 44) * u)
    readonly property real foot: Math.round((wide ? 4 : 38) * u)        // the home screen's swipe begins below the keys
    readonly property real high: bar + Math.round(board.height * u) + foot
    property real ink: 1                        // the letters fade while the space bar moves the cursor
    Behavior on ink { NumberAnimation { duration: 150 } }

    // Where it is on the screen, for the apps and for the home screen. Closed: at once nothing, and never an empty region, which would be the whole screen.
    readonly property rect place: !shown ? Qt.rect(-1, -1, 1, 1) : angle === 90 ? Qt.rect(0, 0, high, height) : angle === 180 ? Qt.rect(0, 0, width, high)
        : angle === 270 ? Qt.rect(width - high, 0, high, height) : Qt.rect(0, height - high, width, high)
    onPlaceChanged: report()
    Component.onCompleted: report()
    function report() {
        im.setScreenRegion(place)
        im.setInputMethodArea(shown ? place : Qt.rect(0, 0, 0, 0))
    }

    /* ---------- the text ---------- */

    property string before                      // in front of the cursor
    property real edited                        // when we changed it last
    property bool spaced                        // its last space came with a word from the bar: a comma takes its place
    property real spaceAt
    property var undo: null                     // { typed, fixed }: Backspace takes a correction back
    property string waits                       // a space that waits for the answer about this word
    property var offers: []                     // [{ text, own }] in the bar
    property int question                       // answers to an older one are dropped
    property string fix                         // what the space bar would write instead
    property string offered                     // the word the offers belong to
    property int asked: -1                      // the offer that asks whether it is to be forgotten
    readonly property bool predicts: im.predictionEnabled && !secret && type === 0 && !!layout.words
    readonly property int holdTime: set.hold

    function tick() { if (set.vibrate && buzz.item) buzz.item.play() }
    function commit(text, back) {               // back: so many characters in front of the cursor go
        back = Math.min(back || 0, before.length)
        im.sendCommit(text, -back, back)
        before = before.substring(0, before.length - back) + text
        edited = Date.now()
        settle.restart()
    }
    function write(text) {
        if (seeking) { query += text; return }
        if (waits) { waits = ""; commit(" ") }
        undo = null
        if (spaced && before.slice(-1) === " " && (Engine.isSign(text) || text === layout.comma[0] || text === layout.dot[0])) commit(text + " ", 1)
        else commit(text)
        spaced = false
        ask()
    }
    function space() {
        if (seeking) { query += " "; return }
        var now = Date.now(), word = Engine.word(before)
        if (set.correct && predicts && word && offered !== word && !waits) { waits = word; return }      // the answer comes in a moment
        waits = ""
        undo = null
        if (set.correct && predicts && word && fix && offered === word) {
            undo = { typed: word + " ", fixed: fix + " " }
            commit(fix + " ", word.length)
        } else if (!word && type === 0 && now - spaceAt < 600 && before.slice(-1) === " " && before.length > 1 && !Engine.APART.test(before.slice(-2, -1))) {
            commit(layout.dot[0] + " ", 1)      // two spaces after a word: its full stop
            now = 0
        } else {
            if (word) heard(word)
            commit(" ")
        }
        spaceAt = now
        spaced = false
        page = "letters"
        ask()
    }
    function erase() {
        if (seeking) { if (query) query = query.slice(0, -1); else seeking = false; return }
        if (waits) { waits = ""; commit(" ") }
        spaced = false
        if (undo && before.slice(-undo.fixed.length) === undo.fixed) {
            commit(undo.typed, undo.fixed.length)
            undo = null
        } else {
            undo = null
            var n = before.length - Emoji.start(before, before.length)         // an emoji is several characters
            if (n > 1 && !im.hasSelection) commit("", n)
            else {
                send(Qt.Key_Backspace, 0, "\b")
                before = before.slice(0, -1)
                edited = Date.now()
                settle.restart()
            }
        }
        ask()
    }
    function enter() {
        var word = Engine.word(before)
        if (waits) { waits = ""; commit(" ") }
        else if (word) heard(word)
        undo = null
        edited = 0
        im.activateActionKey()
    }
    function put(emoji) {                       // from the panel or the search
        undo = null
        commit(emoji)
        var used = [emoji]
        recent.forEach(function (e) { if (e !== emoji) used.push(e) })
        set.recent_emoji = used.slice(0, 40).join(" ")
    }
    readonly property var recent: set.recent_emoji ? set.recent_emoji.split(" ") : []
    // The app pastes itself, as for the keys of a keyboard with real keys: what was copied never comes to the keyboard's program.
    function paste() {
        undo = null
        send(Qt.Key_V, Qt.ControlModifier)
        ask()
    }

    // Our copy against the app's text in front of the cursor. The app tells it late after a change of ours, so this waits for quiet first.
    function sync() {
        if (!im.surroundingTextValid) return
        var text = im.surroundingText.slice(0, im.cursorPosition)
        if (text === before) return
        before = text
        undo = null
        spaced = false
        ask()
    }
    Timer { id: settle; interval: 300; onTriggered: kb.sync() }
    function told() { if (Date.now() - edited > settle.interval) sync(); else settle.restart() }
    onBeforeChanged: {                          // a sentence begins with a capital, where the field wants that
        if (shift < 2) shift = im.autoCapitalizationEnabled && !secret && type === 0 && layout.upper !== false && Engine.capital(before, layout.dot[0]) ? 1 : 0
    }
    Connections {
        target: kb.im
        onSurroundingTextChanged: kb.told()
        onCursorPositionChanged: {
            kb.told()
            var f = kb.fingers[kb.last], text = im.surroundingText, at = im.cursorPosition
            // the space bar moves the cursor, and apps step through an emoji character by character: on, until it is passed
            if (f && f.cursor && f.way && im.surroundingTextValid && at > 0 && at < text.length && Emoji.inside(text, at)) kb.arrow(f.way, 1)
        }
        onContentTypeChanged: kb.page = "letters"
        onActiveChanged: {
            kb.letGo()
            if (!kb.shown) return
            kb.page = "letters"
            kb.emoji = kb.seeking = false
            kb.shift = 0
            kb.before = "\n"                    // so that an empty field counts as a change
            kb.before = ""
            kb.edited = 0
            kb.sync()
            kb.load()
            kb.ask()
        }
    }

    /* ---------- the words: words.js in a thread of its own ---------- */

    // A list is read when its layout is used for the first time. What somebody typed three times and no list knows is offered too:
    // those words lie in the settings, are never written anywhere else, and never come from a field that hides its text.
    ConfigurationValue { id: learned; key: "/apps/phone-keyboard/learned/" + (kb.layout.words || "none"); defaultValue: "{}" }
    property string loaded: "-"
    onCodeChanged: if (shown) load()
    function own() { try { return JSON.parse(learned.value) } catch (e) { return {} } }
    function load() {
        if (loaded === code) return
        loaded = code
        var words = own()
        worker.sendMessage({ load: layout.words ? [layout.words] : [], own: Object.keys(words).map(function (w) { return [w, words[w]] }),
                             keys: Engine.places(Engine.keys(layout, { w: 387, page: "letters" }).keys) })
    }
    function ask() {
        asked = -1
        if (!predicts) { offers = []; fix = offered = ""; return }
        var word = Engine.word(before)
        worker.sendMessage({ word: word, before: Engine.said(before), question: ++question })
    }
    function heard(word) { if (predicts) worker.sendMessage({ typed: word }) }
    function take(n) {
        var offer = offers[n], word = Engine.word(before)
        if (!offer || offered !== word) return
        if (asked === n) {
            var words = own()
            delete words[offer.text]
            delete words[offer.text.toLowerCase()]
            learned.value = JSON.stringify(words)
            worker.sendMessage({ forget: offer.text })
            ask()
            return
        }
        if (!n && word) heard(word)
        undo = null
        commit(offer.text + " ", word.length)
        spaced = true
        ask()
    }
    onQueryChanged: worker.sendMessage({ find: query, files: codes.map(function (c) { return Layouts.all[c].find }).filter(function (f, i, all) { return f && all.indexOf(f) === i }),
                                         question: ++question })
    onSeekingChanged: { query = ""; found = [] }
    WorkerScript {
        id: worker
        onMessage: {
            if (messageObject.keep) {
                var words = kb.own(), most = Object.keys(words)
                words[messageObject.keep] = (words[messageObject.keep] || 0) + 1
                if (most.length > 400) most.sort(function (a, b) { return words[a] - words[b] }).slice(0, 100).forEach(function (w) { delete words[w] })
                learned.value = JSON.stringify(words)
            } else if (messageObject.question !== kb.question) return
            else if (messageObject.emoji) kb.found = messageObject.emoji
            else {
                kb.offers = messageObject.words
                kb.offered = messageObject.word
                kb.fix = messageObject.fix || ""
                if (kb.waits) kb.space()
            }
        }
        source: "words.js"
    }

    /* ---------- the fingers ---------- */

    property var fingers: ({})                  // id: { index, kind, text, more, to, x0 y0 t0 where and when it came down, x y where it is }
    property int last: -1                       // the newest one: the letter above the key and what a held key shows are its
    property var downs: []                      // the keys under fingers
    property int balloon: -1                    // the key whose letter stands above the finger
    property var cells: []                      // what the held key offers
    property int cell
    property bool listed                        // the list of layouts is open
    property int listRow: -1
    property real listFrom: -1                  // where the finger was when it opened, until it moves
    property real shiftAt

    function now(key) { return upper ? key.upper : key.text }
    function seen(text) { return text && Layouts.marks.indexOf(text.charAt(0)) >= 0 ? "◌" + text : text }      // a mark alone would not be seen
    function typeWaiting() { Engine.waiting(fingers).forEach(function (f) { kb.write(f.text) }) }
    function letGo() {                          // nobody means anything any more
        fingers = ({})
        downs = []
        cells = []
        balloon = last = -1
        listed = false
        ink = 1
        hold.stop()
        again.stop()
    }
    function press(id, x, y) {
        var index = Engine.at(board.keys, x, y)
        if (index < 0) return
        typeWaiting()
        var key = board.keys[index]
        var f = Engine.down(fingers, id, { index: index, kind: key.kind, text: now(key), more: upper ? key.moreUpper : key.more, to: key.to, x0: x, y0: y, t0: Date.now(), x: x, y: y })
        tick()
        downs = downs.concat([index])
        last = id
        cells = []
        again.stop()
        balloon = key.kind === "char" ? index : -1
        if (key.kind === "char" ? f.more.length > 1 : key.kind === "space" || key.kind === "globe") hold.restart()
        else hold.stop()
        if (key.kind === "back") {
            var was = before
            erase()
            f.took = was.length > before.length && was.indexOf(before) === 0 ? was.slice(before.length) : ""
            again.interval = 400
            again.count = 0
            again.restart()
        } else if (key.kind === "shift") {
            shift = Date.now() - shiftAt < 350 ? 2 : shift ? 0 : 1          // twice quickly: it stays
            shiftAt = Date.now()
        }
    }
    function move(id, x, y) {
        var f = fingers[id]
        if (!f) return
        f.x = x
        f.y = y
        if (cells.length && id === last) {
            var over = Math.floor((x - held.x / u - 3) / 38)
            cell = over < 0 ? 0 : over < cells.length ? over : cells.length - 1
        } else if (listed && id === last) {
            if (listFrom >= 0 && Math.abs(y - listFrom) < 10) return
            listFrom = -1
            listRow = list.rowAt(x * u, (y + bar / u) * u)
        } else if (f.cursor || f.kind === "space") {
            steer(f)
        } else if (f.wipes || f.kind === "back") {
            wipe(f)
        } else if (y - f.y0 > 70 && Math.abs(x - f.x0) < (y - f.y0) / 2 && Date.now() - f.t0 < 400) {
            letGo()                             // a swipe down: away with the keyboard
            im.userHide()
        } else if (f.kind === "char" && !f.done) {
            var index = Engine.at(board.keys, x, y), key = board.keys[index]
            if (index < 0 || index === f.index || key.kind !== "char") return
            downs = downs.filter(function (i) { return i !== f.index }).concat([index])       // the finger slid to another letter: that one is meant
            f.index = index
            f.text = now(key)
            f.more = upper ? key.moreUpper : key.more
            if (id !== last) return
            balloon = index
            if (f.more.length > 1) hold.restart()
            else hold.stop()
        }
    }
    function release(id) {
        var f = Engine.up(fingers, id)
        if (!f) return
        var here = Engine.at(board.keys, f.x, f.y) === f.index
        downs = downs.filter(function (i) { return i !== f.index })
        var newest = id === last
        if (newest) {
            hold.stop()
            balloon = last = -1
        }
        if (f.kind === "char") {
            var text = cells.length && newest ? cells[cell] : f.text
            if (newest) cells = []
            if (!f.done) write(text)
        } else if (f.kind === "space") {
            if (f.cursor) ink = 1
            else space()
        } else if (f.kind === "back") again.stop()
        else if (f.kind === "globe") {
            if (!listed) { if (here) use(codes[(codes.indexOf(code) + 1) % codes.length]) }
            else if (listFrom < 0) list.pick(listRow)                           // slid to a row and let go; without a move the list stays for a tap
        } else if (!here) return
        else if (f.kind === "page") page = f.to
        else if (f.kind === "emoji") emoji = true
        else if (f.kind === "enter" && (!im.actionKeyOverride || im.actionKeyOverride.enabled)) enter()
    }
    Timer {
        id: hold
        interval: set.hold
        onTriggered: {
            var f = kb.fingers[kb.last]
            if (!f) return
            if (f.kind === "char" && !f.done) {
                kb.cells = f.more
                kb.cell = Math.max(0, f.more.indexOf(f.text))
                kb.tick()
            } else if (f.kind === "space" && !f.cursor) {       // held: the cursor goes wherever the finger goes
                f.cursor = f.free = true
                f.x0 = f.x
                f.y0 = f.y
                kb.ink = 0
                kb.tick()
            } else if (f.kind === "globe") {
                kb.listRow = kb.codes.indexOf(kb.code)
                kb.listFrom = f.y
                kb.listed = true
                kb.tick()
            }
        }
    }
    Timer {                                     // Backspace repeats, faster after a while
        id: again
        property int count
        onTriggered: {
            interval = ++count > 12 ? 40 : 90
            kb.erase()
        }
        repeat: true
    }
    // The space bar: a slide moves the cursor letter by letter; held first, also up and down
    function send(key, held, text) { im.sendKey(key, held || 0, text || "", Maliit.KeyClick) }      // a key as of a keyboard with real keys
    function arrow(key, times) { while (times-- > 0) send(key) }
    function steer(f) {
        if (!f.cursor) {
            if (Math.abs(f.x - f.x0) <= 10) return
            f.cursor = true
            hold.stop()
        }
        var trunc = function (v) { return v - v % 1 }      // towards nothing
        var nx = trunc((f.x - f.x0) / (f.free ? 6.5 : 9)), ny = f.free ? trunc((f.y - f.y0) / 30) : 0, wx = f.wx || 0, wy = f.wy || 0
        if (wy !== ny) arrow(wy > ny ? Qt.Key_Up : Qt.Key_Down, Math.abs(wy - ny))
        if (nx !== wx) {
            f.way = nx < wx ? Qt.Key_Left : Qt.Key_Right
            arrow(f.way, Math.abs(nx - wx))
        }
        f.wx = nx
        f.wy = ny
    }
    // A finger that slides away from Backspace to the left takes a word with every step, and gives them back on its way to the right
    function wipe(f) {
        var words = Math.floor((f.x0 - f.x - 10) / 26) + 1, at
        if (!f.wipes) {
            if (words < 1 || im.hasSelection || secret || seeking) return
            if (f.took && !again.count) commit(f.took)          // what the touch itself took comes back: the slide is about words
            f.took = ""
            if (!before) return
            f.wipes = true
            again.stop()
            f.all = before                      // our own copy: the app's comes later
            f.cuts = [before.length]
        }
        while (f.cuts.length - 1 < words && (at = f.cuts[f.cuts.length - 1]) > 0) {
            var left = Engine.wordLeft(f.all.substring(0, at))
            commit("", at - left)
            f.cuts.push(left)
            tick()
        }
        while (f.cuts.length > 1 && f.cuts.length - 1 > Math.max(0, words)) {
            at = f.cuts.pop()
            commit(f.all.substring(at, f.cuts[f.cuts.length - 1]))
            tick()
        }
        undo = null
        ask()
    }

    /* ---------- the picture ---------- */

    Loader { id: buzz; source: "Buzz.qml" }     // without the phone's vibration there is none
    Item {
        id: turned                              // the screen as the app holds it
        anchors.centerIn: parent
        width: kb.wide ? kb.height : kb.width
        height: kb.wide ? kb.width : kb.height
        rotation: kb.angle

        Rectangle {
            id: panel
            y: kb.shown ? parent.height - kb.high : parent.height
            width: parent.width
            height: kb.high
            visible: y < parent.height
            color: kb.back
            Behavior on y { NumberAnimation { id: rise; duration: 120; easing { type: Easing.OutCubic } } }

            MultiPointTouchArea {
                id: touches
                anchors.fill: parent
                function each(points, what) { for (var i = 0; i < points.length; ++i) what(points[i].pointId, points[i].x / kb.u, (points[i].y - kb.bar) / kb.u) }
                onPressed: each(touchPoints, kb.press)
                onUpdated: each(touchPoints, kb.move)
                onReleased: each(touchPoints, kb.release)
                onCanceled: kb.letGo()
                maximumTouchPoints: 5
            }
            Bar { width: parent.width; height: kb.bar; visible: !kb.pad && !kb.emoji; opacity: kb.ink }
            Item {
                id: keys
                y: kb.bar
                width: parent.width
                visible: !kb.emoji
                Repeater {
                    model: kb.board.keys
                    Item {
                        id: key
                        readonly property string kind: modelData.kind
                        readonly property bool pressed: kb.downs.indexOf(index) >= 0
                        readonly property bool lit: pressed && kind !== "char" || kind === "shift" && kb.shift > 0
                        readonly property bool go: kind === "enter" && !!im.actionKeyOverride && im.actionKeyOverride.highlighted
                        readonly property string label: kind === "enter" ? im.actionKeyOverride ? im.actionKeyOverride.label : ""
                            : kind === "char" ? kb.seen(kb.now(modelData)) : modelData.text
                        readonly property color on: lit ? kb.onDown : go ? kb.c.onAccent : kb.c.on
                        x: modelData.fx * kb.u
                        y: modelData.y * kb.u
                        width: modelData.fw * kb.u
                        height: modelData.h * kb.u
                        opacity: kind === "enter" && im.actionKeyOverride && !im.actionKeyOverride.enabled ? .4 : 1
                        Rectangle {
                            id: top
                            x: 3 * kb.u
                            y: 4 * kb.u
                            width: parent.width - 6 * kb.u
                            height: parent.height - 9 * kb.u
                            radius: 8 * kb.u
                            color: key.lit ? kb.down : key.go ? kb.c.accent : key.kind === "char" || key.kind === "space" ? kb.face : kb.plain
                            Rectangle { z: -1; y: kb.thin; radius: parent.radius; width: parent.width; color: kb.shade; height: parent.height }
                        }
                        Text {
                            anchors.centerIn: top
                            width: top.width - 4 * kb.u
                            horizontalAlignment: Qt.AlignHCenter
                            minimumPixelSize: 9 * kb.u
                            visible: key.label !== ""
                            fontSizeMode: Text.HorizontalFit
                            opacity: kb.ink
                            textFormat: Text.PlainText
                            color: key.on
                            font { family: kb.family; pixelSize: (key.kind !== "char" || key.label.length > 2 ? 16 : kb.pad ? 26 : Math.min(22, modelData.fw * .62)) * kb.u }
                            text: key.label
                        }
                        Icon {
                            anchors { centerIn: top; verticalCenterOffset: key.kind === "globe" ? -5 * kb.u : 0 }
                            visible: name !== "" && key.label === ""
                            opacity: kb.ink
                            width: (key.kind === "globe" ? 19 : 22) * kb.u
                            color: key.on
                            name: ({ back: "backspace", globe: "world", emoji: "mood-smile", enter: "corner-down-left",
                                     shift: "arrow-big-up" + ["", "-filled", "-line-filled"][kb.shift] })[key.kind] || ""
                        }
                        Text {                  // under the globe: which layout this is
                            anchors { horizontalCenter: top.horizontalCenter; bottom: top.bottom; bottomMargin: 3 * kb.u }
                            visible: key.kind === "globe"
                            opacity: kb.ink
                            font { family: kb.family; bold: true; pixelSize: 9 * kb.u }
                            color: key.on
                            text: kb.code.split("-")[0].toUpperCase()
                        }
                    }
                }
                Rectangle {                     // the letter above the finger; held, what else the key has
                    id: held
                    readonly property var key: kb.board.keys[kb.balloon] || null
                    readonly property bool open: kb.cells.length > 0
                    visible: !!key
                    x: !key ? 0 : Math.max(3 * kb.u, Math.min(keys.width - width - 3 * kb.u, open ? (key.fx + (key.fw - 38) / 2 - 3 - kb.cell0 * 38) * kb.u : (key.fx - 9) * kb.u))
                    y: key ? (key.y + 7 - 56) * kb.u : 0
                    width: (open ? kb.cells.length * 38 + 6 : key ? key.fw + 18 : 0) * kb.u
                    height: 56 * kb.u
                    radius: 11 * kb.u
                    color: kb.card
                    border { color: kb.shade; width: kb.thin }
                    Text {
                        visible: !held.open
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        font { family: kb.family; pixelSize: 32 * kb.u }
                        color: kb.onCard
                        text: held.key ? kb.seen(kb.now(held.key)) : ""
                    }
                    Rectangle { visible: held.open; x: (3 + kb.cell * 38) * kb.u; y: 3 * kb.u; width: 38 * kb.u; height: parent.height - 2 * y; radius: 8 * kb.u; color: kb.c.accent }
                    Repeater {
                        model: kb.cells
                        Text {
                            width: 38 * kb.u
                            height: held.height
                            verticalAlignment: Qt.AlignVCenter
                            color: index === kb.cell ? kb.c.onAccent : kb.onCard
                            horizontalAlignment: Qt.AlignHCenter
                            x: (3 + index * 38) * kb.u
                            font { family: kb.family; pixelSize: 22 * kb.u }
                            textFormat: Text.PlainText
                            text: kb.seen(modelData)
                        }
                    }
                }
            }
            Loader {
                anchors.fill: parent
                active: kb.emoji
                source: "EmojiPanel.qml"
            }
            Rectangle {                         // the layouts, above the held globe
                id: list
                readonly property var key: kb.board.keys.filter(function (k) { return k.kind === "globe" })[0] || null
                readonly property real row: Math.min(48 * kb.u, key ? (kb.bar + key.y * kb.u - 6 * kb.u) / kb.codes.length : 0)
                function rowAt(x, y) { var n = Math.floor((y - list.y - 3 * kb.u) / row); return x > list.x && x < list.x + width && n >= 0 && n < kb.codes.length ? n : -1 }
                function pick(n) {
                    kb.listed = false
                    if (n >= 0) kb.use(kb.codes[n])
                }
                visible: kb.listed && !!key
                x: key ? Math.max(3 * kb.u, Math.min(key.x * kb.u, parent.width - width - 3 * kb.u)) : 0
                y: key ? kb.bar + key.y * kb.u - height : 0
                width: 210 * kb.u
                height: kb.codes.length * row + 6 * kb.u
                radius: 15 * kb.u
                color: kb.card
                border { width: kb.thin; color: kb.shade }
                MouseArea {                     // it stayed open: a tap picks, or closes it
                    parent: panel
                    anchors.fill: parent
                    z: 5
                    enabled: list.visible && kb.last < 0
                    onClicked: list.pick(list.rowAt(mouse.x, mouse.y))
                }
                Column {
                    x: 3 * kb.u
                    y: 3 * kb.u
                    Repeater {
                        model: kb.codes
                        Rectangle {
                            readonly property color on: index === kb.listRow ? kb.c.onAccent : kb.onCard
                            width: list.width - 6 * kb.u
                            height: list.row
                            radius: 11 * kb.u
                            color: index === kb.listRow ? kb.c.accent : "transparent"
                            Text {              // what the layout calls itself: at the left also when it is written from the right
                                x: 11 * kb.u
                                width: tag.x - x
                                height: parent.height
                                verticalAlignment: Qt.AlignVCenter
                                horizontalAlignment: Qt.AlignLeft
                                font: tag.font
                                elide: Text.ElideRight
                                color: parent.on
                                text: Layouts.all[modelData].name
                            }
                            Text {
                                id: tag
                                x: parent.width - width - 11 * kb.u
                                height: parent.height
                                verticalAlignment: Qt.AlignVCenter
                                font { family: kb.family; pixelSize: Math.min(16 * kb.u, list.row * .6) }
                                color: parent.on
                                text: modelData.toUpperCase()
                            }
                        }
                    }
                }
            }
        }
    }
    // which of the cells is the held key's own letter: the row stands so that it is above the key
    readonly property int cell0: { var f = fingers[last]; return cells.length && f ? Math.max(0, cells.indexOf(f.text)) : 0 }
}
