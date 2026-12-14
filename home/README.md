# Sharan Home

An own home screen for phones with Sailfish OS: the launcher, lock screen, notifications and quick controls of Sharan as one program,
`/usr/bin/sharan`. It is a small C++ program on the open library [Lipstick](https://github.com/sailfishos/lipstick) (the Wayland
compositor, notification store and screen lock logic under every Sailfish OS home screen) with an interface of our own in QML. The phone's
original home screen is not changed, not read and not needed; it stays installed as the way back. The package also brings the
[Settings app](../settings), which works beside the original home screen too.

It is at an early stage: one phone has used it as its home screen since December 14, 2026. See "Not seen yet".

## On and off

```
sharan on       # as the phone's user: the home screen starts again as this one, the phone does not
sharan off      # back to the original
sharan status   # three lines: the home screen, the keyboard, the look in the original apps
```

`on` writes one file, `~/.config/systemd/user/lipstick.service.d/50-sharan.conf`, which puts this program in the place of
`/usr/bin/lipstick` in the same service. Before each start that line asks a small script, `/usr/libexec/sharan/start`, whether this home screen
may start; otherwise, and when anything of ours is missing, it starts the original. `off`, and removing the package, take it away. [FIRST_TRY.md](FIRST_TRY.md) is the list for the first time.

It is a trial until somebody taps **Keep**: the home screen asks "Keep This Home Screen?" with a countdown of 3 minutes. The original comes back

- when "Go Back" is tapped, or nobody taps Keep in time, also if the screen is black or frozen: a timer of systemd does it, not this program,
- when the phone is restarted during the trial,
- when it was started three times within ten minutes, with or without a trial: the third start is the original's, and `status` says so. The
  script counts, not the program, so this also holds for a program that cannot be loaded. If it never drew a picture, the original stays until
  `on` or another version of the package; if it did, until the phone starts the next time,
- when the program is gone and the file is not,
- with `sharan off`, also over `ssh`.

Settings are the ones that Sharan has today (dconf, `/apps/phone-home/*`), so pages, folders, theme, icons and weather places carry over both ways.

Up to version 0.2.0 the command was `sharan-home`. That name is still there as a link, because the start line of a phone that was switched on
with 0.2.0 names it; the program writes today's start line itself the first time it runs.

### The look in the phone's original apps

```
sharan skin on       # Sharan's look in the original Settings, dialogs and apps; the session starts again, open apps close
sharan skin off      # as they were
sharan skin status
```

It is off until somebody turns it on. The package holds no file of those apps, only our changes as recipes
(`/usr/share/sharan/recipes`): which parts of the phone's own files to take, and our lines between them. At its start the phone makes the
result from its own files (`/usr/libexec/sharan/sync`), checks the sum of every file it reads and shows the result over the originals for
the session. No file in `/usr` is changed. The recipes fit one version of Sailfish OS (`/usr/share/sharan/made-for`): on another one, or
when a single file differs, `skin on` says so and changes nothing, and a phone that was updated shows its apps as they are.

### Updates

The packages are signed with the key Sharan Packages (`D8D2 8B27 F264 CDA3 3D8D 4BF5 5DE6 1F3E EC94 8598`), whose public half is in the
package and on the website. Root's part of the updater (`/usr/libexec/sharan/helper`, asked through the units `sharan-do@`) fetches over
https only, and installs a package only if it is newer, has the sum that the list names and carries this key's signature.
After an update the home screen starts again by itself, when no package is being installed any more.

## What works

| Part | What it does |
|---|---|
| Launcher | pages, dock, folders, all apps with kinds and search, menu of an app, moving icons, removing apps, badges and music on icons, weather, calendar |
| Windows | start (also by D-Bus, with `invoker` and `sailjail`), swipe home, cards with live pictures, close, back, turning, the camera hole's strip |
| Lock screen | clock, notifications, music, code pad with the phone's own device lock, emergency calls, camera |
| Notifications | banner, list, actions, replies of the app, groups, on the lock screen as far as the phone's settings allow |
| Questions | choosing a Wi-Fi network, its password, the sign-in page of public networks, pairing Bluetooth devices, VPN sign-in |
| Controls | Wi-Fi, mobile data, Bluetooth, flight mode, hotspot, location, do not disturb, rotation, VPN, torch, brightness, volume, themes, battery saving, power off, restart |
| The rest | volume, USB mode, SIM code, shutdown, VPN sign-in, dark display, power key menu, 12 themes, wallpapers |

