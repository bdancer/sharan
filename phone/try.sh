#!/bin/sh
# Puts the new home screen, Settings, interface parts (for all of Jolla's apps), keyboard and font in place until the next reboot. Run as root on the phone:
#   devel-su sh /home/defaultuser/phone-home/release/try.sh          start using them
#   devel-su sh /home/defaultuser/phone-home/release/try.sh undo     back to Jolla's, without a reboot; after a reboot it gives apps their colors back
# Nothing on the system partition is changed: the files are copied to /run (memory) and laid over Jolla's folders.
# Install updates and apps after "undo": what they write into these folders would be gone with the next reboot.
unset ENV BASH_ENV
trap '' HUP PIPE        # the Terminal closes with the home screen, a connection may drop
FROM=/home/defaultuser/phone-home/release
TO=/run/phone-home
NEW=/run/phone-home-new
UNDER=/run/phone-home-under     # the system partition without what lies over it
HOME_UI=/usr/share/lipstick-jolla-home-qt5
LAYOUTS=/sailfish/text_input/enabled_layouts
U=$(id -u defaultuser)
ON=          # the home screen that runs is ours

user() { su defaultuser -s /bin/sh -c "export XDG_RUNTIME_DIR=/run/user/$U DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$U/dbus/user_bus_socket; $1"; }
now() { date +%s; }
# lines of "<our folder> <Jolla's folder>"
places() { cat $TO/places $FROM/places 2>/dev/null | sort -u; }
mounted() { grep -q " $HOME_UI " /proc/mounts; }
pid() { pgrep -f '^/usr/bin/lipstick ' | head -1; }       # its short name is changed by the graphics driver
keyboard() { user "systemctl --user show -p MainPID maliit-server" | sed -n 's/^MainPID=\([1-9][0-9]*\)$/\1/p'; }
# Is our home screen up and not frozen? Its own main thread has to answer, and says "true" when all its parts are there.
asked() { user "dbus-send --session --print-reply --reply-timeout=3000 --dest=org.phonehome.shell / org.phonehome.shell.alive" 2>/dev/null; }
answers() { asked | grep -q "boolean true"; }
missing() { asked | sed -n 's/.*string "\([a-z, ]*\)".*/, missing: \1/p'; }
# The display service knows every call, also one that rings
no_call() { dbus-send --system --print-reply --reply-timeout=3000 --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_call_state 2>/dev/null | grep -q '"none"'; }
free() { no_call || { echo "There is a call, or the phone doesn't say that there is none. Nothing changed: try again after it."; exit 1; }; }

# Also restarts the programs that were started in advance and hold the old interface parts. The Phone app ends its calls when it is asked to quit:
# it is only restarted by hand ("restart all"), when there is no call. The boosters by their names: they end with lipstick, and a pattern would not
# find those that have ended (the camera, email and the browser did not start then).
restart() { phone_app=; [ -n "$1" ] && no_call && phone_app=voicecall-ui-prestart; for p in jolla-settings lipstick-windowprompt lipstick-connection-selector lipstick-bluetooth-ui lipstick-obex-ui lipstick-appsupport-ui; do pkill -f "^/usr/bin/$p"; done; user "systemctl --user reset-failed lipstick maliit-server; systemctl --user --no-block restart lipstick maliit-server jolla-signon-ui lipstick-security-ui jolla-messages $phone_app \$(systemctl --user show -p Wants user-session.target | tr ' =' '\n\n' | grep '^booster-')"; }

