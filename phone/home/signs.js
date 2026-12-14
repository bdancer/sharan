.pragma library
// data: which of the system's icons have a drawing of ours in icons/ (made by iconset.py); test_signs.js compares this list with the folder
var have = [
    "status-airplane-mode", "status-alarm", "status-battery", "status-battery-warning", "status-bluetooth", "status-bluetooth-connected", "status-charge", "status-charge-cable", "status-data-download", "status-data-no-traffic", "status-data-share", "status-data-traffic", "status-data-upload", "status-do-not-disturb", "status-gps", "status-powersave", "status-silent", "status-sim-locked", "status-vpn", "status-vpn-failure",
    "status-cellular-0", "status-cellular-1", "status-cellular-2", "status-cellular-3", "status-cellular-4", "status-cellular-5", "status-no-cellular", "status-no-sim",
    "status-cellular-roaming-0", "status-cellular-roaming-1", "status-cellular-roaming-2", "status-cellular-roaming-3", "status-cellular-roaming-4", "status-cellular-roaming-5", "status-cellular-sim1-0", "status-cellular-sim1-1", "status-cellular-sim1-2", "status-cellular-sim1-3", "status-cellular-sim1-4", "status-cellular-sim1-5", "status-cellular-sim2-0", "status-cellular-sim2-1", "status-cellular-sim2-2", "status-cellular-sim2-3", "status-cellular-sim2-4", "status-cellular-sim2-5",
    "status-wlan-0", "status-wlan-1", "status-wlan-2", "status-wlan-3", "status-wlan-4", "status-wlan-available", "status-wlan-connecting-0", "status-wlan-connecting-1", "status-wlan-connecting-2", "status-wlan-connecting-3", "status-wlan-connecting-4", "status-wlan-no-signal",
    "system-resources", "system-ringtone", "system-ringtone-mute", "system-volume", "system-volume-mute", "system-warning",
    "m-about", "m-accept", "m-acknowledge", "m-add", "m-airplane-mode", "m-alarm", "m-ambience", "m-android", "m-arrow-left-green", "m-arrow-right-green", "m-arrow-up-red", "m-asterisk", "m-attach", "m-backspace", "m-backspace-keypad", "m-backup", "m-battery", "m-battery-saver", "m-bluetooth", "m-bluetooth-device", "m-browser", "m-browser-camera",
    "m-call", "m-call-recording-off", "m-call-recording-on", "m-camera", "m-cancel", "m-change-type", "m-charging", "m-clear", "m-clipboard", "m-clock", "m-cloud-download", "m-computer", "m-contact", "m-data-sim-1", "m-data-sim-2", "m-data-traffic", "m-delete", "m-developer-mode", "m-device-landscape", "m-device-lock", "m-device-portrait", "m-device-upload", "m-diagnostic", "m-dialpad", "m-dismiss", "m-display", "m-do-not-disturb", "m-document", "m-down", "m-downloads",
    "m-events", "m-file-folder", "m-file-other", "m-flashlight", "m-font-size", "m-gesture", "m-global-proxy", "m-gps", "m-health", "m-image", "m-incognito", "m-input-remove", "m-jolla", "m-keyboard", "m-levels", "m-like", "m-link", "m-location",
    "m-message", "m-mic", "m-mic-mute", "m-mobile-network", "m-music", "m-nfc", "m-orientation-lock", "m-other", "m-pause", "m-people", "m-person", "m-phone", "m-pin", "m-presence", "m-qr", "m-question", "m-reboot", "m-redirect", "m-refresh", "m-region", "m-reload", "m-reset", "m-right",
    "m-sailfish", "m-screenlock", "m-sd-card", "m-search", "m-send", "m-setting", "m-silent", "m-sim-2", "m-sounds", "m-speaker", "m-speaker-mute", "m-storage", "m-telephony-contact-avatar", "m-top-menu", "m-transfer", "m-usb", "m-user", "m-users", "m-video", "m-vpn", "m-warning", "m-wizard", "m-wlan", "m-wlan-0", "m-wlan-1", "m-wlan-2", "m-wlan-3", "m-wlan-4", "m-wlan-hotspot", "m-wlan-no-signal",
    // in the apps
    "m-10s-back", "m-10s-forward", "m-crop", "m-light-contrast", "m-rotate-left", "m-rotate-right", "m-accessory-speaker", "m-activity-messaging", "m-add-to-grid", "m-annotation", "m-annotation-selected", "m-answer", "m-back", "m-back-tab", "m-browser-cookies", "m-browser-location", "m-browser-microphone", "m-browser-permissions", "m-browser-popup", "m-calendar-cancelled", "m-car", "m-close", "m-company", "m-crash-reporter", "m-date", "m-day-view", "m-device", "m-device-download", "m-edit", "m-edit-selected", "m-favorite", "m-favorite-selected", "m-file-apk", "m-file-archive-folder", "m-file-audio", "m-file-compressed",
    "m-file-document", "m-file-download-as-pdf", "m-file-formatted", "m-file-image", "m-file-note", "m-file-pdf", "m-file-presentation", "m-file-rpm", "m-file-spreadsheet", "m-file-vcard", "m-file-video", "m-forward", "m-game-controller", "m-headset", "m-history", "m-home", "m-imaging", "m-incognito-new", "m-incognito-selected", "m-keys", "m-left", "m-mail", "m-mail-open", "m-media-albums", "m-media-artists", "m-media-forward", "m-media-playlists", "m-media-rewind", "m-media-songs", "m-menu",
    "m-message-forward", "m-message-reply", "m-message-reply-all", "m-month-view", "m-mouse", "m-next", "m-night", "m-note", "m-notes", "m-page-up", "m-play", "m-previous", "m-remove", "m-repeat", "m-repeat-single", "m-search-on-page", "m-select-all", "m-service-generic-email", "m-share", "m-share-bluetooth", "m-share-mms", "m-share-nfc", "m-share-qr", "m-shuffle", "m-stop", "m-sync", "m-tab-close", "m-tab-new", "m-tab-return", "m-tablet",
    "m-tabs", "m-time", "m-toy", "m-voicemail", "m-watch", "m-website", "m-week-view"]
// "image://theme/icon-status-gps" -> "icons/icon-status-gps.png", "" when it is left to the theme
// The system calls one of them by the name of the phone's maker. Programs ask for it under that name; our drawing, a phone, has its own.
var RENAMED = { "m-jolla": "m-this-phone" }
function file(source) {
    var name = String(source).replace("image://theme/icon-", "").replace(/\?.*/, "")
    return have.indexOf(name) < 0 ? "" : "icons/icon-" + (RENAMED[name] || name) + ".png"
}

// The sign of one SIM card's network. state and strength (0-100) come from its modem, cards: how many are in the phone, slot: 0 or 1.
// A number only when there are two to tell apart, nothing for the empty slot beside a card.
function cell(state, strength, present, cards, slot) {
    if (!present) return cards || slot ? "" : "status-no-sim"
    if (state !== "registered" && state !== "roaming") return "status-no-cellular"
    return "status-cellular-" + (state === "roaming" ? "roaming-" : cards > 1 ? "sim" + (slot + 1) + "-" : "") + Math.max(0, Math.min(5, Math.floor((strength + 19) / 20)))
}
