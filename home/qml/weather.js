// The weather of up to ten places from Open-Meteo (free, no key, no account): what is asked, what the answer means, how it is said.
// Only coordinates go out. Everything is kept in °C and km/h; units are only how it is shown, so a change needs no new request.
// A place is { name, region, at: "42.70,23.32" }; the choice is { list: [places], main: at, own, here, f, wind, home, lock }.
.pragma library

var MOST = 10, HOUR = 3600000, ASK = HOUR / 2, AGAIN = 2 * 60000, OLD = 6 * HOUR
var SERVICE = "https://api.open-meteo.com/v1/forecast?", NAMES = "https://geocoding-api.open-meteo.com/v1/search?"
var WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
var WET = { rain: "Rain", drizzle: "Drizzle", snow: "Snow", storm: "Storm" }

/* ---------- the places ---------- */

function at(lat, lon) { return lat.toFixed(2) + "," + lon.toFixed(2) }       // about a kilometer
function chosen(text) {
    var c = null
    try { c = JSON.parse(text) } catch (e) {}
    c = c || {}
    return { list: c.list || [], main: c.main || "", own: !!c.own, here: c.here || "", f: !!c.f, wind: c.wind || "km/h", home: c.home !== false, lock: c.lock !== false }
}
// The main place first: it is on the home and the lock screen. "id" tells them apart, also when I am in one of the cities.
function places(c) {
    var list = c.list.map(function (p) { return { id: p.at, name: p.name, region: p.region, at: p.at } })
    if (c.own) return [{ id: "own", name: "My Location", region: "", at: c.here }].concat(list)
    return list.filter(function (p) { return p.at === c.main }).concat(list.filter(function (p) { return p.at !== c.main }))
}
function has(c, at) { return c.list.some(function (p) { return p.at === at }) }
// these three give what changes
function add(c, p) {
    if (has(c, p.at) || c.list.length >= MOST) return {}
    return { list: c.list.concat({ name: p.name, region: p.region, at: p.at }), main: c.list.length ? c.main : p.at }
}
function choose(at) { return { main: at, own: false } }
function drop(c, at) {
    if (c.list.length < 2) return {}         // the last one stays
    var left = c.list.filter(function (p) { return p.at !== at })
    return { list: left, main: c.main === at ? left[0].at : c.main }
}

/* ---------- asking ---------- */

function find(name) { return NAMES + "name=" + encodeURIComponent(name.trim()) + "&count=4&language=en&format=json" }
function found(text) {
    return (JSON.parse(text).results || []).filter(function (r) { return r.name && typeof r.latitude === "number" && typeof r.longitude === "number" }).map(function (r) {
        return { name: r.name, at: at(r.latitude, r.longitude), region: [r.admin1, r.country].filter(function (s, i, all) { return s && s !== r.name && all.indexOf(s) === i }).join(", ") }
    })
}

// One request for all places
function url(ats) {
    var part = function (n) { return ats.map(function (a) { return a.split(",")[n] }).join(",") }
    return SERVICE + "latitude=" + part(0) + "&longitude=" + part(1)
        + "&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,is_day,wind_speed_10m,wind_direction_10m"
        + "&hourly=temperature_2m,apparent_temperature,precipitation_probability,weather_code,is_day"
        + "&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,precipitation_sum,uv_index_max,wind_gusts_10m_max"
        + "&timezone=auto&forecast_days=8&forecast_hours=30"         // a little more than is shown: an answer is good for six hours
}

