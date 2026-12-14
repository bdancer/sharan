import QtQuick 2.6
import Nemo.Configuration 1.0

// Stands in for the phone's: one alarm, or none in a phone without anything around it
ListModel {
    property QtObject alone: ConfigurationValue { key: "/test/alone"; defaultValue: false }
    Component.onCompleted: if (alone.value) clear()
    ListElement { title: "Wake Up"; enabled: true }
}
