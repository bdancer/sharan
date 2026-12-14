# The first time on a real phone

One phone uses this home screen so far. Have a computer at hand
that reaches the phone with `ssh`, charge the phone to more than half, and don't do it while waiting for a call.

## 1. Install

With the package source of Sharan on the phone, in a terminal there or over `ssh`:

```
devel-su pkcon refresh force
devel-su pkcon install sharan
sharan status          # off, keyboard off, skin off
```

Nothing is different yet. If `pkcon` says that something is missing, stop here.

## 2. On

Open the `ssh` connection first and keep it. Then, as the phone's user, not as root:

```
sharan on
```

Open apps are closed, the screen is black for some seconds, and the home screen comes with the question "Keep This Home Screen?".
**Three minutes** run from here. Don't tap Keep before step 3 is through. When the time is over the original is back, and `sharan on` gives
the next three minutes.

## 3. Within the three minutes, in this order

1. The picture is there, sharp, and beside the camera hole nothing is cut off. Swipe between the pages.
2. Power key: the display goes off. Again: the lock screen. **Unlock with the code, then the same with the finger.** If neither works, wait.
3. Open Settings or another app, swipe up from the lower edge: back home. Open it again from the cards.
4. Type something in an app and in Search: the keyboard comes and the letters arrive. Again after the display was off.
5. Pull down from the left half of the upper edge (notifications) and from the right half (controls). Turn the torch on and off.
6. Ring the phone from another one: the call shows above the lock screen and can be taken.
7. Hold the power key: the menu with Power Off and Restart comes.

All good: run `sharan on` again if the time was too short, and tap **Keep**.

## 4. After Keep, without a hurry

1. Wi-Fi off and on; a network that the phone does not know, with its password; mobile data.
2. Pair a Bluetooth device.
3. An alarm in two minutes, with the display off.
4. An app that asks for a permission for the first time: the original's question shows above ours.
5. A video on its side, and the shade above it. The volume keys.
6. The USB cable in the computer: the question for the USB mode.
7. Android apps, if they are installed.
8. Restart the phone: this home screen comes again, and the SIM code can be typed.
9. The next morning: the battery compared with other nights.

## The way back

| What happened | What to do |
|---|---|
| It is just not good | Tap Go Back in the question, or `sharan off` |
| Black, frozen or no way to unlock, within the three minutes | Nothing: the original comes by itself when the time is over |
| The same, and no time to wait | `ssh` from the computer: `sharan off`. Takes about ten seconds |
| The same, without a computer | Keep the power key pressed until the phone goes off, and start it. A restart before Keep always starts the original |
| It ends again and again, or never comes up, also after Keep | Nothing: after two failed starts, a little more than two minutes at most, the original comes, and `sharan status` says so. It stays if this home screen never drew a picture; `sharan off` makes it last in every case |
| Frozen after Keep, but it did start | `ssh` from the computer: `sharan off`. A restart alone brings this home screen again, so don't tap Keep too early |
| `sharan off` says that something is wrong | `rm ~/.config/systemd/user/lipstick.service.d/50-sharan.conf; systemctl --user daemon-reload; systemctl --user restart lipstick.service` |
| Enough of it | `devel-su rpm -e sharan`: the original is back, nothing stays behind |

The trial, Go Back, Keep and the restart in the middle of a trial were tried in a virtual phone with an earlier version. The count of
failed starts is a script of its own since 0.2.1 (`/usr/libexec/sharan/start`): it was tried with the real package in a container that
stands in for the phone (`phone/package/upgrade.py`), and in the virtual phone under the phone's own systemd, where our home screen
cannot draw: the original came back by itself, also after a restart, and `sharan off` worked (`phone/vm/test_update.py`).

If something was wrong, this says why, before the next restart:

```
devel-su journalctl -b | grep -iE 'sharan|lipstick' | tail -100
```
