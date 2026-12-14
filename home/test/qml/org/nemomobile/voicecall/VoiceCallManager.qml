import QtQuick 2.6
import Nemo.Configuration 1.0

// Stands in for the phone's: a call goes on while /test/call is set
QtObject {
    property QtObject set: ConfigurationValue { key: "/test/call"; defaultValue: false }
    readonly property var activeVoiceCall: set.value ? { duration: 133, status: 1 } : null
}
