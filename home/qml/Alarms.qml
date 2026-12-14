import QtQuick 2.6
import Nemo.Alarms 1.0

// Whether an alarm is set, for its sign in the status bar
Item {
    id: alarms
    property bool some
    function look() { var s = false; for (var i = 0; i < all.count; i++) s = s || !!all.itemAt(i) && all.itemAt(i).on; some = s }
    Repeater {
        id: all
        model: AlarmsModel {}
        onCountChanged: alarms.look()
        Item { readonly property bool on: model.enabled; onOnChanged: alarms.look() }
    }
}
