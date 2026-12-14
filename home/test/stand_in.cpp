// The home screen without its screen, for the virtual phone: the same switch, see ../src/switch.h, and then only what systemd and
// others hear of it. The file "stand-in" in the runtime folder says what it does: fail, hang (before it is ready), freeze, keep,
// back. Told to end (SIGTERM), it ends as the home screen does: its event loop returns, and the switch hears of the stop.
#include "guard.h"
#include "switch.h"
#include "systemd.h"
#include "text.h"

#include <QCoreApplication>
#include <QDBusConnection>
#include <QFile>
#include <QTimer>
#include <csignal>
#include <unistd.h>

class Shell : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.phonehome.shell")

public slots:
    Q_SCRIPTABLE bool alive() { return true; }
};

namespace
{
QByteArray wish()
{
    QFile file(qt("{}/stand-in", qgetenv("XDG_RUNTIME_DIR").constData()));
    return file.open(QIODevice::ReadOnly) ? file.readAll().trimmed() : QByteArray();
}

[[noreturn]] void never()
{
    while (true)
        pause();
}

volatile std::sig_atomic_t told = 0; // to end
} // namespace

int main(int argc, char **argv)
{
    Guard::close(argc, argv);
    if (argc > 1 && argv[1][0] != '-')
        return Switch::command(argc, argv);
    const Switch::Start start(argc, argv);
    if (wish() == "fail")
        return 1;
    if (wish() == "hang")
        never();
    QCoreApplication app(argc, argv);
    Shell shell;
    QDBusConnection::sessionBus().registerObject(QStringLiteral("/"), &shell, QDBusConnection::ExportScriptableSlots);
    QDBusConnection::sessionBus().registerService(QStringLiteral("org.phonehome.shell"));
    if (!Systemd::say("READY=1"))
        fmt::print(stderr, "stand-in: systemd does not listen\n");
    Systemd::beat(&app);
    Systemd::up();
    fmt::print(stderr, "stand-in: ready, trial until {}\n", Switch::trialEnds());
    QTimer::singleShot(Switch::BOTH_UP, &app, &Switch::alone);
    QTimer::singleShot(Switch::SETTLED, &app, &Switch::settled);
    QTimer watch;
    std::signal(SIGTERM, [](int) { told = 1; });
    QObject::connect(&watch, &QTimer::timeout, &app, [] {
        if (told != 0)
            QCoreApplication::quit();
        if (wish() == "freeze")
            never();
        if (wish() == "keep")
            Switch::keep();
        if (wish() == "back")
            Switch::giveBack();
    });
    watch.start(300);
    const int code = QCoreApplication::exec();
    if (code == 0)
        Switch::stopped();
    return code;
}

#include "stand_in.moc"
