import QtQuick 2.6
import Sailfish.Silica 1.0

// The camera hole, with the phone held upright. Beside it are two free places for small things, the "ears".
QtObject {
    readonly property bool some: Screen.hasCutouts && Screen.topCutout.height > 0
    readonly property real bottom: some ? Screen.topCutout.y + Screen.topCutout.height : 0
}
