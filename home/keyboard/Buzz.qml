import QtQuick 2.6
import QtFeedback 5.0

// A key was touched: one of the phone's own three press buzzes, or a made one where it has none
Item {
    function play(level) {                  // 1 light, 2 medium, 3 strong
        var own = [weak, press, strong][level - 1]
        if (own.supported) own.play()
        else { made.intensity = [.3, .6, 1][level - 1]; made.start() }
    }
    ThemeEffect { id: weak; effect: ThemeEffect.PressWeak }
    ThemeEffect { id: press; effect: ThemeEffect.Press }
    ThemeEffect { id: strong; effect: ThemeEffect.PressStrong }
    HapticsEffect { id: made; duration: 10; intensity: .4 }
}
