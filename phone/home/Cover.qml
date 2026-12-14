import QtQuick 2.6

// The theme's background colour, laid over Jolla's picture backgrounds. Not there with the Glass theme.
Rectangle {
    Look { id: look }
    anchors.fill: parent
    visible: !!look.c.page
    color: look.c.page || look.black
}
