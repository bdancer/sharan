import QtQuick 2.6
import org.nemomobile.lipstick 0.1

// Open apps as a row of cards, the last used one in the middle.
Item {
    id: cards

    property var switcher
    property bool open
    property real offset                    // how far the row is dragged to the right
    property var rank: []                   // the place of each app in the row, the last used one first
    property int front                      // the window that is in front
    readonly property int count: repeater.count
    readonly property bool any: !!switcher && switcher.items.count > 0      // also while they are not shown
    readonly property real cardW: width * .66
    readonly property real cardH: height * .66
    readonly property real step: cardW + look.s16

    // They come from where the finger is: out of the app that is swiped up, which shrinks into its card (main/PeekArea.qml in
    // patch.py moves the window along the same way), or from below on the home screen. A tapped card grows into its window.
    property real shown: open ? 1 : 0
    property real appScale                  // how large the swiped app is in that moment, and how far above its card its middle lies; 0: none
    property real appAbove
    property Item chosen
    property real grown
    readonly property real middle: (height + look.tileSmall + look.s8) / 2      // of each card
    Behavior on shown { NumberAnimation { duration: cards.open ? look.slow : look.quick; easing.type: Easing.OutCubic } }
    NumberAnimation { id: grow; target: cards; property: "grown"; from: 0; to: 1; duration: look.calm; easing.type: Easing.OutCubic }

    visible: shown > 0
    opacity: appScale ? 1 : Math.min(1, shown * 2.5)
    enabled: open && !chosen
    transform: Scale { origin.x: cards.width / 2; origin.y: cards.height; xScale: cards.appScale ? 1 : .6 + .4 * cards.shown; yScale: xScale }
    onOpenChanged: {
        if (open) { grow.stop(); grown = 0; chosen = null; offset = 0; sort() }
        else appScale = 0
    }
    function from(scale, above) { appScale = scale / .66; appAbove = above; if (scale) copy() }
    function copy() { for (var i = 0; i < repeater.count; i++) if (front && repeater.itemAt(i).windowId === front) repeater.itemAt(i).copy() }
    onCountChanged: if (!count) close.start(); else if (offset > (count - 1) * step) glide((count - 1) * step)

    function glide(to) { slide.to = Math.max(0, Math.min((count - 1) * step, to)); slide.restart() }

    function sort() {
        var r = [], mru = switcher.mru
        for (var i = 0; i < mru.count; i++) r[mru.mapRowToSource(i)] = i
        rank = r
    }
    Connections { target: cards.switcher ? cards.switcher.mru : null; onCountChanged: cards.sort() }

    // An app that isn't in front gives its picture back at once, so it is copied in the moment another window comes to the front.
    Connections {
        target: Lipstick.compositor
        onTopmostWindowIdChanged: {
            cards.copy()
            cards.front = Lipstick.compositor.topmostWindowId
        }
    }
    // Copies are only made of what is in a visible place. This one is always visible, and draws nothing.
    Item { id: darkroom; parent: Lipstick.compositor.contentItem; opacity: 0 }

    Timer { id: close; interval: 220; onTriggered: if (!cards.count) cards.open = false }
    NumberAnimation { id: slide; target: cards; property: "offset"; duration: look.calm; easing.type: Easing.OutCubic }

    MouseArea {
        id: area
        property real x0
        property real y0
        property real from
        property real last
        property real lastT
        property real speed
        property string way
        property Item card

        anchors.fill: parent
        onPressed: {
            slide.stop(); x0 = last = mouse.x; y0 = mouse.y; from = cards.offset; way = ""; speed = 0; lastT = Date.now()
            card = null
            for (var i = 0; i < repeater.count; i++) {
                var c = repeater.itemAt(i), p = mapToItem(c, mouse.x, mouse.y)
                if (p.x >= 0 && p.x < c.width && p.y >= 0 && p.y < c.height) card = c
            }
        }
        onPositionChanged: {
            var dx = mouse.x - x0, dy = mouse.y - y0, now = Date.now()
            if (!way && Math.abs(dx) + Math.abs(dy) > 8 * u) {
                way = Math.abs(dx) > Math.abs(dy) ? "x" : card ? "y" : "-"
                last = way === "y" ? mouse.y : mouse.x
            }
            if (way === "x") cards.offset = Math.max(-50 * u, Math.min((cards.count - 1) * cards.step + 50 * u, from + dx))
            if (way === "y") card.lift = Math.min(20 * u, dy)
            var at = way === "y" ? mouse.y : mouse.x
            if (now > lastT) { speed = (at - last) / (now - lastT); last = at; lastT = now }
        }
        onReleased: {
            if (way === "x") cards.glide(Math.round((cards.offset + speed * 160) / cards.step) * cards.step)
            else if (way === "y") card.lift < -130 * u || speed < -.8 * u ? card.dismiss() : card.settle()
            else if (!way) card ? card.activate() : cards.open = false
        }
        onCanceled: { if (card) card.settle(); cards.glide(Math.round(cards.offset / cards.step) * cards.step) }
    }

    Repeater {
        id: repeater
        model: cards.switcher ? cards.switcher.model : null
        delegate: Item {
            id: card
            readonly property Item item: cards.switcher.items.count > index ? cards.switcher.items.itemAt(index) : null
            readonly property var app: item ? item.launcherItem : null
            readonly property var window: windowId ? Lipstick.compositor.windowForId(windowId) : null
            readonly property int windowId: item ? item.windowId : 0
            readonly property bool pictured: picture.hasPixmap
            property real lift

            readonly property int place: cards.rank[index] || 0
            readonly property bool swiped: cards.appScale > 0 && !place
            readonly property real still: cards.appScale ? 1 - cards.shown : 0
            visible: cards.rank[index] !== undefined
            z: cards.chosen === card ? 1 : 0
            opacity: cards.chosen && cards.chosen !== card ? 1 - cards.grown : swiped ? 1 : 1 - still
            scale: swiped ? 1 + (cards.appScale - 1) * still : cards.chosen === card ? 1 + (1 / .66 - 1) * cards.grown : 1
            transform: Translate {
                x: card.swiped ? 0 : -card.still * cards.step / 2
                y: card.swiped ? -card.still * cards.appAbove : cards.chosen === card ? cards.grown * (cards.height / 2 - cards.middle - card.lift) : 0
            }
            x: (cards.width - width) / 2 - place * cards.step + cards.offset
            y: cards.middle - height / 2 + lift
            width: cards.cardW
            height: cards.cardH

            function copy() { picture.windowId = 0; picture.windowId = windowId; drop.restart() }
            function activate() { cards.appScale = 0; cards.chosen = card; grow.start(); item.clicked() }
            function settle() { back.to = 0; back.restart() }
            function dismiss() { back.to = -y - height; back.restart(); gone.start() }

            NumberAnimation { id: back; target: card; property: "lift"; duration: look.calm; easing.type: Easing.OutCubic }
            Timer { id: gone; interval: 200; onTriggered: if (card.item) card.item.close() }

            // Not longer than it takes: liblipstick crashes when a window is gone before such a picture hears of its new size
            Timer { id: drop; interval: 500; onTriggered: picture.windowId = 0 }

            Shadow { opacity: look.drop * (card.swiped ? cards.shown : 1) * (cards.chosen ? 1 - cards.grown : 1) }
            Rectangle { anchors.fill: parent; radius: look.r24; color: look.c.page || look.c.sheet }
            Tile { anchors.centerIn: parent; size: look.tile; app: card.app; visible: !picture.hasPixmap }
            Item { id: frame; anchors.fill: parent }
            WindowPixmapItem {
                id: picture
                parent: cards.visible ? frame : darkroom
                width: card.width; height: card.height
                radius: look.r24
                smooth: true
                // the sides or the bottom are cut off when the window has another form than the card
                xScale: windowSize.width ? Math.min(1, windowSize.height / windowSize.width / (height / width)) : 1
                yScale: windowSize.height ? Math.min(1, windowSize.width / windowSize.height / (width / height)) : 1
                xOffset: (1 - xScale) / 2
            }
            Row {
                id: label
                x: look.s8; y: -height - look.s8
                opacity: cards.chosen ? 1 - cards.grown : card.swiped ? cards.shown : 1
                spacing: look.s8
                Tile { visible: !!card.app; size: look.tileSmall; app: card.app }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, card.width - x - 2 * look.s8)       // not over the name of the next card
                    elide: Text.ElideRight
                    style: Text.Raised; styleColor: look.shadow
                    text: card.app && card.app.title || card.window && card.window.title || ""
                }
            }
        }
    }
}
