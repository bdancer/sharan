.pragma library
// data: the themes, every color of the interface comes from here.
var list = [
    { id: "glass", name: "Glass", panel: "#47ffffff", on: "#ffffff", sub: "#e6ffffff", sheet: "#e61e1e24", line: "#26ffffff", press: "#22ffffff", chip: "#2bffffff", menu: "#f5f6f8", onMenu: "#15181d", menuLine: "#26000000", bad: "#c8281f", accent: "#ffffff", onAccent: "#1d5fc4", shade: "#f2120e16", page: "", light: "", ink: ["#FF6961", "#FFB340", "#FFD426", "#30DB5B", "#5FD3CD", "#409CFF", "#DA8FFF", "#FF6482"] },
    { id: "carbon", name: "Carbon", panel: "#d9232323", on: "#FFFFFF", sub: "#ABABAB", sheet: "#f2232323", line: "#3B3B3B", press: "#333333", chip: "#333333", menu: "#2B2B2B", onMenu: "#FFFFFF", menuLine: "#3B3B3B", bad: "#FF7A7D", accent: "#0DB5FF", onAccent: "#1C1C1C", shade: "#fa1c1c1c", page: "#1C1C1C", light: "", ink: ["#FF7A7D", "#FF832B", "#F1C21B", "#42BE65", "#08BDBA", "#78A9FF", "#BE95FF", "#FF7EB6"] },
    { id: "nord", name: "Nord", panel: "#d92e3440", on: "#D8DEE9", sub: "#B4BCCA", sheet: "#f22e3440", line: "#434C5E", press: "#3C4454", chip: "#3C4454", menu: "#343B49", onMenu: "#D8DEE9", menuLine: "#434C5E", bad: "#DAA3A9", accent: "#88C0D0", onAccent: "#242933", shade: "#fa242933", page: "#242933", light: "", ink: ["#BF616A", "#D08770", "#EBCB8B", "#A3BE8C", "#8FBCBB", "#81A1C1", "#B48EAD", ""] },
    { id: "tokyo-night", name: "Tokyo Night", panel: "#d91f202d", on: "#D5DCFA", sub: "#A7AED2", sheet: "#f21f202d", line: "#3B4261", press: "#323851", chip: "#323851", menu: "#292D41", onMenu: "#D5DCFA", menuLine: "#3B4261", bad: "#F77B93", accent: "#7AA2F7", onAccent: "#16161E", shade: "#fa16161e", page: "#16161E", light: "", ink: ["#F77B93", "#FF9E64", "#E0AF68", "#9ECE6A", "#73DACA", "#7AA2F7", "#BB9AF7", ""] },
    { id: "catppuccin-mocha", name: "Catppuccin Mocha", panel: "#d9222331", on: "#E0E6FA", sub: "#B0B6D2", sheet: "#f2222331", line: "#45475A", press: "#3A3C4E", chip: "#3A3C4E", menu: "#2F3041", onMenu: "#E0E6FA", menuLine: "#45475A", bad: "#F38BA8", accent: "#89B4FA", onAccent: "#181825", shade: "#fa181825", page: "#181825", light: "", ink: ["#F38BA8", "#FAB387", "#F9E2AF", "#A6E3A1", "#94E2D5", "#89B4FA", "#CBA6F7", "#F5C2E7"] },
    { id: "gruvbox-dark", name: "Gruvbox Dark", panel: "#d9282828", on: "#FBF1C7", sub: "#C7B899", sheet: "#f2282828", line: "#504945", press: "#443F3C", chip: "#443F3C", menu: "#383534", onMenu: "#FBF1C7", menuLine: "#504945", bad: "#FC8B7D", accent: "#94B2A6", onAccent: "#1D2021", shade: "#fa1d2021", page: "#1D2021", light: "", ink: ["#FB4934", "#FE8019", "#FABD2F", "#B8BB26", "#8EC07C", "#83A598", "#D3869B", ""] },
    { id: "one-dark", name: "One Dark", panel: "#d92b2f38", on: "#D7DAE0", sub: "#C2C6CD", sheet: "#f22b2f38", line: "#4B5263", press: "#414756", chip: "#414756", menu: "#373C48", onMenu: "#D7DAE0", menuLine: "#4B5263", bad: "#EBA1A7", accent: "#7ABCF2", onAccent: "#21252B", shade: "#fa21252b", page: "#21252B", light: "", ink: ["#E06C75", "#D19A66", "#E5C07B", "#98C379", "#56B6C2", "#61AFEF", "#C678DD", ""] },
    { id: "dracula", name: "Dracula", panel: "#d9282a36", on: "#FFFFFF", sub: "#BCC2D3", sheet: "#f2282a36", line: "#44475A", press: "#3C3E4F", chip: "#3C3E4F", menu: "#333544", onMenu: "#FFFFFF", menuLine: "#44475A", bad: "#FF8888", accent: "#C097F9", onAccent: "#21222C", shade: "#fa21222c", page: "#21222C", light: "", ink: ["#FF5555", "#FFB86C", "#F1FA8C", "#50FA7B", "", "#8BE9FD", "#BD93F9", "#FF79C6"] },
    { id: "solarized-dark", name: "Solarized Dark", panel: "#d9002b36", on: "#EEE8D5", sub: "#A7B3B5", sheet: "#f2002b36", line: "#0D4A5A", press: "#0A404E", chip: "#0A404E", menu: "#073643", onMenu: "#EEE8D5", menuLine: "#0D4A5A", bad: "#EB8886", accent: "#63ABDF", onAccent: "#00212B", shade: "#fa00212b", page: "#00212B", light: "", ink: ["#DC322F", "#CB4B16", "#B58900", "#859900", "#2AA198", "#63ABDF", "#6C71C4", "#D33682"] },
    { id: "catppuccin-latte", name: "Catppuccin Latte", panel: "#d9e6e9ef", on: "#303446", sub: "#5C5E72", sheet: "#f2e6e9ef", line: "#CCD0DA", press: "#ECEEF2", chip: "#ECEEF2", menu: "#F7F8FA", onMenu: "#303446", menuLine: "#CCD0DA", bad: "#C50E36", accent: "#1A5AD8", onAccent: "#ffffff", shade: "#fadee2e9", page: "#DEE2E9", light: "1", ink: ["#D20F39", "#FE640B", "#DF8E1D", "#40A02B", "#179299", "#1E66F5", "#8839EF", "#EA76CB"] },
    { id: "solarized-light", name: "Solarized Light", panel: "#d9eee8d5", on: "#073642", sub: "#5A686C", sheet: "#f2eee8d5", line: "#E4DDC8", press: "#F8F3E7", chip: "#F8F3E7", menu: "#FEFAF1", onMenu: "#073642", menuLine: "#E4DDC8", bad: "#C22C29", accent: "#1D6AA0", onAccent: "#ffffff", shade: "#faebe5d1", page: "#EBE5D1", light: "1", ink: ["#DC322F", "#CB4B16", "#B58900", "#859900", "#2AA198", "#268BD2", "#6C71C4", "#D33682"] },
    { id: "github-light", name: "GitHub Light", panel: "#d9f6f8fa", on: "#000000", sub: "#3B4147", sheet: "#f2f6f8fa", line: "#D0D7DE", press: "#F3F5F7", chip: "#F3F5F7", menu: "#FFFFFF", onMenu: "#000000", menuLine: "#D0D7DE", bad: "#CF222E", accent: "#0967D6", onAccent: "#ffffff", shade: "#faebeef2", page: "#EBEEF2", light: "1", ink: ["#CF222E", "#BC4C00", "#BF8700", "#1A7F37", "#1B7C83", "#0969DA", "#8250DF", "#BF3989"] }
]
// A button that is off, on a card: the text color, thin, so it differs from the card everywhere
list.forEach(function (t) { t.off = "#24" + t.on.slice(-6) })
function get(id) { return list.filter(function (t) { return t.id === id })[0] || get('tokyo-night') }

