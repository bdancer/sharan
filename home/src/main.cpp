// The home screen's program: Lipstick (the open library that is compositor, notifications and locking in one) with our interface.
#include "edges.h"
#include "guard.h"
#include "phone.h"
#include "pictures.h"
#include "questions.h"
#include "switch.h"
#include "systemd.h"
#include "text.h"
#ifdef HOME_TEST
#include "test.h"
#endif

#include <QDir>
#include <QFile>
#include <QQmlContext>
#include <QQmlEngine>
#include <QScreen>
#include <QStandardPaths>
#include <QTimer>
#include <array>
#include <csignal>
#include <cstdio>
#include <ctime>
#include <exception>
#include <execinfo.h>
#include <fcntl.h>
#include <homeapplication.h>
#include <homewindow.h>
#include <lipstickcompositor.h>
#include <lipstickqmlpath.h>

namespace
{
// The programs that are started from here are clients of this compositor, also where it is a client of another one itself
void dressChildren()
{
    qputenv("EGL_PLATFORM", "wayland");
    qputenv("QT_QPA_PLATFORM", "wayland");
    qputenv("QT_WAYLAND_DISABLE_WINDOWDECORATION", "1");
    qputenv("SHARAN_FULL_SCREEN", "1"); // a program that says X-Sharan-Full-Screen gets the camera hole's strip too
}

// The interface lies beside the program: /usr/bin and /usr/share/sharan-home, or the same two folders somewhere else in a test.
QString interfacePath()
{
    return QDir::cleanPath(qt("{}/../share/sharan-home", QCoreApplication::applicationDirPath()));
}

// A home screen that falls takes every open app with it and leaves nothing to read on a phone. So it notes where it fell:
// ~/.cache/sharan-home/crash.log, the signal, the time (seconds since 1970) and the calls that led there, the last few falls.
constexpr qint64 NOTES = 24000; // bytes that stay of the old ones
std::array<char, 512> crashLog{};

[[maybe_unused]] void fell(int sign)
{
    // only what may be called at such a moment: no memory is asked for
    std::array<void *, 64> calls{};
    const int depth = backtrace(calls.data(), int(calls.size()));
    std::array<char, 96> title{};
    const auto *end =
        fmt::format_to_n(title.begin(), title.size(), "\nsharan-home fell: signal {} at {}\n", sign, std::time(nullptr)).out;
    for (const int out : {open(crashLog.data(), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0600), STDERR_FILENO}) {
        if (out < 0 || write(out, title.data(), size_t(end - title.begin())) < 0)
            continue;
        backtrace_symbols_fd(calls.data(), depth, out);
        if (out != STDERR_FILENO)
            close(out);
    }
    std::signal(sign, SIG_DFL);
    std::raise(sign);
}

void noteCrashes()
{
    const QString folder = qt("{}/sharan-home", QStandardPaths::writableLocation(QStandardPaths::GenericCacheLocation));
    const QString name = qt("{}/crash.log", folder);
    const QByteArray path = QFile::encodeName(name);
    if (!QDir().mkpath(folder) || path.size() >= int(crashLog.size()))
        return;
    QFile old(name);
    if (old.size() > 2 * NOTES && old.open(QIODevice::ReadWrite) && old.seek(old.size() - NOTES)) {
        const QByteArray last = old.readAll();
        old.resize(0);
        old.write(last);
    }
    std::copy(path.cbegin(), path.cend(), crashLog.begin());
    backtrace(std::array<void *, 1>().data(), 1); // what it loads the first time is loaded now
#ifndef __SANITIZE_ADDRESS__                      // the sanitizer tells more about the same
    for (const int sign : {SIGSEGV, SIGBUS, SIGABRT, SIGFPE, SIGILL})
        std::signal(sign, fell);
#endif
}
} // namespace

int main(int argc, char **argv)
try {
    Guard::close(argc, argv);
    if (argc > 1 && qstrncmp(argv[1], "-", 1) != 0)
        return Switch::command(argc, argv);
    const Switch::Start start(argc, argv); // after failed starts the original home screen takes over here
    noteCrashes();
    QFile::remove(Systemd::upFile());

    HomeApplication app(argc, argv, QString());
    const QString qml = interfacePath();
    QmlPath::append(qml);

    // What is drawn asks for "phone" and "look" until its very end, also while the windows of the apps go: both stay until the
    // program is over. As things of this function they would be gone before the pages that still read them.
    static auto *const phone = new Phone;
    qmlRegisterType<Edges>("Sharan.Home", 1, 0, "Edges");
    qmlRegisterType<Networks>("Sharan.Home", 1, 0, "Networks");
    qmlRegisterType<Pairing>("Sharan.Home", 1, 0, "Pairing");
    app.engine()->addImageProvider(QStringLiteral("theme"), new ThemePictures);
    app.engine()->addImageProvider(QStringLiteral("round"), new RoundPictures);
    app.engine()->addImageProvider(QStringLiteral("tint"), new TintedPictures);
    app.engine()->rootContext()->setContextProperty(QStringLiteral("phone"), phone);

    QQmlComponent looks(app.engine(), QUrl::fromLocalFile(qt("{}/Look.qml", qml)));
    static QObject *const look = looks.create();
    if (look == nullptr) {
        fmt::print(stderr, "sharan-home: no look: {}\n", looks.errorString());
        return 1;
    }
    app.engine()->rootContext()->setContextProperty(QStringLiteral("look"), look);

    app.setCompositorPath(qt("{}/Compositor.qml", qml));
    if (LipstickCompositor::instance() == nullptr)
        return 1; // systemd starts it again, see switch.h
    dressChildren();
    app.setQmlPath(qt("{}/Home.qml", qml));
    if (app.mainWindowInstance()->hasErrors())
        return 1;
    app.mainWindowInstance()->showFullScreen();
    Systemd::beat(&app);
    auto *first = new QObject(&app); // until the first picture is on the screen
    QObject::connect(LipstickCompositor::instance(), &QQuickWindow::frameSwapped, first, [first] {
        Systemd::up();
        first->deleteLater();
    });
    QTimer::singleShot(Switch::BOTH_UP, &app, &Switch::alone);
    QTimer::singleShot(Switch::SETTLED, &app, &Switch::settled);

#ifdef HOME_TEST
    Test test;
#endif
    const int code = HomeApplication::exec();
    if (code == 0)
        Switch::stopped();
    return code;
} catch (const std::exception &e) {
    std::fputs(e.what(), stderr);
    return 1;
}
