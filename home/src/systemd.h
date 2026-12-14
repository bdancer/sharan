#pragma once

#include "text.h"

#include <QByteArray>
#include <QFile>
#include <QObject>
#include <QTimer>
#include <algorithm>
#include <cstddef>
#include <string_view>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

// What the phone hears of the home screen besides "ready", which Lipstick says itself: that it still lives, when systemd has a
// watchdog for it, and that it has drawn its first picture, for the start line that counts failed starts. No watchdog is set
// today: one in the service's settings would also end the original home screen, which never answers it.
namespace Systemd
{
inline bool say(std::string_view words)
{
    const QByteArray path = qgetenv("NOTIFY_SOCKET");
    if (path.isEmpty())
        return false;
    sockaddr_un to{};
    to.sun_family = AF_UNIX;
    std::copy_n(path.constData(), std::min<int>(path.size(), sizeof(to.sun_path) - 1), to.sun_path);
    if (to.sun_path[0] == '@')
        to.sun_path[0] = 0;
    const int line = socket(AF_UNIX, SOCK_DGRAM | SOCK_CLOEXEC, 0);
    const socklen_t size = socklen_t(offsetof(sockaddr_un, sun_path)) + socklen_t(path.size());
    // never waits: who does not listen must not stop the home screen
    const bool heard = sendto(line, words.data(), words.size(), MSG_DONTWAIT, reinterpret_cast<const sockaddr *>(&to), size) >= 0;
    close(line);
    return heard;
}

// "I live", twice in the time a watchdog allows, from the thread that draws and answers: one that hangs says nothing more
inline void beat(QObject *owner)
{
    const int every = int(qgetenv("WATCHDOG_USEC").toLongLong() / 2000);
    if (every <= 0)
        return;
    auto *clock = new QTimer(owner);
    QObject::connect(clock, &QTimer::timeout, owner, [] { say("WATCHDOG=1"); });
    clock->start(every);
}

// $XDG_RUNTIME_DIR/sharan-home.up holds the number of the process that came as far as its first picture, the moment at which
// Lipstick says "ready". A home screen that starts takes the file of the one before away.
inline QString upFile()
{
    return qt("{}/sharan-home.up", qgetenv("XDG_RUNTIME_DIR").constData());
}

inline void up()
{
    QFile file(upFile());
    if (file.open(QIODevice::WriteOnly))
        file.write(qt("{}\n", getpid()).toUtf8());
}
} // namespace Systemd
