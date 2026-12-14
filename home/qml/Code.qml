import QtQuick 2.6
import QOfono 0.2
import org.nemomobile.devicelock 1.0
import org.nemomobile.lipstick 0.1

// Asks for the lock code. The phone's device lock checks it and says what is next; fingerprints are its work too, they count while the
// lock screen is lit. From here an emergency number can be called without the code.
Item {
    id: entry

    property bool shown
    property bool listening                 // the lock screen is lit and locked by a code
    property bool calling
    readonly property bool letters: input.codeInputIsKeyboard && !calling
    signal right()
    signal left()

    onListeningChanged: if (listening) listen(); else { DeviceLock.cancel(); reset() }
    function listen() { if (listening && input.registered) DeviceLock.unlock() }       // the lock only asks an input it knows already
    onShownChanged: if (!shown) reset(); else if (input.codeInputIsKeyboard) word.forceActiveFocus()
    function reset() { pad.clear(); word.text = ""; calling = false; pad.waiting = false; pad.bad = false; pad.note = "" }

    DeviceLockAuthenticationInput {
        id: input
        registered: true
        active: entry.listening
        onRegisteredChanged: entry.listen()
        onStatusChanged: if (status === AuthenticationInput.Idle) pad.waiting = false
        onAuthenticationEnded: { pad.waiting = false; pad.clear(); if (confirmed) entry.right() }
        onFeedback: { pad.waiting = false; entry.tell(feedback, data || {}) }
        onAuthenticationUnavailable: {
            pad.waiting = false; pad.bad = true
            pad.note = error === AuthenticationInput.LockedByManager ? "The phone was locked by its manager"
                : error === AuthenticationInput.MaximumAttemptsExceeded ? "Too many wrong codes" : "The lock can't be opened now"
        }
        onError: { pad.waiting = false; pad.bad = true; pad.note = "The lock does not answer" }
    }
    // Every reason the device lock gives, in our words
    function tell(feedback, data) {
        var left = data.attemptsRemaining === undefined ? -1 : data.attemptsRemaining
        var say = ""
        pad.bad = true
        switch (feedback) {
        case AuthenticationInput.SecurityCodeRequiredAfterReboot: say = "Needed once after a restart"   // no mistake either: goes on below
        case AuthenticationInput.EnterSecurityCode: pad.bad = false; break
        case AuthenticationInput.IncorrectSecurityCode: say = left > 0 ? "Wrong code, " + left + (left === 1 ? " try left" : " tries left") : "Wrong code"; pad.clear(); pad.shake(); break
        case AuthenticationInput.TemporarilyLocked: say = "Too many tries. Wait a moment"; pad.clear(); break
        case AuthenticationInput.PermanentlyLocked: say = "The phone is locked for good"; pad.clear(); break
        case AuthenticationInput.PartialPrint: case AuthenticationInput.PrintIsUnclear: case AuthenticationInput.SensorIsDirty:
        case AuthenticationInput.SwipeFaster: case AuthenticationInput.SwipeSlower: say = "Try the finger again"; break
        case AuthenticationInput.UnrecognizedFinger: say = "Finger not recognized"; break
        }
        pad.note = say
    }

    Rectangle { anchors.fill: parent; color: look.c.page || look.dark; opacity: look.c.page ? 1 : .94 }
    Pad {
        id: pad
        anchors.fill: parent
        visible: !entry.letters
        title: entry.calling ? "Emergency Call" : "Enter Lock Code"
        open: entry.calling
        least: entry.calling ? 2 : input.minimumCodeLength
        most: entry.calling ? 16 : input.maximumCodeLength
        action: entry.calling ? "Call" : "OK"
        other: entry.calling ? "Lock Code" : "Emergency"
        onEntered: if (entry.calling) entry.call(code); else { waiting = true; input.enterSecurityCode(code) }
        onOtherPressed: { var c = !entry.calling; entry.reset(); entry.calling = c }
        onLeft: entry.left()
    }

    // A lock code with letters
    MouseArea {
        anchors.fill: parent
        visible: entry.letters
        Column {
            y: look.cutout + 2 * look.s48
            width: parent.width
            spacing: look.s16
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: "Enter Lock Code"; color: look.c.on; font.pixelSize: look.title }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: pad.note; color: pad.bad ? look.c.bad : look.c.sub }
            Rectangle {
                x: look.gutter; width: parent.width - 2 * x; height: look.s48; radius: look.r12; color: look.c.chip
                TextInput {
                    id: word
                    anchors { fill: parent; leftMargin: look.gutter; rightMargin: look.gutter }
                    verticalAlignment: Text.AlignVCenter
                    echoMode: TextInput.Password
                    inputMethodHints: Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase | Qt.ImhSensitiveData
                    color: look.c.on
                    font { family: look.medium; pixelSize: look.body }
                    onAccepted: if (text.length >= input.minimumCodeLength) { var t = text; text = ""; input.enterSecurityCode(t) }
                }
            }
            MouseArea {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 3 * look.s48; height: look.s48
                onClicked: entry.left()
                Label { anchors.centerIn: parent; text: "Cancel"; color: look.c.sub }
            }
        }
    }

    // Only numbers that the network itself calls emergency numbers go out of a locked phone
    OfonoVoiceCallManager {
        id: caller
        modemPath: Lipstick.compositor.system.sims.defaultVoiceModem || Lipstick.compositor.system.sims.availableModems[0] || ""
        onDialComplete: if (!status && entry.calling) entry.notCalled()
    }
    function notCalled() { pad.bad = true; pad.note = "Could Not Call"; pad.shake() }
    function call(number) {
        // the network's list is no array of this language: concat would take it as one thing, and only the two below would count
        if (["112", "911"].indexOf(number) < 0 && caller.emergencyNumbers.indexOf(number) < 0) { pad.bad = true; pad.note = "Not an emergency number"; pad.clear(); pad.shake(); return }
        if (!caller.valid) { notCalled(); pad.clear(); return }         // no modem takes it
        caller.dial(number, "")
        pad.bad = false
        pad.note = "Calling " + number
        pad.clear()
    }
}