# One more layout (its code) beside the ones of the keyboard that are on. The list as it was is kept in "layouts", until it is put back (not if it was changed since).
layout_add() {
    was=$(user "dconf read $LAYOUTS"); case "$was" in *"'$1.qml'"*) return;; esac
    [ -n "$was" ] && new="${was%]}, '$1.qml']" || new="['en.qml', '$1.qml']"
    user "echo \"$was\" > $FROM/layouts && dconf write $LAYOUTS \"$new\""
}
layouts_back() {
    [ -f $FROM/layouts ] || return 0
    was=$(user "cat $FROM/layouts"); is=$(user "dconf read $LAYOUTS")
    if [ -z "$was" ]; then [ "$is" = "['en.qml', 'ru.qml']" ] && user "dconf reset $LAYOUTS"
    elif [ "$is" = "${was%]}, 'ru.qml']" ]; then user "dconf write $LAYOUTS \"$was\""; fi
    user "rm -f $FROM/layouts"
}
# The colors of the ambience, which Dress.qml has kept: {"theirs":["#..","#..","#..","#..",0],"ours":[...]}. One that was changed since stays.
colors_back() {
    kept=$(user "dconf read /apps/phone-home/ambience")
    list() { echo "$kept" | sed -n "s/.*\"$1\":\[\([^]]*\)\].*/\1/p" | cut -d, -f$n | tr -cd '#0-9a-z'; }
    n=0
    for k in color/primary color/secondary color/highlight color/secondaryHighlight color_scheme; do
        n=$((n + 1)); t=$(list theirs); o=$(list ours); k=/desktop/jolla/theme/$k
        [ -n "$t" ] && [ -n "$o" ] || continue
        [ $n = 5 ] || { t="'$t'"; o="'$o'"; }
        [ "$(user "dconf read $k")" = "$o" ] && user "dconf write $k \"$t\""
    done
    user "for k in highlightDimmer highlightBackground error; do dconf reset /desktop/jolla/theme/color/\$k; done; dconf reset /apps/phone-home/ambience; dconf reset /apps/phone-home/colors"
}

# Takes our files away. They are deleted only when none of them lies over a folder any more.
off() {
    left=0
    for d in $(places | cut -d' ' -f2); do
        while grep -q " $d " /proc/mounts; do umount -l $d || { left=1; break; }; done
    done
    [ $left = 0 ] && rm -rf /run/phone-home
}
# Back to Jolla's, the one way for "undo", a failed start and the guard. The home screen is ended at once: a frozen one would keep the screen,
# and ours would put its colors on again. Works without a home screen of ours, too.
go_back() {
    mounted && ON=1
    off
    [ -n "$ON" ] && kill -9 $(pid) 2>/dev/null
    colors_back; layouts_back
    [ -n "$ON" ] && restart "$1"
}
# Only after going back, and written by the user, whose folder it is
log() { user "{ echo \"\$(date) $1\"; journalctl --user -n 150 --no-pager; } > $FROM/guard.log 2>&1"; }
fail() { go_back; log "$1: back to Jolla's"; exit 1; }

# The rest runs as a unit of its own (systemctl status phone-home), so nothing that ends the Terminal or the connection can end it.
# Puts the copied files in the place of the ones before, starts the home screen and waits for it. The one before takes seconds to end,
# and when it was ours too, it still answers.
switch() {
    mounted && ON=1         # from a start before: it has no files from here on
    off
    [ ! -e $TO ] && mv $NEW $TO || fail "the files before could not be taken away"
    while read n d; do mount --bind $TO/$n $d || fail "could not lay $n over $d"; done < $TO/places
    layout_add ru
    old=$(pid)
    restart all
    t=$(now)
    until [ "$(pid)" != "$old" ] && answers; do [ $(($(now) - t)) -lt 40 ] || { m=$(missing); fail "the home screen did not start within 40 seconds$m"; }; sleep 1; done
    # a keyboard with a mistake in it is started, but stays empty
    if journalctl _SYSTEMD_USER_UNIT=maliit-server.service --since "@$t" --no-pager 2>/dev/null | grep -qE 'qml:[0-9]+(:[0-9]+)?:? .*(unavailable|is not a type|is not installed|Syntax error|Expected token|non-existent property)'; then fail "the keyboard has a mistake"; fi
}
# Until a reboot or "undo": when our home screen ends, or doesn't answer four times in a row (frozen, about half a minute), or the keyboard
# crashes three times within ten minutes, Jolla's come back by themselves. Why is written to guard.log.
guard() {
    P=$(pid); K=$(keyboard); missed=0; crashes=0; first=0; n=0
    : > $TO/on              # now it is watched
    while sleep 3; mounted; do
        why=
        if [ ! -d "/proc/${P:-0}" ]; then why="the home screen ended"
        elif [ ! -d "/proc/${K:-0}" ]; then
            [ $(($(now) - first)) -gt 600 ] && { first=$(now); crashes=0; }
            crashes=$((crashes + 1)); K=$(keyboard)
            [ $crashes -lt 3 ] || why="the keyboard crashed three times"
        fi
        n=$(((n + 1) % 5))
        if [ -z "$why" ] && [ $((n && !missed)) = 0 ]; then        # every 15 seconds, after a missed answer at once
            if answers; then missed=0; else missed=$((missed + 1)); [ $missed -lt 4 ] || why="the home screen did not answer"; fi
        fi
        [ -n "$why" ] || continue
        mounted || break        # taken away in the meantime
        [ "$(systemctl is-system-running)" = stopping ] && break
        fail "$why"
    done
}