## What is missing

- A link that no installed app can open gives a short notice. The original offers a search in the store.
- Networks that ask for more than a password (company Wi-Fi with a user name and certificate) are set up in the settings.
- Ambiences, the events view with its feeds, the ringer silence on turning the phone over and the pulley gestures of the original are not there.
- Sharan's browser leaves its strip beside the camera hole to the home screen only when it finds the original's window class. It should also look
  for `SHARAN_FULL_SCREEN=1`, which this home screen sets for every program that it starts.

## Windows of other programs

A home screen is not alone: some questions come from programs of their own, which are started by D-Bus and draw their own window. This one shows
them above everything, above the lock screen where they ask for it. They stay the phone's own, also with this home screen, and are not part of it.

| Question | Who asks today | With Sharan Home |
|---|---|---|
| Wi-Fi network and password | `lipstick-connection-selector` | ours, over [connectionagent](https://github.com/sailfishos/connectionagent) |
| Bluetooth pairing | `lipstick-bluetooth-ui` | ours, over the agent interface of [BlueZ](https://github.com/bluez/bluez) |
| Permissions of an app | `lipstick-windowprompt` | the same program's window, see below |
| Security code for a setting, encryption | `lipstick-security-ui` | the same |
| Files received over Bluetooth | `lipstick-obex-ui` | the same |
| Android app questions | `lipstick-appsupport-ui` | the same |
| Calls | `voicecall-ui` | the same; a bar on the home screen leads back to a call |
| Alarms and reminders | `jolla-alarm-ui` | the same |
| Accounts | `jolla-signon-ui` | the same |
| Keyboard | `maliit-server` | the same open program, with Sharan's keyboard in it: see "The keyboard" |
| Volume, banners, USB mode, SIM code, power off, VPN sign-in, power key menu | the original home screen itself | ours |

The permission question stays the original on purpose. Who asks, [sailjail](https://github.com/sailfishos/sailjail), is open and says what it asks,
but the same D-Bus name also answers other questions of the system that are described nowhere. Whoever owns the name must answer them all, and a
wrong answer gives an app rights that nobody allowed.

The `lipstick-*` programs come in the original home screen's package. They are closed source, so they are named here and never copied. As long as
that package is installed (the phone's system requires it) they are there. Open replacements are work for later.

## The keyboard

`keyboard/` is Sharan's keyboard: a plugin in QML for [Maliit](https://github.com/sailfishos/maliit-framework), the open keyboard program of
Sailfish OS. It is written from nothing, and nothing of the keyboard that the phone came with is in it, read by it or changed by it.

```
sharan keyboard on        # Sharan's keyboard. "on" for the home screen switches it on as well
sharan keyboard off       # the original one, also with this home screen. "off" for the home screen switches it off as well
sharan keyboard status    # "status" alone says it in its second line
```

`keyboard off` is remembered (`~/.config/maliit.org/sharan-keyboard-off`): a later `on` for the home screen and an update leave the original keyboard
then, until `keyboard on`.

The keyboard program loads the plugins in the folders that its settings name, `~/.config/maliit.org/server.conf` of the phone's user. `keyboard on`
writes three lines there (`paths`, `onscreen\enabled`, `onscreen\active`) that name `/usr/share/sharan-home/keyboard/plugin`, and starts the
keyboard program again; `keyboard off`, and removing the package, take exactly these lines away. If our keyboard cannot be made, the file
that the keyboard program loads (`plugin/sharan-keyboard.qml`) loads the one keyboard that lies where the phone's own lies instead.

What it does: letters with what a held key offers, Shift for one letter and for all, two pages of signs, pads for numbers and phone numbers, keys
of their own for addresses, a globe key that goes through the layouts and shows their list when it is held, words above the keys (what completes
the begun word, what may come next, what was typed three times), correction on the space bar if it is switched on, with Backspace as the way
back, emoji in groups with a search by name and skin colors on a held one, the cursor under a finger that slides over the space bar, whole
words deleted by a slide on Backspace, a key that pastes, and a row of numbers if it is wanted. It lies at the lower edge of the app, also when
the app is turned, and has the colors of the home screen's theme. Settings has a page for all of it.

Where the keys are is arithmetic without Qt (`engine.js`), so `node keyboard/test.js` asks it of every layout; `words.js` runs in a thread of
its own; `Keyboard.qml` takes every finger in one area and decides what it means. What is typed goes to the app at once.

Everything it knows is made by `keyboard/data.py` from public sources, the same way for every layout: the layouts from the keyboards of the
[Unicode CLDR](https://cldr.unicode.org) 41 (a layout that cannot type every letter of its own language is left out), word lists from the
dictionaries of the Android Open Source Project's keyboard and, where it has none, counted from the sentences of
[Common Voice](https://commonvoice.mozilla.org) (a list is only made if it knows three of four words of sentences that were kept aside),
the emoji and their names from Unicode, their pictures drawn in advance from Noto Color Emoji, because this Qt draws no color fonts.
What somebody types is never written anywhere but into the phone's own settings (the words typed three times), and never from a field
that hides its text.

## The program's group

Like the original, the program runs with the group `privileged`, which can read the phone's contacts and messages. An app that starts it could
try to make it load code of the app. So the first thing it does (`src/guard.cpp`), before Qt, is to drop every variable and argument that names
a place to load code from: plugins, QML modules, libraries, graphics drivers. There is no exception for systemd, which sets none of them.
`check.py secure` tries it with and without the group. The remote control for the tests is not compiled into the packaged program, which the
same step verifies.

## Build and check

```
uv run tools/image.py       # once: the build image on a Linux machine with Docker ("ssh cachyos")
uv run check.py             # every check; exit code 0 only without a finding
uv run check.py package     # the rpm, into build/pictures; `uv run ../settings/package.py` first, for the Settings app in it
uv run check.py keyboard    # Sharan's keyboard in the keyboard program, tap by tap on the virtual screen: test/keys.py
uv run on_phone.py send     # a test copy for a real phone, then: story, typing (with the phone's own keyboard), keys (with ours), numbers
uv run keyboard/data.py     # only for new data: layouts, word lists, emoji and icons from their public sources
```

`check.py` runs in the image, which gets nothing but this folder (and the Settings app for the package): clang-format, the compilers (aarch64 and i486, `-Wall -Wextra -Wshadow -Werror`,
C++20), clang-tidy, clazy, cppcheck, rules of our own (text is only put together by {fmt}), qmllint, the unit tests of the scripts, the whole
interface in a virtual screen once plain and once with the address and undefined behavior sanitizers, the same scenes as in the Sharan package's own pictures (`compare.py` counts the pixels that differ), and the profile below. The pictures go
into `$OUT` or `build/pictures`.

## Numbers

Measured on 2026-12-13 with the test build, on the phone before the last changes of that day (dialogs of our own, the turned shade, softer
shadows), which were only measured emulated. On the phone it ran as a window over the running home screen, so its frames went through two
compositors. "Emulated" is the i486 build with everything drawn by the processor: only good for comparing one version with the next.

| | Jolla Phone (2026) | Emulated |
|---|---|---|
| From the start to the first page | 1.1 s | 0.46 s |
| Memory (PSS) | 73 MB | 224 MB, most of it the software OpenGL |
| Idle: wakeups, frames, processor | 2.5 per s, 0, 2 ms per s | 0.8 per s, 0, 0 ms per s |
| Turning pages: frames later than 25 ms, the longest | 1.5 of 100, 41 ms | 14 to 19 of 100, 100 ms |
| Pulling the shade: the same | 0.2 of 100, 28 ms | 1 to 3 of 100, 158 ms |
| Drawing one frame: pages, shade | 2.4 ms, 2.6 ms | 2 to 17 ms, 0.8 ms |
| Memory that an opened and closed app leaves behind | 1 kB | 2 kB |

`uv run check.py profile` and `uv run on_phone.py numbers` measure them again and print `METRIC` lines. `perf` says that 95 of 100 parts of the
emulated time are the drawing of pixels and less than one is Qt's or ours. The QML profiler says that all scripts together cost about 0.1 ms per
frame of a swipe. So nothing was left to make faster. The sanitizers and the test story found other things, which are fixed: the hidden USB
question took the taps on Search, the code pad asked the device lock before that knew it, and `on` did not reach systemd because
of the program's group.

## How it was tested

- `check.py`: all steps without a finding.
- In a virtual phone (the phone's system without a screen), with a version before 0.2.1: the package installs with nothing missing and leaves
  no file behind. Then `test/stand_in.cpp`, the same switch without an interface, was told to fail, hang, freeze and be kept. Since 0.2.1 the
  failed starts are counted by a script (`install/start`). With it the update from 0.2.0 was tried there (`phone/vm/test_update.py`): our
  home screen cannot draw in that machine, the original came back by itself, also after a restart, and `sharan off` worked.
- `../phone/package/upgrade.py`: the package's own scripts in a container with the phone's rpm and shell. The versions that people have are
  installed and switched on, then updated, switched off and removed; a home screen that fails; packages with a wrong or no signature.
- On a real phone, before the last changes, `on_phone.py story`: everything in `test/story.py` but the code of the device lock, with made-up apps, people and services.

## Licenses

Our code is MIT (`../LICENSE`). In the package: Figtree and Inter (SIL Open Font License 1.1), icons drawn after Tabler Icons (MIT),
{fmt} 11.2.0 (MIT, compiled in). The keyboard's data: layouts from the Unicode CLDR 41 keyboards (Unicode License), word lists from the
Android Open Source Project's LatinIME dictionaries (Apache-2.0) and from Common Voice (CC0-1.0), emoji lists and names from Unicode
(Unicode License v3), emoji pictures from Noto Color Emoji (SIL Open Font License 1.1). Their texts are in `licenses/` and in
`/usr/share/licenses/sharan-home`. The icons for other makers' apps (`known-*`) show their owners' trademarks and are not under MIT:
`licenses/NOTICE-App-Logos.txt`, and `NOTICE` beside `../LICENSE`.

Used from the phone, linked or loaded, never shipped. All are open:

| Package | For | License |
|---|---|---|
| lipstick-qt5 | compositor, windows, notifications, launcher list, USB mode, volume | LGPL 2.1 |
| qt5 (core, gui, declarative, wayland, dbus, feedback, positioning) | everything | LGPL 2.1 with exception, LGPL 3 |
| mlite-qt5 | settings (dconf), desktop files | LGPL 2.1 |
| nemo-qml-plugin-configuration-qt5, -notifications-qt5, -systemsettings, -alarms-qt5 | settings, notifications, display, alarms | BSD |
| nemo-qml-plugin-dbus-qt5, nemo-qml-plugin-devicelock | D-Bus, the lock code | BSD and LGPL 2.1 |
| libmce-qt5-declarative | battery, display state | BSD |
| connman-qt5-declarative | networks | Apache 2.0 |
| libqofono-qt5-declarative, libqofonoext-declarative | mobile network | LGPL 2.1 |
| kf5bluezqt-bluez5-declarative | Bluetooth | LGPL 2.1 or 3 |
| amber-qml-plugin-mpris | music | LGPL 2.1 |
| voicecall-qt5 | calls | Apache 2.0, GPL 2+, LGPL 2.1+, BSD by part |

Not used, because closed: Silica, the original home screen's files, `com.jolla.*` modules. `com.jolla.*` names in the source are names on the
D-Bus that other programs of the phone call.

## Not seen yet

Not looked at on a real phone with this as its home screen: the fingerprint reader, the power key and the display's sleep, real calls over the lock
screen, the alarm, the real networks and SIM cards, rotation by the sensor, how the windows of the table above look in it, the battery's use.
