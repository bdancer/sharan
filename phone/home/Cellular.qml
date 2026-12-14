import QtQuick 2.6
import Sailfish.Silica 1.0
import QOfono 0.2
import "signs.js" as Signs

// The strength of one SIM card's network
Sign {
    property string modemPath
    property var simManager
    property bool highlighted
    property bool showMaximumStrength       // for Jolla's pictures of the phone
    readonly property string name: showMaximumStrength ? "status-cellular-5"
        : simManager && simManager.ready ? Signs.cell(network.status, network.strength, simManager.modemHasPresentSim(modemPath), simManager.simCount, simManager.indexOfModem(modemPath)) : ""
    visible: name !== ""
    source: name ? "image://theme/icon-" + name : ""
    color: highlighted && simManager && simManager.simCount > 1 ? palette.highlightColor : palette.primaryColor
    OfonoNetworkRegistration { id: network; modemPath: parent.modemPath }
}
