import QtQuick 2.6
import com.meego.maliitquick 1.0

// What the keyboard program (Maliit) loads when Sharan's keyboard is switched on: its settings name this folder, see ../../src/switch.cpp.
// If the keyboard cannot be made, the phone's own one takes its place. This file is alone in its folder: the keyboard program makes a
// keyboard of every file that it finds there.
Item {
    readonly property QtObject im: MInputMethodQuick
    width: im.screenWidth
    height: im.screenHeight
    // Asked when it has tried, not before: until then a Loader with a source says Error, and the other keyboard would be begun and thrown away
    Loader { id: ours; source: "../Keyboard.qml"; onStatusChanged: if (status === Loader.Error) other.source = "../Other.qml" }
    Loader { id: other }
}
