<div align="center">

<img src="install/settings.png" width="112" alt="The app's icon">

# Sharan Settings

### The phone's settings, in one place.

A settings app for Sailfish OS.<br>
Part of [Sharan](../README.md), in the package `sharan`.

</div>

Written from scratch in Rust. It talks to the phone's open services over D-Bus itself, and needs no closed package to run. It is at an early stage: one phone uses it since December 14, 2026.

## What Works

"Read" means that the page got its values from the real services of a Jolla Phone (2026) with Sailfish OS 5.2. "Changed" means that a change was tried there too. Everything else was changed only on the invented phone of the tests.

| Page | What it does | On the phone |
|---|---|---|
| Sharan | versions, updates, on and off | read |
| Theme and Wallpaper | theme, wallpaper and icon style with small pictures, icon position, shadows | read |
| Display | brightness, screen timeout, stay on, double tap to wake, rotation | read, brightness changed |
| Sound and Vibration | silent mode, volumes, vibration, ringtones and alerts that you hear as you choose | read, ring volume changed |
| Notifications | Do Not Disturb, notification light | read |
| Weather | cities with a search, units, where it is shown | read |
| Wi-Fi | join, password, hidden networks, forget, details | read |
| Airplane Mode, Wi-Fi Hotspot, Bluetooth, NFC | on and off, devices, pairing with and without a code, names | read |
| SIM Cards | carrier, signal, mobile data, roaming, preferred network type | read |
| VPN, USB, Location | on and off, modes | read |
| Battery | level, battery saver, charging limit | read |
| Storage | what is full, memory cards | read |
| Date and Time, Keyboards | network time, zone, format; Sharan's keyboard on and off, its layouts, what it does while typing | read |
| Device Lock | shows the state only | read |
| Apps | list with icons, permissions, size of the data, uninstall | read |
| About Phone | versions, memory, licenses | read |
| Gestures | Events from the left edge, the camera on the lock screen, flip to silence, hints | changed only on the invented phone |
| SIM PIN | the SIM lock on and off, a new PIN, the tries left | changed only on the invented phone |
| Emergency Alerts | on and off, the kinds of alerts of each SIM card | changed only on the invented phone |
| Certificates | the authorities that the phone trusts, with a search | changed only on the invented phone |
| Proxy | a proxy for all networks | changed only on the invented phone |
| On other pages | signing in to Wi-Fi with a username, access points and carriers, SIM cards on and off, formatting a card, IMEI, serial number and addresses on About Phone | changed only on the invented phone |

Search on the first page looks at the rows of all pages, and knows other words for them: "wlan" finds Wi-Fi. Text fields use the phone's own keyboard. Pages go back with a swipe and turn with the phone. Colors follow the Sharan theme at once. Whatever could cut you off or delete something asks first.

## What Opens the Original Page

These need closed parts of Sailfish OS, the security code, or rights that the sandbox doesn't give, so a row with an arrow to the upper right opens the phone's original Settings. Without that app the rows are not there.

- Accounts, Ambiences, Language and Region, Backup, Users, Developer Tools
- Encryption, Untrusted Software, System Updates, Android Apps, Data Usage, Reset Phone
- On other pages: the phone's name on networks, other ways to sign in to Wi-Fi, adding a VPN, services for location, the settings of the original keyboard, the security code with its time and the fingerprints, a SIM card that needs its PUK code, all settings of one app

Uninstalling an app stays here, but a closed service of the phone does it.

## Not There Yet

- The rows of the table that say "changed only on the invented phone" were never used on a real phone. The serial number may not show there: the sandbox hides the folder of the system that has it.
- Joining a network, pairing, the hotspot, Airplane Mode, mobile data, the VPN, uninstalling and every row that opens an original page were never tried on a real phone.
- Codes while pairing and the sound of the tones were only tried with services that the tests invent.
- A device that wants to pair by itself is still answered by the phone, not by this app.
- English only.

## What Goes Out

Only the search for a city: the letters you type go to [Open-Meteo](https://open-meteo.com), the same service that Sharan's home screen asks for the weather. Nothing about you or the phone goes with them, and nothing is asked before you type.

## The Sandbox

The app is made to run in Sailfish OS's sandbox. Wi-Fi, Bluetooth and time listen only to programs in the system's group `privileged`. The permission `Privileged` in `install/settings.desktop` gives that group and no rights of the system. The services that have no permission of their own (USB, VPN, sound profiles, fingerprints, the list of permissions) are named one by one in `install/sharan-settings.profile`. The sandbox has only a few files of /etc; the profile adds the folder of the certificates.

## Speed

Measured on the Jolla Phone with invented data: `uv run tools/phone.py build measure`. The numbers are from before the apps and wallpapers had pictures.

| What | Measured |
|---|---|
| Start to the first frame | 157 ms, middle of 7 |
| Memory of its own | 15 MB, 76 MB with the shared libraries while scrolling |
| Drawn while nothing happens | 0 frames in 10 s |
| Scrolling all 418 time zones | 0.7 ms of work per frame, 2.0 ms in the slowest 1 of 100 |
| New picture on the screen while scrolling | every 13.7 ms, 24 ms in the slowest 1 of 100 |

Most of the processor's time while scrolling goes to the graphics driver. Preparing text takes about a tenth.

In a container on a computer, which draws with its processor, `uv run check.py` measures the same things. Its numbers show what became slower, not how fast the phone is: first frame after 31 to 52 ms, 44 MB, 0 frames while nothing happens, 0.10 ms of work per frame.

## Build

You need [Rust](https://rustup.rs) with the phone's target and [uv](https://docs.astral.sh/uv/).

    uv run check.py         formatter, static analysis, licenses, tests, pictures of all pages, measurements
    uv run package.py       its files for the package `sharan`, see ../home
    uv run tools/phone.py   tests on a real phone, see the top of the file

`settings --demo` shows an invented phone and changes nothing on the real one. `src/demo.txt` is that phone, made by `tools/demo.py`. `settings --check` says which pages get their values from the real services, without saying the values. In the app's sandbox on the phone that is `sailjail -p sharan-settings.desktop -- /usr/bin/sharan-settings check`: the sandbox lets no option through.

| File | What is in it |
|---|---|
| `src/phone.rs` | the real and the invented phone |
| `src/pages.rs`, `src/pages/` | what is on each page |
| `src/act.rs` | what a tap does |
| `src/pictures.rs` | icons of the apps, small pictures of the wallpapers and icon styles |
| `src/web.rs` | the search for a city, with the phone's libcurl |
| `tools/looks.py` | makes `src/looks/` from Sharan's own wallpapers and icons |
| `src/app.rs` | the window |

The window, the rows, the keyboard and D-Bus are in [`shared/ui`](../shared/ui).

It is an independent project, not made or supported by the maker of Sailfish OS. It is under the [MIT License](../LICENSE). The font is Inter, under the SIL Open Font License. The icons are from Tabler, under the MIT License.
