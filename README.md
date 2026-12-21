<div align="center">

<img src="design/sharan/icon-256.png" width="120" alt="Sharan">

# Sharan

### Sailfish OS, made simple.

A [home screen](home), [Settings](settings), [Browser](https://github.com/bdancer/sharan_browser), [Camera](https://github.com/bdancer/sharan_camera) and [Gallery](https://github.com/bdancer/sharan_gallery) for your phone.<br>
Your apps in front of you, and nothing to learn first.

<br>

<img src="design/readme/hero.png" width="880" alt="The home screen, the lock screen and quick controls">

[**Home Screen**](home)

</div>

<br>

## Everyday Things, Done Right

<div align="center">

**Weather, search and notifications.** The forecast is one tap away, search finds an app as you type, and what you missed waits behind one swipe.

<img src="design/readme/more.png" width="880" alt="The weather, the search and the notifications">

<br><br>

**Settings in one place.** Wi-Fi, display, sound, battery and the rest, with one search for all of it.

<img src="design/readme/settings.png" width="880" alt="Sharan Settings: battery, the first page, themes and wallpapers">

[**Settings**](settings)

<br><br>

**A keyboard of its own.** Words to choose from as you type, emoji with search, 56 layouts, and keys in the colors of your theme.

<img src="design/readme/keyboard.png" width="880" alt="A YouTube search, emoji in Google Translate and a Google search in Bulgarian, each with three words to choose from">

[**Keyboard**](home#the-keyboard)

<br><br>

**Its own Browser, Camera and Gallery.** The address bar is where your thumb is, the camera has manual controls, and your photos are sorted by day and by album.

<img src="design/readme/apps.png" width="880" alt="Sharan Gallery, Sharan Browser with the article about the carp, and Sharan Camera">

[**Gallery**](https://github.com/bdancer/sharan_gallery) &nbsp;·&nbsp; [**Browser**](https://github.com/bdancer/sharan_browser) &nbsp;·&nbsp; [**Camera**](https://github.com/bdancer/sharan_camera)

</div>

<br>

## Make It Yours

<div align="center">

**12 themes, one tap each.** Home screen, Settings and all Sharan apps change together, and every theme brings its own wallpapers.

<img src="design/readme/themes.png" width="880" alt="The theme chooser between a home screen in Gruvbox Dark and one with drawn icons">

<br><br>

<img src="design/readme/five.png" width="880" alt="The same home screen in Tokyo Night, Nord, Gruvbox Dark, Catppuccin Mocha and GitHub Light">

</div>

<br>

## Why You'll Like It

<table>
<tr>
<td width="33%" valign="top"><b>Easy from the First Minute</b><br>Swipe up to go home. Swipe down from the top right for controls, from the top left for notifications. If you have used an iPhone, it will feel familiar.</td>
<td width="33%" valign="top"><b>One Look Everywhere</b><br>Dialogs, volume, the PIN screen and all Sharan apps follow your theme.</td>
<td width="33%" valign="top"><b>12 Themes</b><br>Dark and light, each with four calm wallpapers to match.</td>
</tr>
<tr>
<td valign="top"><b>Made for This Screen</b><br>Nothing hides behind the camera, and the space beside it is put to use.</td>
<td valign="top"><b>Still Sailfish OS</b><br>Calls, alarms and security stay in the hands of the system itself.</td>
<td valign="top"><b>Easy to Undo</b><br>One command brings the original interface back.</td>
</tr>
</table>

## Try the Home Screen

The package is `sharan`, from the package source on [sailfish.bnblab.io](https://sailfish.bnblab.io/install.html#home). It brings the home screen and Settings. Installing only adds the Settings app. Then, in the phone's Terminal:

    sharan on              Sharan's home screen, and its keyboard with it, on trial for three minutes
    sharan off             the original home screen is back; Sharan's keyboard stays until "sharan keyboard off"
    sharan status          whether it is on
    sharan keyboard off    the original keyboard back while the home screen stays (on: Sharan's again); Sharan Settings has a switch too
    sharan skin on         Sharan's look in the phone's original apps (off: as they were); open apps close

All of them run as the phone's user, in the Terminal or over ssh, without `devel-su`. [What each one does](https://sailfish.bnblab.io/install.html#commands)

Tap **Keep** within the three minutes, or the original home screen comes back by itself. It also comes back when the new one doesn't start. Nothing of the original is changed or removed. [The first time](home/FIRST_TRY.md) has a list of what to look at, and [If Something Goes Wrong](https://sailfish.bnblab.io/install.html#help) has the ways back.

The skin is off until you turn it on. It is made for one exact version of Sailfish OS, now 5.2.0.23: on any other the command refuses and changes nothing.

## Where It Stands

Sharan is for Sailfish OS 5.2. It is tested on one phone only, the Jolla Phone (2026), and the home screen is in its first days of everyday use, so expect rough edges. The home screen with Settings, Browser, Camera and Gallery are on [sailfish.bnblab.io](https://sailfish.bnblab.io/), and each works without the others.

- Permission questions of apps, calls and alarms are still the phone's own, with their own look.
- Accounts, SIM PIN, backup, system updates and a few more open the phone's original Settings.
- Not checked on a real phone with this home screen yet: the fingerprint reader, calls over the lock screen, alarms, SIM cards and their code, and how much battery it uses. Company Wi-Fi needs more testing.
- The packages are signed with the key Sharan Packages (`D8D2 8B27 F264 CDA3 3D8D 4BF5 5DE6 1F3E EC94 8598`). Sharan's own updates check it before they install; `pkcon` does not. [How to check a package](https://sailfish.bnblab.io/install.html#check)
- English only.

Questions and faults: [the issues page](https://github.com/bdancer/sharan/issues).

## What Is Where

| Folder or repository | What it is |
|---|---|
| [home](home) | the home screen: C++ and QML on [Lipstick](https://github.com/sailfishos/lipstick), the open base of Sailfish OS's own home screen |
| [settings](settings) | the settings app, in Rust |
| [shared](shared) | what the apps share: the window and the drawing, the photo viewer, the library of photos |
| [phone](phone) | icons, wallpapers, the packages, and an older home screen made of changes to the phone's original one, without the original's files |
| [site](site) | the website |
| [sharan_browser](https://github.com/bdancer/sharan_browser), [sharan_camera](https://github.com/bdancer/sharan_camera), [sharan_gallery](https://github.com/bdancer/sharan_gallery) | the other apps |

Sharan is an independent project, not made or supported by the maker of Sailfish OS.

The home screen in the pictures was drawn by the program on a computer, the rest by the phone. Names, messages and weather are made up, the photos are samples from Unsplash, the article is from Wikipedia.

<div align="center">
<br>
<sub><i>Sharan</i> (шаран) is Bulgarian for carp.<br>Weather data by <a href="https://open-meteo.com">Open-Meteo</a>, CC BY 4.0.<br>Sharan is under the <a href="LICENSE">MIT License</a>. Fonts and icons have their own, beside their files. The icons for other makers' apps show their owners' trademarks and are not under it: <a href="NOTICE">NOTICE</a>.</sub>
</div>
