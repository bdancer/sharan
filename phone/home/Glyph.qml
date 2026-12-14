import QtQuick 2.6
import Sailfish.Silica 1.0

// One of our line drawings (icons/cc-*.png) in any colour.
HighlightImage {
    property string name
    width: look.glyph
    height: width
    source: name ? "icons/cc-" + name + ".png" : ""
}
