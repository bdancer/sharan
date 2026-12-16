import QtQuick 2.6
import QtQml 2.2
import org.nemomobile.lipstick 0.1
import Nemo.Configuration 1.0
import Nemo.DBus 2.0
import QtFeedback 5.0
import "layout.js" as Layout
import "browsers.js" as Web

// The home screen: pages of apps, dock, folders, search, and the open-apps cards.
Item {
    id: home

    readonly property real u: width / 387
    readonly property var appModel: Lipstick.compositor.apps
    readonly property bool seen: Lipstick.compositor.homeShown && Lipstick.compositor.visible
    property var apps: ({})
    property var originals: ({})            // new app -> the phone's own one it stands in for
    property var keys: []
    property bool started
    property var layout: ({ pages: [[]], dock: [], folders: {}, known: [] })
    property int dockCount
    property int pageCount: 1
    property bool editing
    property string openFolder
    property bool searching
    readonly property string typed: query.text
    property alias cardsOpen: cards.open
    readonly property alias cardMiddle: cards.middle
    readonly property alias camera: camera
    readonly property alias weather: weather
    readonly property bool weatherOpen: !!panel.item && panel.item.open
    property string dragKey
    property string target
    property string menuKey
    property bool theming
    readonly property bool low: iconsAt.value !== "top"
    readonly property int page: pager.currentIndex

    Dress {}
    Camera { id: camera; apps: home.apps }
    Weather { id: weather; onHome: home.seen && (choice.home || home.weatherOpen) }
    width: phone.width; height: phone.height
    Component.onCompleted: Lipstick.compositor.home = home
    DBusAdaptor { service: "org.phonehome.shell"; path: "/"; iface: "org.phonehome.shell"; function alive() { return true } }
    readonly property var wallClock: Lipstick.compositor.clock
    ConfigurationValue { id: iconsAt; key: "/apps/phone-home/icons"; defaultValue: "bottom" }
    ConfigurationValue { id: saved; key: "/apps/phone-home/layout"; defaultValue: "" }

    /* ---------- apps and layout ---------- */

    Timer { id: refresh; interval: 50; running: true; onTriggered: home.readApps() }
    Connections {
        target: home.appModel || null
        ignoreUnknownSignals: true
        onItemAdded: refresh.restart()
        onItemRemoved: refresh.restart()
        onItemCountChanged: refresh.restart()
    }
    onAppModelChanged: refresh.restart()

    // Our own apps are called "Sharan Browser" where all apps of the phone are listed, and "Browser" here: X-Sharan-Name
    function nameOf(app) { return app ? app.readValue("X-Sharan-Name") || app.title : "" }
    function isOriginal(key) { for (var k in originals) if (originals[k] === key) return true; return false }
    function readApps() {
        if (!appModel || !appModel.itemCount) return
        var found = {}, list = []
        for (var i = 0; i < appModel.itemCount; i++) {
            var app = appModel.get(i)
            if (app && app.filePath && app.shouldDisplay && app.entryType !== "Link"
                    && !/\/sailfish-tutorial\.desktop$/.test(app.filePath)) {       // it teaches the gestures of another home screen
                found[app.filePath] = app; list.push(app.filePath)
            }
        }
        if (!list.length) return
        // one of ours whose file got another name: it keeps its place, and the file of the old name is not shown beside it
        var renamed = {}
        list.forEach(function (k) { var from = found[k].readValue("X-Sharan-Renamed-From"); if (from) renamed[k] = k.replace(/[^\/]*$/, "") + from })
        for (var to in renamed) { delete found[renamed[to]]; list = list.filter(function (k) { return k !== renamed[to] }) }
        apps = found
        originals = instead(list)
        keys = list.slice().sort(function (a, b) { return nameOf(found[a]).localeCompare(nameOf(found[b])) })
        var old = null
        try { old = Layout.rename(JSON.parse(saved.value), renamed) } catch (e) {}
        layout = Layout.fit(old, list, old ? "" : browser(list), !started, originals)
        started = true
        place()
        save()
    }
    function browser(list) {
        var r = new XMLHttpRequest, chosen = ""
        r.open("GET", "file://" + phone.data + "/applications/mimeapps.list", false)
        try { r.send(); chosen = Web.value(r.responseText, "Default Applications", Web.KINDS[1]).split(";")[0] } catch (e) {}
        var all = list.filter(function (k) { return Web.isBrowser(k.split("/").pop(), apps[k].readValue("MimeType")) })
        return all.filter(function (k) { return k.split("/").pop() === chosen })[0] || all[0] || ""
    }
    // Which of the phone's own apps a newer one stands in for: ours say it themselves, and the first browser that was added
    function standIn(old) { for (var k in originals) if (originals[k] === old) return k; return old }
    function instead(list) {
        var r = {}, has = function (name) { return list.filter(function (k) { return k.split("/").pop() === name })[0] }
        list.forEach(function (k) { var old = has(apps[k].readValue("X-Sharan-Replaces")); if (old) r[k] = old })
        var web = list.filter(function (k) { return k !== has("sailfish-browser.desktop") && Web.isBrowser(k.split("/").pop(), apps[k].readValue("MimeType")) })[0]
        if (web && has("sailfish-browser.desktop")) r[web] = has("sailfish-browser.desktop")
        return r
    }
    function save() { var s = JSON.stringify(layout); if (s !== saved.value) saved.value = s }

    // Pushes the layout to the icons on screen, keeping the ones that are still there so they can glide.
    function place() {
        var want = {}
        layout.pages.forEach(function (p, pi) { p.forEach(function (k, i) { want[k] = { page: pi, slot: i } }) })
        layout.dock.forEach(function (k, i) { want[k] = { page: -1, slot: i } })
        for (var i = icons.count - 1; i >= 0; i--) if (!want[icons.get(i).key]) icons.remove(i)
        for (i = 0; i < icons.count; i++) {
            var e = icons.get(i), w = want[e.key]
            if (e.page !== w.page) icons.setProperty(i, "page", w.page)
            if (e.slot !== w.slot) icons.setProperty(i, "slot", w.slot)
            delete want[e.key]
        }
        for (var k in want) icons.append({ key: k, page: want[k].page, slot: want[k].slot })
        dockCount = layout.dock.length
        pageCount = layout.pages.length
        layoutChanged()
        if (openFolder && !layout.folders[openFolder]) openFolder = ""
    }
    ListModel { id: icons }

    function takeOff(key) { closeMenu(); Layout.pluck(layout, key); Layout.tidy(layout); place(); save() }
    function putOn(key) { closeMenu(); Layout.add(layout, key); place(); save(); toast.show("Added to Home") }

    /* ---------- starting apps, going home ---------- */

    function launch(app, from) {
        if (!app || splash.app) return
        closeMenu()
        if (app.isUpdating) { app.launchApplication(); return }
        var p = from.mapToItem(home, 0, 0)
        splash.start(app, p.x, p.y, from.width)
        if (!camera.open(app)) Lipstick.compositor.windows.launch(app)
    }
    // Swiping up from the bottom of the home screen: one step back towards the first page, from there to the open apps.
    function goHome() {
        splash.stop()
        if (menuKey) closeMenu()
        else if (weatherOpen) panel.item.hide()
        else if (theming) theming = false
        else if (cards.open) cards.open = false
        else if (openFolder) openFolder = ""
        else if (searching) searching = false
        else if (editing) stopEditing()
        else if (pager.currentIndex) pager.currentIndex = 0
        else showCards()
    }
    function showWeather(settings) { theming = false; if (panel.item) panel.item.show(settings) }
    function hideWeather(now) { if (panel.item) panel.item.hide(now) }
    // from an app: how large its window is under the finger, and where its middle is. Says how far that is above its card.
    function showCards(scale, at) {
        splash.stop(); hideWeather(); closeMenu(); stopEditing(); openFolder = ""; searching = false; theming = false
        if (!cards.any) { toast.show("No Open Apps"); return }
        cards.from(scale || 0, scale ? cards.middle - at : 0)
        cards.open = true
    }
    function reset() { splash.stop(); hideWeather(true); closeMenu(); stopEditing(); openFolder = ""; searching = false; theming = false; cards.open = false }
    onSeenChanged: if (!seen) leave.restart(); else leave.stop()
    Timer { id: leave; interval: 300; onTriggered: home.reset() }

    /* ---------- arranging ---------- */

    property string pendingTarget
    property int wantSlot: -1

    function stopEditing() { if (!editing) return; if (dragKey) drop(); editing = false; Layout.tidy(layout); place(); save() }
    function startDrag(key, x, y) { dragKey = key; drag(x, y) }
    function forget() { settle.stop(); wantSlot = -1; fold.stop(); target = ""; pendingTarget = "" }

    function drag(x, y) {
        ghost.x = x - ghost.width / 2; ghost.y = y - ghost.height / 2
        if (x < 16 * u || x > width - 16 * u) {
            forget()
            if (!flip.running) { flip.by = x < 16 * u ? -1 : 1; flip.start() }
            return
        }
        flip.stop()
        if (y > dockY - look.s8) {
            forget()
            var n = dockCount + (layout.dock.indexOf(dragKey) >= 0 ? 0 : 1)
            var at = Math.max(0, Math.min(n - 1, Math.floor((x - look.s12 - dockX(0, n)) / colStep)))
            if (layout.dock[at] !== dragKey) { Layout.moveToDock(layout, dragKey, at); place() }
            return
        }
        if (page >= pageCount) return
        var list = layout.pages[page]
        var slot = Layout.slotAt(Math.floor((x - cellX(0, 0)) / colStep), Math.floor((y - firstRow + look.s8) / rowH), list.length, low), other = list[slot]
        if (other && other !== dragKey && !layout.folders[dragKey]
                && Math.abs(x - cellX(slot, 0) - 43 * u) < 22 * u && Math.abs(y - cellY(slot, page) - 31 * u) < 22 * u) {
            if (pendingTarget !== other) { forget(); pendingTarget = other; fold.start() }
            return
        }
        var to = Math.min(slot, list.filter(function (k) { return k !== dragKey }).length)
        if (list.indexOf(dragKey) === to) forget()
        else if (wantSlot !== to) { forget(); wantSlot = to; settle.start() }
    }
    // A short wait before icons make room, so one can be reached to make a folder.
    Timer { id: settle; interval: 160; onTriggered: home.makeRoom() }
    Timer { id: fold; interval: 260; onTriggered: home.target = home.pendingTarget }
    Timer {
        id: flip
        property int by
        interval: 520
        onTriggered: {
            var n = pager.currentIndex + by, pages = home.layout.pages
            if (n === pages.length && pages[n - 1].some(function (k) { return k !== home.dragKey })) pages.push([])
            if (n < 0 || n >= pages.length) return
            Layout.moveToPage(home.layout, home.dragKey, n, pages[n].length)
            home.place()
            pager.currentIndex = n
        }
    }
    function makeRoom() {
        if (wantSlot >= 0 && dragKey) { Layout.moveToPage(layout, dragKey, page, wantSlot); Layout.tidy(layout, true); place() }
        wantSlot = -1
    }
    function drop() {
        flip.stop()
        var made = "", on = target, dropped = dragKey
        if (on) {
            var kinds = function (k) { return Layout.kinds(k, apps[k] ? apps[k].readValue("Categories") : "") }
            var before = layout.folders[on]
            Layout.stack(layout, dropped, on, before ? "" : Layout.folderName(layout, kinds(dropped), kinds(on)))
            if (!before) for (var k in layout.folders) if (layout.folders[k].apps[0] === on && layout.folders[k].apps[1] === dropped) made = k
        } else makeRoom()
        forget(); dragKey = ""
        Layout.tidy(layout); place(); save()
        if (made) { openFolder = made; folderName.forceActiveFocus() }        // its name is selected, for another one
    }

    // From the bottom: 12, the dock with 16 around its icons, the Search button, six rows of icons. The dock's icons stand
    // under the columns. An icon's picture is 62 wide and begins 12 inside its item, see AppIcon.
    readonly property real tile: look.tile
    readonly property real colStep: (width - 2 * (look.s12 + look.s16) - tile) / 3
    readonly property real dockH: tile + 2 * look.s16
    readonly property real dockY: height - look.s12 - dockH
    readonly property real pillY: dockY - look.s48
    readonly property real firstRow: Math.max(look.s32, look.underNotch)     // below the status bar, which is beside the notch
    readonly property real rowH: (pillY - firstRow) / 6
    function cellX(i, p) { return look.s12 + look.s16 - look.cellGap + (i % 4) * colStep + p * width }
    function cellY(i, p) { return firstRow + (Layout.emptyRows(layout.pages[p] ? layout.pages[p].length : 0, low) + Math.floor(i / 4)) * rowH }
    function dockX(i, n) { return (width - 2 * look.s12 - (n - 1) * colStep - tile) / 2 - look.cellGap + i * colStep }

    /* ---------- the screen ---------- */

    Rectangle {                             // dims the wallpaper under folders, search and cards
        anchors.fill: parent
        color: look.black
        opacity: desk.covered ? .5 : 0
        Behavior on opacity { NumberAnimation { duration: look.calm } }
    }

    Item {
        id: desk
        readonly property bool covered: home.openFolder !== "" || home.searching || cards.open || Lipstick.compositor.shade.shown

        anchors.fill: parent
        scale: covered ? .94 : 1
        opacity: covered ? 0 : 1
        enabled: !covered
        Behavior on scale { NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
        Behavior on opacity { NumberAnimation { duration: look.calm } }

        ListView {
            id: pager
            anchors { fill: parent; bottomMargin: home.height - home.dockY }
            orientation: ListView.Horizontal
            model: home.pageCount + 1
            highlightRangeMode: ListView.StrictlyEnforceRange   // the page in the middle is the current one
            highlightMoveDuration: look.calm
            snapMode: ListView.SnapOneItem
            flickDeceleration: look.turning
            boundsBehavior: Flickable.DragOverBounds
            interactive: !home.dragKey
            cacheBuffer: width * 20
            delegate: MouseArea {       // empty places: tap to finish arranging. A hold does nothing (a phone on a stand); arranging begins on an icon
                width: pager.width
                height: pager.height
                onPressAndHold: {}
                onClicked: home.stopEditing()

                Loader {
                    active: index === home.pageCount
                    anchors { fill: parent; topMargin: home.firstRow; leftMargin: look.gutter; rightMargin: look.gutter; bottomMargin: look.s48 }
                    sourceComponent: Item {
                        Label { id: allApps; text: "All Apps"; font.pixelSize: look.heading; style: Text.Raised; styleColor: look.shadow }
                        Rectangle {
                            anchors { fill: parent; topMargin: allApps.height + look.s8 }
                            color: look.c.sheet
                            radius: look.r16
                            AppList { anchors.fill: parent; keys: home.keys }
                        }
                    }
                }
            }
        }

        MouseArea {                         // Search, or the page dots
            anchors.horizontalCenter: parent.horizontalCenter
            y: home.pillY
            width: pill.width + look.s16
            height: look.s48
            onClicked: home.editing ? home.stopEditing() : home.searching = true
            // the weather's panel may end in the middle of it, and a few words lie on it
            opacity: home.weatherOpen || toast.visible || Lipstick.compositor.saying ? 0 : 1
            Behavior on opacity { NumberAnimation { duration: look.quick } }
            Rectangle {
                id: pill
                readonly property bool dots: home.editing || home.page > 0 || pager.moving
                anchors.centerIn: parent
                width: (dots ? dots_.width : word.width) + 2 * look.s16; height: look.s32; radius: height / 2
                color: look.c.panel
                Label { id: word; visible: !pill.dots; anchors.centerIn: parent; text: "Search"; color: look.c.on }
                Row {
                    id: dots_
                    visible: pill.dots
                    anchors.centerIn: parent
                    spacing: look.s8
                    Repeater {
                        model: home.pageCount + 1
                        Rectangle { width: look.s8; height: width; radius: width / 2; color: look.c.on; opacity: index === home.page ? 1 : .4 }
                    }
                }
            }
        }

        Rectangle {
            x: look.s12; y: home.dockY
            width: parent.width - 2 * x; height: home.dockH; radius: look.s16 + look.curve(look.tile)      // parallel to the corners of its icons
            color: look.c.panel
            Shadow { form: "dock" }
            Item { id: dockItems; anchors.fill: parent }
        }

        Instantiator {                      // no Repeater: that one wants its items side by side, and these stand in the dock and on the pages
            model: icons
            AppIcon {
                key: model.key
                parent: model.page < 0 ? dockItems : pager.contentItem
                z: 2
                x: model.page < 0 ? home.dockX(model.slot, home.dockCount) : home.cellX(model.slot, model.page)
                y: model.page < 0 ? look.s16 : home.cellY(model.slot, model.page)
            }
        }

        Glance { parent: pager.contentItem }

        Repeater {
            model: home.editing ? ["Themes", "Done"] : []
            MouseArea {
                x: index ? parent.width - width - look.gutter : look.gutter
                y: home.pillY
                width: word2.width + 2 * look.s16; height: look.s48
                onClicked: { home.theming = !index; home.stopEditing() }
                Rectangle {
                    anchors.centerIn: parent
                    width: parent.width; height: look.s32; radius: height / 2
                    color: look.c.menu
                    Label { id: word2; anchors.centerIn: parent; text: modelData; color: look.c.onMenu }
                }
            }
        }
    }

    /* ---------- folder ---------- */

    MouseArea {
        id: folderSheet
        property var content: null          // keeps the last folder on screen while it fades out
        Connections {
            target: home
            onOpenFolderChanged: if (home.openFolder) folderSheet.content = home.layout.folders[home.openFolder]
            onLayoutChanged: if (home.openFolder) { folderSheet.content = null; folderSheet.content = home.layout.folders[home.openFolder] || null }
        }
        anchors.fill: parent
        visible: opacity > 0
        opacity: home.openFolder ? 1 : 0
        enabled: home.openFolder !== ""
        Behavior on opacity { NumberAnimation { duration: look.calm } }
        onClicked: if (folderName.activeFocus) folderName.focus = false; else home.openFolder = ""

        TextInput {
            id: folderName
            anchors { horizontalCenter: parent.horizontalCenter; bottom: box.top; bottomMargin: look.s16 }
            width: box.width
            horizontalAlignment: Text.AlignHCenter
            color: look.light
            selectionColor: look.hue.blue
            font { family: look.semibold; pixelSize: look.heading }
            maximumLength: 30
            onActiveFocusChanged: {
                if (activeFocus) { selectAll(); return }
                var f = home.layout.folders[home.openFolder], name = text.trim()
                if (f && name && f.name !== name) { f.name = name; home.place(); home.save() }
            }
            onAccepted: focus = false
            Binding { target: folderName; property: "text"; value: folderSheet.content ? folderSheet.content.name : ""; when: !folderName.activeFocus }
        }
        Rectangle {
            id: box
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: Math.min(home.height - home.dockY, parent.height - box.height - folderName.height - look.s48) }
            width: 2 * home.colStep + home.tile + 2 * look.s24; radius: look.r24
            readonly property int rows: Math.max(1, Math.min(3, Math.ceil((folderSheet.content ? folderSheet.content.apps.length : 0) / 3)))
            height: rows * look.cellHeight + (rows - 1) * look.s12 + 2 * look.s24
            color: look.c.panel
            scale: home.openFolder ? 1 : .7
            Behavior on scale { NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
            Flickable {
                anchors.fill: parent
                clip: true
                contentHeight: grid.height + 2 * look.s24
                boundsBehavior: Flickable.StopAtBounds
                Grid {
                    id: grid
                    x: look.s24 - look.cellGap; y: look.s24
                    columns: 3; columnSpacing: home.colStep - look.cell; rowSpacing: look.s12
                    Repeater {
                        model: folderSheet.content ? folderSheet.content.apps : []
                        AppIcon { key: modelData; fixed: true }
                    }
                }
            }
        }
    }

    /* ---------- search ---------- */

    MouseArea {
        id: searchSheet
        anchors.fill: parent
        visible: opacity > 0
        opacity: home.searching ? 1 : 0
        enabled: home.searching
        Behavior on opacity { NumberAnimation { duration: look.quick } }
        onClicked: home.searching = false
        onEnabledChanged: if (enabled) { query.text = ""; query.forceActiveFocus() } else query.focus = false

        Rectangle {
            id: field
            x: look.gutter; y: parent.height - height - look.s24 - Lipstick.compositor.keyboard
            Behavior on y { NumberAnimation { duration: look.quick } }
            width: parent.width - 2 * x; height: look.s48; radius: look.r12
            color: look.c.sheet
            TextInput {
                id: query
                anchors { fill: parent; leftMargin: look.gutter - (text ? 0 : look.s4); rightMargin: look.gutter }      // the cursor stands 4 before "Search"
                verticalAlignment: Text.AlignVCenter
                color: look.c.on
                clip: true
                font { family: look.medium; pixelSize: look.body }
                inputMethodHints: Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                onAccepted: if (results.keys.length) home.launch(home.apps[results.keys[0]], field)
            }
            Label { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; visible: !query.text; text: "Search"; color: look.c.sub; font { family: look.medium; pixelSize: look.body } }
        }
        Rectangle {
            x: field.x; y: field.y - height - look.s12
            width: field.width
            height: Math.min(results.fullHeight, 8 * results.rowH, field.y - firstRow - look.s24)
            radius: look.r16
            color: look.c.sheet
            AppList {
                id: results
                anchors.fill: parent
                verticalLayoutDirection: ListView.BottomToTop      // the best match next to the field
                keys: {
                    var q = query.text.trim().toLowerCase()
                    function at(k) { return home.nameOf(home.apps[k]).toLowerCase().indexOf(q) }
                    return home.keys.filter(function (k) { return at(k) === 0 }).concat(home.keys.filter(function (k) { return at(k) > 0 }))
                }
            }
        }
        Label { visible: !results.count; y: field.y - height - look.s24; anchors.horizontalCenter: parent.horizontalCenter; text: "Nothing Found" }
    }

    Cards { id: cards; anchors.fill: parent }

    /* ---------- themes ---------- */

    MouseArea { anchors.fill: parent; visible: home.theming; z: 3; onClicked: home.theming = false }
    MouseArea {
        z: 4
        width: parent.width
        height: choices.height + 2 * look.s24
        y: home.theming ? parent.height - height : parent.height
        visible: y < parent.height
        Behavior on y { NumberAnimation { duration: look.calm; easing.type: Easing.OutCubic } }
        Rectangle { anchors { fill: parent; bottomMargin: -radius } radius: look.r24; color: look.c.page || look.c.sheet }
        Column {
            id: choices
            x: look.gutter; y: look.s24
            spacing: look.s24
            Looks {}
            Item {
                width: parent.width; height: look.s48
                Label { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; text: "Icon Position"; color: look.c.on; font.pixelSize: look.body }
                Row {
                    anchors.right: parent.right
                    spacing: look.s8
                    Repeater {
                        model: ["top", "bottom"]
                        MouseArea {
                            readonly property bool chosen: home.low === (index === 1)
                            width: 2 * look.s48; height: look.s48
                            onClicked: iconsAt.value = modelData
                            Rectangle { anchors.fill: parent; radius: height / 2; color: parent.chosen ? look.c.accent : look.c.chip }
                            Label { anchors.centerIn: parent; text: ["Top", "Bottom"][index]; color: parent.chosen ? look.c.onAccent : look.c.on }
                        }
                    }
                }
            }
            Item {                          // the way back when it is not shown on the home screen
                width: parent.width; height: look.s48
                Label { x: look.gutter; anchors.verticalCenter: parent.verticalCenter; text: "Weather"; color: look.c.on; font.pixelSize: look.body }
                MouseArea {
                    anchors.right: parent.right
                    width: 2 * look.s48; height: look.s48
                    onClicked: home.showWeather(true)
                    Rectangle { anchors.fill: parent; radius: height / 2; color: look.c.chip }
                    Label { anchors.centerIn: parent; text: "Settings"; color: look.c.on }
                }
            }
        }
    }

    Loader { source: "CallBar.qml"; x: look.gutter; y: look.underNotch; width: parent.width - 2 * x; visible: !!item && !home.theming }

    Loader { id: panel; anchors.fill: parent; z: 5; asynchronous: true; sourceComponent: Forecast { mayChange: true } }

    /* ---------- hold menu ---------- */

    function showMenu(key, from) {
        var p = from.mapToItem(home, 0, 0), onHome = Layout.has(layout, key) || !!layout.folders[key], list = []
        if (onHome) list.push({ t: "Edit Home Screen", run: function () { closeMenu(); openFolder = ""; searching = false; if (page >= pageCount) pager.currentIndex = 0; editing = true } })
        if (!layout.folders[key]) {
            list.push(onHome ? { t: "Remove from Home", run: function () { takeOff(key) } } : { t: "Add to Home", run: function () { putOn(key) } })
            if (!/\bsharan-settings\.desktop$/.test(key)) phone.askRemovable(key)      // comes with this home screen
        }
        menu.entries = list
        menu.x = Math.max(look.s12, Math.min(width - menu.width - look.s12, p.x - look.s16))
        var below = p.y + Math.min(from.height, look.cellHeight) + look.s8
        menu.y = below + menu.height > height - look.s16 ? p.y - menu.height - look.s8 : below
        menuKey = key
        buzz.play()
    }
    function closeMenu() { menuKey = "" }
    Connections {                           // the answer comes when the menu is open already
        target: phone
        onKnown: if (removable && desktopFile === home.menuKey && home.apps[desktopFile]) menu.entries = menu.entries.concat([{ t: "Uninstall", bad: true, run: function (row) {
            if (!row.sure) { row.sure = true; return }
            home.closeMenu()
            var name = home.nameOf(home.apps[desktopFile])
            toast.show("Uninstalling " + name)
            installer.call("removePackageByDesktopFile", desktopFile, function () {}, function () { toast.show("Could Not Uninstall " + name) })
        } }])
    }

    ThemeEffect { id: buzz; effect: ThemeEffect.PressStrong }
    DBusInterface {
        id: installer
        service: "org.sailfishos.installationhandler"
        path: "/org/sailfishos/installationhandler"
        iface: "org.sailfishos.installationhandler"
    }

    MouseArea { anchors.fill: parent; visible: home.menuKey !== ""; z: 3; onClicked: home.closeMenu() }
    Rectangle {
        id: menu
        property var entries: []
        z: 4
        width: look.menu; height: entries.length * look.s48; radius: look.r16
        color: look.c.menu
        visible: opacity > 0
        opacity: home.menuKey ? 1 : 0
        scale: home.menuKey ? 1 : .85
        Behavior on opacity { NumberAnimation { duration: look.quick } }
        Behavior on scale { NumberAnimation { duration: look.quick; easing.type: Easing.OutCubic } }
        Column {
            Repeater {
                model: menu.entries
                MouseArea {
                    id: entry
                    property bool sure
                    width: menu.width; height: look.s48
                    enabled: home.menuKey !== ""
                    onClicked: menu.entries[index].run(entry)      // modelData is a copy, and functions are lost in it
                    Press { first: index === 0; last: index === menu.entries.length - 1; radius: menu.radius; color: look.c.menuLine; visible: entry.pressed }
                    Rectangle { visible: index > 0; width: parent.width; height: 1; color: look.c.menuLine }
                    Label {
                        x: look.s16
                        anchors.verticalCenter: parent.verticalCenter
                        text: entry.sure ? "Tap Again to Uninstall" : modelData.t
                        color: modelData.bad ? look.c.bad : look.c.onMenu
                        font { family: look.medium; pixelSize: look.body }
                    }
                }
            }
        }
    }

    Item {                                  // the icon under the finger
        id: ghost
        z: 6
        visible: home.dragKey !== ""
        width: look.tile + look.s8; height: width
        Tile { visible: !home.layout.folders[home.dragKey]; size: parent.width; app: home.apps[home.dragKey] || null }
        Rectangle { visible: !!home.layout.folders[home.dragKey]; anchors.fill: parent; radius: look.curve(width); color: look.c.panel }
    }

    /* ---------- an app opening from its icon ---------- */

    Rectangle {
        id: splash
        property var app: null
        property real grown
        property real fromX
        property real fromY
        property real fromW: 1
        function start(a, x, y, w) { app = a; fromX = x; fromY = y; fromW = w; grown = 0; grow.restart(); giveUp.restart(); slow.restart() }
        function stop() { grow.stop(); giveUp.stop(); slow.stop(); late = false; app = null; grown = 0 }
        z: 8
        visible: !!app
        x: fromX * (1 - grown)
        y: fromY * (1 - grown)
        width: fromW + (home.width - fromW) * grown
        height: fromW + (home.height - fromW) * grown
        radius: look.curve(look.tile) * (1 - grown) + look.corner * grown
        color: Qt.rgba(look.dark.r, look.dark.g, look.dark.b, Math.min(1, grown * 3))
        NumberAnimation { id: grow; target: splash; property: "grown"; to: 1; duration: look.slow; easing.type: Easing.OutCubic }
        // the app never showed up: back to home. Not while the phone asks whether the app may start.
        readonly property bool asked: !!Lipstick.compositor.question
        onAskedChanged: if (app) { late = false; if (asked) { giveUp.stop(); slow.stop() } else { giveUp.restart(); slow.restart() } }
        Timer { id: giveUp; interval: 12000; onTriggered: splash.stop() }
        property bool late
        Timer { id: slow; interval: 700; onTriggered: splash.late = true }
        Tile { anchors.centerIn: parent; size: splash.fromW + (2 * look.s32 + look.s12 - splash.fromW) * splash.grown; app: splash.app }
        Row {                               // it takes longer: something is going on
            id: waiting
            anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: look.tile }
            spacing: look.s8
            visible: splash.late
            Repeater {
                model: 3
                Rectangle {
                    width: look.s8; height: width; radius: width / 2; color: look.light; opacity: .25
                    SequentialAnimation on opacity {
                        running: waiting.visible; loops: Animation.Infinite
                        PauseAnimation { duration: index * look.quick }
                        NumberAnimation { to: 1; duration: look.calm }
                        NumberAnimation { to: .25; duration: look.calm }
                        PauseAnimation { duration: (3 - index) * look.quick }
                    }
                }
            }
        }
        MouseArea { anchors.fill: parent }
    }

    MouseArea {                             // swipe up from the bottom edge, on the home screen itself
        id: bottomEdge
        objectName: "edge"
        property real y0
        property real lastY
        property bool paused
        z: 9
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: look.gutter
        preventStealing: true
        onPressed: { y0 = lastY = mouse.y; paused = false }
        onPositionChanged: if (Math.abs(mouse.y - lastY) > 4 * u) { lastY = mouse.y; paused = false; rest.restart() }
        onReleased: { rest.stop(); if (y0 - mouse.y > 40 * u) { if (paused && y0 - mouse.y > 90 * u) home.showCards(); else home.goHome() } }
        Timer { id: rest; interval: 140; onTriggered: bottomEdge.paused = true }
    }

    Toast { id: toast; z: 10; anchors.horizontalCenter: parent.horizontalCenter; y: home.pillY + (look.s48 - height) / 2 }      // on the Search button: above it are the names of the icons
}
