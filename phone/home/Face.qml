import QtQuick 2.6
import "senders.js" as Senders
import "signs.js" as Signs
import com.jolla.lipstick 0.1
import Sailfish.Silica.private 1.0 as Parts

// The picture of a notification: the colored icon of its app, or a sign on a tile when the phone itself says something.
Item {
    id: face
    property var note
    property real size: look.s32
    readonly property var wallClock: ({ time: new Date() })      // for the calendar's Tile
    readonly property var what: {
        if (!note) return {}
        var apps = Desktop.instance && Desktop.instance.shell ? Desktop.instance.shell.apps : {}, hints = note.hints || {}
        return Senders.face({ icon: note.appIcon, category: note.category, owner: hints["desktop-entry"] || hints["x-nemo-owner"] || note.owner, name: note.appName },
                            Object.keys(apps).map(function (k) { return { file: k, title: apps[k].title, icon: apps[k].iconId } }))
    }
    width: size
    height: size
    Tile { visible: !!face.what.tile; iconId: face.what.tile || ""; size: face.size }
    Rectangle {
        anchors.fill: parent
        visible: !!face.what.sign
        radius: look.curve(width)
        readonly property string drawn: face.what.sign ? Parts.Skin.sign(face.what.sign) : ""
        color: drawn ? "transparent" : visible ? look.hue[face.what.hue] : look.hue.grey
        Image {
            anchors.centerIn: parent
            width: parent.drawn ? parent.width : look.glyphSmall; height: width
            source: parent.drawn ? parent.drawn : face.what.sign ? Signs.file("m-" + face.what.sign) : ""       // all of SIGNS are drawn, see test_signs.js
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
    }
    Image {
        anchors.fill: parent
        visible: !!face.what.picture
        sourceSize { width: width; height: height }
        fillMode: Image.PreserveAspectFit
        source: face.what.picture || ""
    }
}
