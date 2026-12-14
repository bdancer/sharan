import QtQuick 2.6
import QtFeedback 5.0

// A key was touched: the phone's own short buzz, or a made one where it has none
Item {
    function play() {
        if (own.supported) own.play()
        else made.start()
    }
    ThemeEffect { id: own; effect: ThemeEffect.PressWeak }
    HapticsEffect { id: made; duration: 10; intensity: .4 }
}
