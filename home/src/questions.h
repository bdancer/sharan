#pragma once

#include <QDBusContext>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QObject>

// A program needs the internet: the person chooses a network, see Connect.qml. The names are those that connectionagent and
// nemo-qml-plugin-connectivity (both open) call.
class Networks : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "com.jolla.lipstick.ConnectionSelectorIf")

public:
    explicit Networks(QObject *parent = nullptr);

public slots:
    Q_SCRIPTABLE void openConnection(const QString &type) { emit asked(type); }
    Q_SCRIPTABLE void openConnectionNow(const QString &type) { emit asked(type); }
    Q_SCRIPTABLE void updatePassphraseForService(const QString &service) { emit passwordAsked(service); }

signals:
    void asked(const QString &type);
    void passwordAsked(const QString &service);
    Q_SCRIPTABLE void connectionSelectorClosed(bool connected);
};

// A Bluetooth device wants to pair or to connect, see Pair.qml: the agent of BlueZ for everything that no app began itself
class Pairing : public QObject, protected QDBusContext
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.bluez.Agent1")

public:
    explicit Pairing(QObject *parent = nullptr);
    Q_INVOKABLE void answer(bool yes, const QString &code);

public slots:
    Q_SCRIPTABLE void Release();
    Q_SCRIPTABLE void Cancel();
    Q_SCRIPTABLE QString RequestPinCode(const QDBusObjectPath &device);
    Q_SCRIPTABLE void DisplayPinCode(const QDBusObjectPath &device, const QString &code);
    Q_SCRIPTABLE uint RequestPasskey(const QDBusObjectPath &device);
    Q_SCRIPTABLE void DisplayPasskey(const QDBusObjectPath &device, uint code, ushort typed);
    Q_SCRIPTABLE void RequestConfirmation(const QDBusObjectPath &device, uint code);
    Q_SCRIPTABLE void RequestAuthorization(const QDBusObjectPath &device);
    Q_SCRIPTABLE void AuthorizeService(const QDBusObjectPath &device, const QString &service);

signals:
    // what: "pin" and "passkey" ask for a code, "same" for a yes when both show it, "type" shows one to type there, "pair",
    // "connect"
    void asked(const QString &what, const QString &device, const QString &code);
    void over();

private:
    static void enroll();
    bool trusted() const;
    void ask(const QString &what, const QDBusObjectPath &device, const QString &code = {});

    QDBusMessage m_waiting; // the call that is not answered yet
};