function number(v) { if (typeof v !== "number" || !isFinite(v)) throw "no number where one belongs"; return v }
function some(v) { return typeof v === "number" ? v : 0 }
function one(v) {
    var c = v.current, h = v.hourly, d = v.daily
    return {
        off: number(v.utc_offset_seconds),
        now: { t: number(c.temperature_2m), feels: number(c.apparent_temperature), code: number(c.weather_code), day: c.is_day !== 0, wind: some(c.wind_speed_10m), from: some(c.wind_direction_10m), wet: some(c.relative_humidity_2m) },
        hours: h.time.map(function (time, i) { return {
            h: time.slice(0, 13), t: number(h.temperature_2m[i]), feels: number(h.apparent_temperature[i]), rain: some(h.precipitation_probability[i]), code: some(h.weather_code[i]), day: h.is_day[i] !== 0
        } }),
        days: d.time.map(function (time, i) { return {
            d: time, code: some(d.weather_code[i]), lo: number(d.temperature_2m_min[i]), hi: number(d.temperature_2m_max[i]), rain: some(d.precipitation_probability_max[i]), mm: some(d.precipitation_sum[i]),
            uv: some(d.uv_index_max[i]), gusts: some(d.wind_gusts_10m_max[i])
        } })
    }
}
// The answer: a list, with one place the thing itself. { at: its weather }, or it throws
function parse(text, ats) {
    var v = JSON.parse(text), out = {}
    if (!(v instanceof Array)) v = [v]
    if (v.length !== ats.length) throw "another number of places"
    v.forEach(function (p, i) { out[ats[i]] = one(p) })
    return out
}
// last: { time, say: what parse() gave }
function kept(text) { try { var l = JSON.parse(text); if (l.time && l.say) return l } catch (e) {} return { time: 0, say: {} } }
function due(last, ats, time) { return ats.length > 0 && (time < last.time || time - last.time > ASK || ats.some(function (a) { return !last.say[a] })) }

/* ---------- what it means ---------- */

// The moon tonight, as "-0" (new) to "-15", "-8" full: it grows on the right, and the other way round south of the equator.
var MONTH = 29.530588853 * 86400000, NEW = Date.UTC(2000, 0, 6, 18, 14)
function moon(time, at) { var n = Math.round(((time - NEW) / MONTH % 1 + 1) % 1 * 16) % 16; return "-" + (at.charAt(0) === "-" ? (16 - n) % 16 : n) }
function kind(code, day, moon) {
    if (code <= 1) return day ? "clear" : "night" + (moon || "")
    if (code === 2) return day ? "partly" : "partlynight" + (moon || "")
    if (code === 45 || code === 48) return "fog"
    if (code >= 51 && code <= 57) return "drizzle"
    if (code >= 61 && code <= 67 || code >= 80 && code <= 82) return "rain"
    if (code >= 71 && code <= 77 || code === 85 || code === 86) return "snow"
    return code >= 95 ? "storm" : "cloudy"
}
var SAY = { 0: "Clear", 1: "Mainly Clear", 2: "Partly Cloudy", 3: "Overcast", 45: "Fog", 48: "Icy Fog", 51: "Light Drizzle", 53: "Drizzle", 55: "Heavy Drizzle", 56: "Icy Drizzle", 57: "Icy Drizzle",
            61: "Light Rain", 63: "Rain", 65: "Heavy Rain", 66: "Icy Rain", 67: "Icy Rain", 71: "Light Snow", 73: "Snow", 75: "Heavy Snow", 77: "Snow Grains",
            80: "Light Showers", 81: "Showers", 82: "Heavy Showers", 85: "Snow Showers", 86: "Snow Showers", 95: "Thunderstorm", 96: "Hailstorm", 99: "Hailstorm" }

// What to show at this moment: the hours and days that are over are left out. null when the answer is too old (or the phone's clock is wrong).
function view(last, at, time) {
    var f = last.say[at], age = time - last.time
    if (!f || age < -5 * 60000 || age > OLD) return null
    var local = new Date(time + f.off * 1000).toISOString()
    var hours = f.hours.filter(function (h) { return h.h >= local.slice(0, 13) }).slice(0, 24), days = f.days.filter(function (d) { return d.d >= local.slice(0, 10) }).slice(0, 7)
    if (hours.length < 2 || !days.length) return null
    var now = age > HOUR ? hours[0] : f.now, m = moon(time, at)
    return { t: now.t, feels: now.feels, code: now.code, kind: kind(now.code, now.day, m), say: SAY[now.code] || "Cloudy", wind: f.now.wind, from: f.now.from, wet: f.now.wet,
             hours: hours.map(function (h) { return { h: +h.h.slice(11), t: h.t, rain: h.rain, kind: kind(h.code, h.day, m) } }),
             days: days.map(function (d, i) { return { name: i ? WEEKDAYS[new Date(d.d + "T12:00:00Z").getUTCDay()] : "Today", kind: kind(d.code, true), lo: d.lo, hi: d.hi, rain: d.rain, mm: d.mm, uv: d.uv, gusts: d.gusts } }) }
}
function clock(last, at, time, u) {         // the time in another place
    var s = new Date(time + last.say[at].off * 1000).toISOString(), h = +s.slice(11, 13)
    return u.h12 ? (h % 12 || 12) + s.slice(13, 16) + (h < 12 ? " AM" : " PM") : s.slice(11, 16)
}

