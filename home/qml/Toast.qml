import QtQuick 2.6

// A few words that go by themselves
Rectangle {
    id: toast
    function show(t) { message.text = t; opacity = 1; fade.restart() }
    opacity: 0
    visible: opacity > 0
    width: message.width + 2 * look.s24; height: message.height + 2 * look.s12; radius: height / 2
    color: look.veil
    Behavior on opacity { NumberAnimation { duration: look.calm } }
    Label { id: message; anchors.centerIn: parent }
    Timer { id: fade; interval: 1500; onTriggered: toast.opacity = 0 }
}
