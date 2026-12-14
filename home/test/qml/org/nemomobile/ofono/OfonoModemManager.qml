import QtQuick 2.6
import Nemo.Configuration 1.0

// Stands in for the phone's: two modems, one SIM card, or no modem at all
QtObject {
    property QtObject alone: ConfigurationValue { key: "/test/alone"; defaultValue: false }
    property var availableModems: alone.value ? [] : ["/ril_0", "/ril_1"]
    property var presentSims: [true, false]
    property int presentSimCount: alone.value ? 0 : 1
    property string defaultVoiceModem: "/ril_0"
    property bool ready: true
}