/* ---------- how it is said; u: { f, wind, h12 } ---------- */

function temp(c, u) { var d = Math.round(u.f ? c * 9 / 5 + 32 : c); return (d < 0 ? "−" + -d : d + 0) + "°" }
function speed(kmh, u) { return Math.round(u.wind === "m/s" ? kmh / 3.6 : u.wind === "mph" ? kmh / 1.609344 : kmh) + " " + u.wind }
function tick(h, u) { return u.h12 ? (h % 12 || 12) + (h < 12 ? " AM" : " PM") : (h < 10 ? "0" : "") + h }
function hour(h, u) { return tick(h, u) + (u.h12 ? "" : ":00") }
function compass(deg) { return ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][Math.floor(((deg % 360 + 360) % 360 + 22.5) / 45) % 8] }
function uv(n) { n = Math.round(n); return n < 3 ? "Low" : n < 6 ? "Moderate" : n < 8 ? "High" : "Very High" }
function ago(ms) {
    var m = Math.max(0, Math.floor(ms / 60000)), h = Math.floor(m / 60)
    return m < 1 ? "just now" : h ? h + (h > 1 ? " hours ago" : " hour ago") : m + (m > 1 ? " minutes ago" : " minute ago")
}

function first(v, test) { for (var i = 1; i < v.hours.length; i++) if (test(v.hours[i])) return v.hours[i]; return null }      // the first hour is now
function dry(h) { return !WET[h.kind] }
// What comes next
function next(v, u) {
    var h
    if (WET[v.kind]) return (h = first(v, dry)) ? "Until " + hour(h.h, u) : "All Day"
    h = first(v, function (h) { return WET[h.kind] })
    return h ? WET[h.kind] + " at " + hour(h.h, u) : "High " + temp(v.days[0].hi, u) + ", Low " + temp(v.days[0].lo, u)
}
function stormy(v) { return v.kind === "storm" || v.hours.some(function (h) { return h.kind === "storm" }) }
// The one thing worth a yellow strip, the most pressing first, or "". The service has no official warnings; these are limits on its numbers.
function warning(v, u) {
    var today = v.days[0], soon = v.days.slice(0, 3), day
    if (v.kind === "storm") return "Thunderstorms Now"
    if (stormy(v)) return "Thunderstorms Around " + hour(v.hours.filter(function (h) { return h.kind === "storm" })[0].h, u)
    if (today.gusts >= 60) return "Gusts Up to " + speed(today.gusts, u) + " Today"
    if (today.mm >= 20) return (today.kind === "snow" ? "Heavy Snow" : "Heavy Rain") + " Today, " + Math.round(today.mm) + " mm"
    // frost is news only while it is still mild out
    if (v.t > 3 && (day = soon.filter(function (d) { return d.lo < 0 })[0])) return (day === today ? "Frost Tonight" : "Frost " + day.name + " Night") + ", Down to " + temp(day.lo, u)
    if (day = soon.filter(function (d) { return d.hi >= 35 })[0]) return "Heat " + day.name + ", Up to " + temp(day.hi, u)
    return ""
}
// The lock screen's one line
function line(v, u) {
    var n = next(v, u)
    return warning(v, u) || (WET[v.kind] ? WET[v.kind] + " " + n.charAt(0).toLowerCase() + n.slice(1) : n)
}
