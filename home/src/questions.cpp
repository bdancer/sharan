#include "questions.h"

#include "text.h"

#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusServiceWatcher>

namespace
{
const QString &bluez()
{
    static const QString name = QStringLiteral("org.bluez");
    return name;
}
const QString &agent()
{
    static const QString path = QStringLiteral("/org/sharan/home/agent");
    return path;
}
QString six(uint code)
{
    return qt("{:06}", code);
}
} // namespace

Networks::Networks(QObject *parent) : QObject(parent)
{
    // a line of its own: on the first one another object has the path "/"
    QDBusConnection bus = QDBusConnection::connectToBus(QDBusConnection::SessionBus, QStringLiteral("sharan-networks"));
    if (!bus.registerObject(QStringLiteral("/"), this,
                            QDBusConnection::ExportScriptableSlots | QDBusConnection::ExportScriptableSignals) ||
        bus.interface()->registerService(QStringLiteral("com.jolla.lipstick.ConnectionSelector"),
                                         QDBusConnectionInterface::QueueService) == // until the original lets go, see switch.h
            QDBusConnectionInterface::ServiceNotRegistered)
        fmt::print(stderr, "sharan-home: another program asks for networks: {}\n", bus.lastError().message());
}

Pairing::Pairing(QObject *parent) : QObject(parent)
{
    QDBusConnection bus = QDBusConnection::systemBus();
    bus.registerObject(agent(), this, QDBusConnection::ExportScriptableSlots);
    const auto *watcher = new QDBusServiceWatcher(bluez(), bus, QDBusServiceWatcher::WatchForOwnerChange, this);
    connect(watcher, &QDBusServiceWatcher::serviceRegistered, this, &Pairing::enroll);
    connect(watcher, &QDBusServiceWatcher::serviceUnregistered, this, &Pairing::Cancel);
    if (bus.interface()->isServiceRegistered(bluez()))
        enroll();
}

void Pairing::enroll()
{
    const QVariant path = QVariant::fromValue(QDBusObjectPath(agent()));
    const auto call = [](const QString &method, const QVariantList &arguments) {
        QDBusMessage message = QDBusMessage::createMethodCall(bluez(), QStringLiteral("/org/bluez"),
                                                              QStringLiteral("org.bluez.AgentManager1"), method);
        message.setArguments(arguments);
        QDBusConnection::systemBus().asyncCall(message);
    };
    call(QStringLiteral("RegisterAgent"), {path, QStringLiteral("KeyboardDisplay")});
    call(QStringLiteral("RequestDefaultAgent"), {path});
}

// Nobody but the Bluetooth service may put a question on the screen
bool Pairing::trusted() const
{
    if (message().service() == connection().interface()->serviceOwner(bluez()).value())
        return true;
    sendErrorReply(QStringLiteral("org.bluez.Error.Rejected"));
    return false;
}

void Pairing::ask(const QString &what, const QDBusObjectPath &device, const QString &code)
{
    if (!trusted())
        return;
    answer(false, {}); // a question that was still open
    setDelayedReply(true);
    m_waiting = message();
    emit asked(what, device.path(), code);
}

void Pairing::answer(bool yes, const QString &code)
{
    if (m_waiting.type() != QDBusMessage::MethodCallMessage)
        return;
    const QDBusMessage question = m_waiting;
    m_waiting = {};
    QDBusMessage reply = question.createErrorReply(QStringLiteral("org.bluez.Error.Rejected"), QStringLiteral("No"));
    if (yes && question.member() == QLatin1String("RequestPinCode"))
        reply = question.createReply(code);
    else if (yes && question.member() == QLatin1String("RequestPasskey"))
        reply = question.createReply(code.toUInt());
    else if (yes)
        reply = question.createReply();
    QDBusConnection::systemBus().send(reply);
}

void Pairing::Release()
{
    Cancel();
}

void Pairing::Cancel()
{
    m_waiting = {};
    emit over();
}

QString Pairing::RequestPinCode(const QDBusObjectPath &device)
{
    ask(QStringLiteral("pin"), device);
    return {};
}

uint Pairing::RequestPasskey(const QDBusObjectPath &device)
{
    ask(QStringLiteral("passkey"), device);
    return 0;
}

void Pairing::DisplayPinCode(const QDBusObjectPath &device, const QString &code)
{
    if (trusted())
        emit asked(QStringLiteral("type"), device.path(), code);
}

void Pairing::DisplayPasskey(const QDBusObjectPath &device, uint code, ushort typed)
{
    if (trusted() && typed == 0) // it comes again with every digit that was typed there
        emit asked(QStringLiteral("type"), device.path(), six(code));
}

void Pairing::RequestConfirmation(const QDBusObjectPath &device, uint code)
{
    ask(QStringLiteral("same"), device, six(code));
}

void Pairing::RequestAuthorization(const QDBusObjectPath &device)
{
    ask(QStringLiteral("pair"), device);
}

void Pairing::AuthorizeService(const QDBusObjectPath &device, const QString & /*service*/)
{
    ask(QStringLiteral("connect"), device);
}
