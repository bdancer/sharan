import QtQuick 2.6
import Nemo.Configuration 1.0
import org.nemomobile.systemsettings 1.0

// "The screen never turns off". Jolla's "stay on while charging" is another value of the same setting: it is kept and comes back.
QtObject {
    property QtObject display               // a DisplaySettings
    readonly property bool on: display.inhibitMode === DisplaySettings.InhibitStayOn
    property QtObject before: ConfigurationValue { key: "/apps/phone-home/stay-on-before"; defaultValue: 0 }
    function set(want) {
        if (want === on) return
        if (want) { before.value = display.inhibitMode; display.inhibitMode = DisplaySettings.InhibitStayOn }
        else display.inhibitMode = before.value === DisplaySettings.InhibitStayOnWithCharger ? DisplaySettings.InhibitStayOnWithCharger : DisplaySettings.InhibitOff
    }
}