# Copies everything beside what is there now: Jolla's folder as it is on the system partition, then ours over it
copy() {
    rm -rf /run/phone-home-new
    mkdir -m 755 $NEW && cp $FROM/places $FROM/try.sh $NEW/ || return 1
    while read n d; do mkdir -p $NEW/$n && cp -dR $UNDER$d/. $NEW/$n/ && cp -r $FROM/$n/. $NEW/$n/ || return 1; done < $FROM/places
    chown -R root:root $NEW && chmod -R u=rwX,go=rX $NEW || return 1
    chcon -R --reference=$HOME_UI $NEW 2>/dev/null
    return 0
}
under() { mkdir -p $UNDER && mount --bind / $UNDER; }
under_off() { umount $UNDER && rmdir $UNDER; }
# Are the files of list $2 in folder $1 as they should be? Names the first that are not.
same() { (cd $1 && { r=$(sha256sum -c $2 2> /dev/null) || { echo "$r" | grep -v ': OK$' | head -3; false; }; }); }
start() {
    free
    same $FROM $FROM/ours || { echo "These files did not arrive completely. Nothing changed."; exit 1; }
    rpm -q $(cat $FROM/versions) > /dev/null || { echo "Jolla's home screen or apps have been updated since this was built. Nothing changed."; exit 1; }
    under || { echo "Could not look at the system partition. Nothing changed."; exit 1; }
    same $UNDER $FROM/stock || { under_off; echo "These files of Jolla's are not the ones this was built from. Nothing changed."; exit 1; }
    copy || { under_off; rm -rf /run/phone-home-new; echo "Could not copy. Nothing changed."; exit 1; }
    under_off
    free
    systemctl stop phone-home 2>/dev/null; systemctl reset-failed phone-home 2>/dev/null
    rm -f $TO/on
    systemd-run --unit=phone-home /bin/sh $NEW/try.sh run > /dev/null 2>&1 || { echo "Could not start."; mounted && go_back; rm -rf /run/phone-home-new; exit 1; }
    echo "Starting the new home screen..."
    while sleep 1; systemctl is-active phone-home > /dev/null; do
        [ -f $TO/on ] && { echo "The new home screen is running. A reboot brings Jolla's back; so does a crash or a freeze."; exit 0; }
    done
    echo "It did not start: Jolla's is back. Why is in $FROM/guard.log"
    exit 1
}

[ "$(id -u)" = 0 ] || { echo "Run this with devel-su."; exit 1; }
case "$1" in
    run) switch; guard;;
    undo) free; systemctl stop phone-home 2>/dev/null; go_back all; echo "Back to Jolla's home screen.";;
    "") start;;
    *) echo "try.sh, or try.sh undo"; exit 1;;
esac
