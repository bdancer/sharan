// node test_weather.js    with a saved answer of the service for Sofia and New York (test_weather.json, December 12, 2026)
const fs = require("fs"), assert = require("assert"), vm = require("vm")
const W = vm.createContext({}); vm.runInContext(fs.readFileSync(__dirname + "/../qml/weather.js", "utf8").replace(".pragma library", ""), W)
const eq = (a, b) => assert.strictEqual(JSON.stringify(a), JSON.stringify(b)), C = { f: false, wind: "km/h", h12: false }, US = { f: true, wind: "mph", h12: true }
const text = fs.readFileSync(__dirname + "/test_weather.json", "utf8"), S = "42.70,23.32", N = "40.71,-74.01", time = Date.UTC(2026, 11, 12, 16, 50), H = 3600000

// the answer: a list, or with one place the thing itself
const last = { time, say: W.parse(text, [S, N]) }, alone = W.parse(JSON.stringify(JSON.parse(text)[0]), [S]); eq(alone[S], last.say[S])
assert.throws(() => W.parse(text, [S])); assert.throws(() => W.parse('{"error":true,"reason":"no"}', [S])); assert.throws(() => W.parse("<html>", [S]))
eq(W.kept(JSON.stringify(last)), last); eq(W.kept(""), { time: 0, say: {} }); eq(W.kept("{"), { time: 0, say: {} })
let v = W.view(last, S, time)
eq([v.t, v.kind, v.say, v.hours.length, v.hours[0].h, v.days.length, v.days[0].name, v.days[1].name], [-1.6, "night-2", "Mainly Clear", 24, 18, 7, "Today", "Sun"])
eq(W.view(last, N, time).hours[0].h, 11); eq(W.clock(last, N, time, C), "11:50"); eq(W.clock(last, N, time, US), "11:50 AM"); eq(W.clock(last, S, time, US), "6:50 PM")
// later the hours and days move on; after six hours there is nothing
v = W.view(last, S, time + 5.5 * H); eq([v.hours[0].h, v.hours.length, v.days[0].name, v.days[1].name, v.days.length], [0, 24, "Today", "Mon", 7]); eq(v.t, last.say[S].hours[6].t)
eq(W.view(last, S, time + 6.1 * H), null); eq(W.view(last, S, time - H), null); eq(W.view(last, "0,0", time), null)
// when to ask
eq([W.due(last, [S], time + 60000), W.due(last, [S], time + 31 * 60000), W.due(last, [S, "1.00,1.00"], time + 60000), W.due(last, [], time + 9 * H), W.due(last, [S], time - H)], [false, true, true, false, true])
assert(W.url([S, N]).includes("latitude=42.70,40.71&longitude=23.32,-74.01&")); eq(W.at(42.69751, 23.32415), S); eq(W.find(" Új & x"), W.NAMES + "name=%C3%9Aj%20%26%20x&count=4&language=en&format=json")

// the places
const p = (name, at) => ({ name, region: "", at }), put = (c, d) => Object.assign({}, c, d)
let c = W.chosen(""); eq([c.list, c.home, c.lock, c.wind, c.f, c.own], [[], true, true, "km/h", false, false]); eq(W.places(c), []); eq(W.chosen("{").list, [])
c = put(c, W.add(c, p("Sofia", S))); c = put(c, W.add(c, p("New York", N))); eq(W.add(c, p("Sofia", S)), {}); eq(c.main, S)
const names = c => W.places(W.chosen(JSON.stringify(c))).map(p => p.name).join()
eq(names(c), "Sofia,New York"); c = put(c, W.choose(N)); eq(names(c), "New York,Sofia"); eq(names(put(c, { own: true, here: S })), "My Location,Sofia,New York")
c = put(c, W.drop(c, N)); eq([names(c), c.main], ["Sofia", S]); eq(W.drop(c, S), {})
for (let i = 0; i < 20; i++) c = put(c, W.add(c, p("x" + i, i + ".00,0.00"))); eq(c.list.length, W.MOST)
eq(W.found('{"results":[{"name":"Sofia","latitude":42.69751,"longitude":23.32415,"admin1":"Sofia-Capital","country":"Bulgaria"},{"name":"Singapore","latitude":1.28967,"longitude":103.85007,"country":"Singapore"}]}'),
   [{ name: "Sofia", at: S, region: "Sofia-Capital, Bulgaria" }, { name: "Singapore", at: "1.29,103.85", region: "" }]); eq(W.found('{"generationtime_ms":0.1}'), [])

