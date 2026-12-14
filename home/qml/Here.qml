import QtQuick 2.6
import QtPositioning 5.2
import org.nemomobile.systemsettings 1.0

// Where the phone is, asked once and only while its Location switch is on: from radio masts and networks, the satellites stay off.
// Made only while "Use My Location" is on, see Weather.qml.
Item {
    id: here
    readonly property bool allowed: phone.locationEnabled
    readonly property bool asking: patience.running
    signal found(real lat, real lon)
    signal lost()
    function ask() { if (!allowed) lost(); else { patience.restart(); source.start() } }
    function stop() { patience.stop(); source.stop() }

    LocationSettings { id: phone }
    PositionSource {
        id: source
        active: false
        updateInterval: 1000
        preferredPositioningMethods: PositionSource.NonSatellitePositioningMethods
        onPositionChanged: {
            // the first one may be an old one from its memory
            if (!here.asking || !position.latitudeValid || !position.longitudeValid || Date.now() - position.timestamp > 30 * 60000) return
            here.stop()
            here.found(position.coordinate.latitude, position.coordinate.longitude)
        }
    }
    Timer { id: patience; interval: 30000; onTriggered: { here.stop(); here.lost() } }
}
