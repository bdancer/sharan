.pragma library
// Which drawing of the icon sets belongs to a name. The drawings: design/apps, made by art.py. See test_signs.js.
var APPS = ["audiorecorder", "browser", "calculator", "calendar", "camera", "clock", "email", "file-manager", "gallery", "mediaplayer", "messaging",
            "notes", "office", "people", "phone", "settings", "shell", "store", "todo", "tutorial", "weather"]
// signs of the system (icon-m-...): storage, files and notifications. Those of the list of Settings come by the name of their page.
var SIGNS = {
    image: "files-file-image", video: "files-file-video", music: "files-file-audio", document: "files-file-document", downloads: "files-downloads", levels: "settings-applications",
    sailfish: "settings-sailfishos", "developer-mode": "settings-developer_mode", android: "settings-android", "device-lock": "settings-device_lock", battery: "settings-battery",
    "battery-saver": "settings-battery", usb: "settings-usb", "sd-card": "settings-storage", storage: "settings-storage", bluetooth: "settings-bluetooth", "bluetooth-device": "settings-bluetooth",
    wlan: "settings-wlan", "data-traffic": "settings-mobile", setting: "settings", backup: "settings-backup", health: "settings-utilities", transfer: "settings-transferui",
    speaker: "settings-sounds", sounds: "settings-sounds", about: "settings-about_device", "file-formatted": "files-file-document"
}
var FILES = ["image", "video", "audio", "document", "folder", "pdf", "spreadsheet", "presentation", "compressed", "rpm", "apk", "vcard", "note", "other"]
var PAGES = ["applications", "accounts", "looks", "ambiences", "display", "sounds", "gestures", "events", "lockscreen", "topmenu", "wlan", "bluetooth", "mobile", "multisim", "tethering", "flight", "vpn",
             "usb", "nfc", "gps_and_location", "battery", "storage", "users", "date_time", "language_and_region", "sailfishos", "text_input", "backup", "developer_mode", "device_lock", "pin_code",
             "fingerprint", "encryption", "certificates", "emergency", "sideloading", "privacy_switch", "about_device", "android", "datacounters", "reset", "transferui", "utilities"]
// Android apps by the beginning of their package, with _ for its dots, as their pictures are called
var ANDROID = [
    ["whatsapp", "com_whatsapp"], ["telegram", "org_telegram|org_thunderdog_challegram"], ["signal", "org_thoughtcrime_securesms"], ["messenger", "com_facebook_orca"], ["discord", "com_discord"],
    ["instagram", "com_instagram_android"], ["facebook", "com_facebook_(katana|lite)"], ["x", "com_twitter_android"], ["mastodon", "org_joinmastodon"], ["reddit", "com_reddit_frontpage"],
    ["youtube", "com_google_android_youtube"], ["spotify", "com_spotify_music"], ["netflix", "com_netflix_mediaclient"], ["tiktok", "com_zhiliaoapp_musically"],
    ["podcasts", "com_google_android_apps_podcasts|de_danoeh_antennapod"], ["maps", "com_google_android_apps_maps|app_organicmaps|net_osmand"], ["transit", "com_citymapper"],
    ["food", "com_ubercab_eats|com_wolt_android"], ["taxi", "com_ubercab|ee_mtakso_client"], ["wallet", "com_google_android_apps_walletnfcrel"], ["shopping", "com_amazon_mShop|com_ebay_mobile|com_alibaba_aliexpress"],
    ["authenticator", "com_google_android_apps_authenticator|com_azure_authenticator|com_beemdevelopment_aegis|com_authy"], ["passwords", "com_x8bit_bitwarden|com_kunzisoft_keepass|com_onepassword"],
    ["cloud", "com_google_android_apps_docs|com_dropbox_android|com_nextcloud_client|com_microsoft_skydrive"], ["translate", "com_google_android_apps_translate|com_deepl"],
    ["news", "com_google_android_apps_magazines"], ["books", "com_google_android_apps_books|com_amazon_kindle"], ["games", "com_google_android_play_games|com_valvesoftware_android_steam"],
    ["fitness", "com_strava|com_google_android_apps_fitness"], ["assistant", "com_openai_chatgpt|com_anthropic_claude|com_google_android_apps_bard"],
    ["meetings", "us_zoom_videomeetings|com_google_android_apps_tachyon|com_microsoft_teams"], ["bank", "[a-z0-9_]*bank"], ["compass", "[a-z0-9_]*compass"]
]
var CLASSIC = APPS.filter(function (a) { return a !== "weather" })      // the first set has the apps only

// icon: an app's icon as the system names it, or a system sign. The name of the drawing or "".
// After an update Lipstick names the file of an icon and counts the updates, instead of the name that the app gave: /…/86x86/apps/NAME.png#serial=1
function plain(icon) { return String(icon || "").replace(/#serial=\d+$/, "").replace(/^\/usr\/share\/icons\/hicolor\/[^\/]+\/apps\/(.+)\.(png|svg)$/, "$1") }
function app(icon) {
    icon = plain(icon)
    var own = /^(?:icon-launcher|sharan)-(.+)$/.exec(icon), pack = /\/apkd_launcher_([^\/]+?)-[^\/]*$/.exec(icon)
    if (own) return APPS.indexOf(own[1]) >= 0 ? own[1] : ""
    for (var i = 0; pack && i < ANDROID.length; i++) if (new RegExp("^(?:" + ANDROID[i][1] + ")(?=_|$|[0-9])", "i").test(pack[1])) return "known-" + ANDROID[i][0]
    return ""
}
function sign(icon) {
    var name = String(icon).replace(/^image:\/\/theme\//, "").replace(/^icon-m-/, "").replace(/(-dark|-light)?(\?.*)?$/, "")
    if (SIGNS[name]) return SIGNS[name]
    return name.slice(0, 5) === "file-" && FILES.indexOf(name.slice(5)) >= 0 ? "files-" + name : ""
}
function page(key) { return PAGES.indexOf(key) >= 0 ? "settings-" + key : "" }
// every drawing that can be asked for
function all() {
    var out = APPS.concat(PAGES.map(page), FILES.map(function (f) { return "files-file-" + f }), ANDROID.map(function (a) { return "known-" + a[0] }))
    for (var k in SIGNS) if (out.indexOf(SIGNS[k]) < 0) out.push(SIGNS[k])
    return out
}