// words
eq([W.temp(-.4, C), W.temp(-2.6, C), W.temp(0, US), W.temp(7, C), W.speed(16.09, US), W.speed(18, { wind: "m/s" }), W.compass(225), W.compass(350)], ["0°", "−3°", "32°", "7°", "10 mph", "5 m/s", "SW", "N"])
eq([W.hour(0, US), W.hour(12, US), W.hour(21, US), W.hour(9, C), W.tick(9, C)], ["12 AM", "12 PM", "9 PM", "09:00", "09"]); eq([W.ago(5000), W.ago(61000), W.ago(240000), W.ago(2.5 * H)], ["just now", "1 minute ago", "4 minutes ago", "2 hours ago"])
eq([0, 2, 3, 45, 53, 81, 86, 99].map(x => W.kind(x, true)), ["clear", "partly", "cloudy", "fog", "drizzle", "rain", "snow", "storm"]); eq([W.kind(1, false), W.kind(2, false)], ["night", "partlynight"])
const day = (name, lo, hi, more) => Object.assign({ name, kind: "cloudy", lo, hi, rain: 0, mm: 0, uv: 1, gusts: 20 }, more), hours = (...k) => k.map((kind, i) => ({ h: (16 + i) % 24, t: 8, rain: 0, kind }))
const w = (kind, hs, ds) => ({ t: 8, kind, hours: hs, days: ds || [day("Today", 4, 9), day("Sun", 2, 8), day("Mon", 1, 7)] })
eq([W.next(w("rain", hours("cloudy", "rain", "cloudy")), C), W.next(w("rain", hours("rain", "snow")), C), W.next(w("clear", hours("rain", "clear", "drizzle")), US), W.next(w("clear", hours("clear", "clear")), C)],
   ["Until 18:00", "All Day", "Drizzle at 6 PM", "High 9°, Low 4°"])
eq([W.line(w("rain", hours("rain", "cloudy")), C), W.line(w("clear", hours("clear", "storm")), C), W.line(w("storm", hours("storm", "clear")), C)], ["Rain until 17:00", "Thunderstorms Around 17:00", "Thunderstorms Now"])
const warn = (ds, t) => W.warning(Object.assign(w("cloudy", hours("cloudy", "cloudy"), ds), { t: t === undefined ? 8 : t }), C)
eq([warn([day("Today", 4, 9, { gusts: 72 })]), warn([day("Today", 4, 9, { mm: 25 })]), warn([day("Today", -2, 9)]), warn([day("Today", 4, 9), day("Sun", 2, 8), day("Mon", -6, 1)]), warn([day("Today", -2, 9)], 1), warn([day("Today", 20, 30), day("Sun", 20, 36)]), warn([day("Today", 4, 9)])],
   ["Gusts Up to 72 km/h Today", "Heavy Rain Today, 25 mm", "Frost Tonight, Down to −2°", "Frost Mon Night, Down to −6°", "", "Heat Sun, Up to 36°", ""])
// the moon: new on December 9, 2026, first quarter on the 17th, full on the 24th; seen the other way round in Sydney
eq([Date.UTC(2026, 11, 9, 12), Date.UTC(2026, 11, 17, 12), Date.UTC(2026, 11, 24, 12)].map(t => W.moon(t, S)), ["-0", "-4", "-8"]); eq(W.moon(Date.UTC(2026, 11, 17, 12), "-33.87,151.21"), "-12")
console.log("ok, weather")