// ink: the colors of a theme for calendars, notes, playlists and the like, always in this order; "" where a theme has none
var hues = [0, 30, 50, 105, 175, 215, 275, 325]     // red, orange, yellow, green, teal, blue, purple, pink
// The color of the theme which is nearest to this one ("#rrggbb"). One that was picked in another theme becomes its counterpart here;
// what is saved stays as it is. Without a hue of its own it is grey.
function near(theme, color) {
    var rgb = [1, 3, 5].map(function (i) { return parseInt(color.substr(i, 2), 16) })
    var most = Math.max.apply(null, rgb), least = Math.min.apply(null, rgb), span = most - least, at = -1
    list.forEach(function (t) { t.ink.forEach(function (c, i) { if (c && c.toLowerCase() === color.toLowerCase()) at = i }) })
    if (at < 0) {
        if (span < .15 * most || most < 30) return theme.sub
        var hue = 60 * (most === rgb[0] ? (rgb[1] - rgb[2]) / span : most === rgb[1] ? 2 + (rgb[2] - rgb[0]) / span : 4 + (rgb[0] - rgb[1]) / span)
        var far = hues.map(function (h) { var d = Math.abs(h - (hue + 360) % 360); return Math.min(d, 360 - d) })
        at = far.indexOf(Math.min.apply(null, far))
    }
    return theme.ink[at] || theme.ink[at === 4 ? 5 : 6]
}
