// node test_browsers.js
const fs = require("fs"), assert = require("assert"), vm = require("vm")
const B = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/browsers.js", "utf8").replace(".pragma library", ""), B)
const eq = (a, b) => assert.strictEqual(JSON.stringify(a), JSON.stringify(b))
assert(B.isBrowser("other.desktop", "text/html;x-scheme-handler/https;"))
assert(!B.isBrowser("mail.desktop", "text/html;x-scheme-handler/mailto;")); assert(!B.isBrowser("a b;c.desktop", "x-scheme-handler/https"))
const four = f => B.KINDS.map(k => `${k}=${f}\n`).join("")
eq(B.choose("", "a.desktop"), "[Default Applications]\n" + four("a.desktop"))
eq(B.choose(B.choose("", "a.desktop"), "b.desktop"), "[Default Applications]\n" + four("b.desktop"))
// other defaults and other groups stay
const old = "[Added Associations]\ntext/html=x.desktop\n\n[Default Applications]\nimage/png=g.desktop\ntext/html=x.desktop\n"
eq(B.choose(old, "a.desktop"), "[Added Associations]\ntext/html=x.desktop\n\n[Default Applications]\n" + four("a.desktop") + "image/png=g.desktop\n")
eq(B.value(B.choose(old, "a.desktop"), "Default Applications", "x-scheme-handler/https"), "a.desktop")
const app = (exec, actions, action) => `[Desktop Entry]\nExec=${exec}\nActions=${actions}\n\n[Desktop Action settings]\nName=Settings\nExec=${action}\n`
eq(B.settingsArguments(app("/usr/bin/other %U", "new-window;settings;", "/usr/bin/other other://settings")), ["other://settings"])
eq(B.settingsArguments(app("/usr/bin/other %U", "settings", "/bin/rm -r x")), null)
eq(B.settingsArguments(app("/usr/bin/other %U", "", "/usr/bin/other x")), null)
console.log("ok, browsers")
