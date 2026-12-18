#include "phone.h"

#include "pictures.h"
#include "switch.h"
#include "text.h"

#include <MDConfItem>
#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QHash>
#include <QJsonArray>
#include <QJsonDocument>
#include <QProcess>
#include <QScreen>
#include <QStandardPaths>
#include <QWaylandSurface>
#include <QWaylandSurfaceItem>
#include <QWaylandSurfaceOp>
#include <notificationmanager.h>

namespace
{
// The phone's own description of its glass is written as lists in dconf: [[x,y,width,height],…]
QJsonArray list(std::string_view key)
{
    const QVariant value = MDConfItem(qt("/desktop/sailfish/silica/{}", key)).value();
    if (value.type() == QVariant::String)
        return QJsonDocument::fromJson(value.toString().toUtf8()).array();
    return QJsonArray::fromVariantList(value.toList());
}

int parentOf(int pid)
{
    QFile file(qt("/proc/{}/stat", pid));
    if (!file.open(QIODevice::ReadOnly))
        return 0;
    const QByteArray line = file.readAll(); // pid (name, which may have spaces) state parent …
    return line.mid(line.lastIndexOf(')') + 2).split(' ').value(1).toInt();
}

// Runs rpm without waiting; "then" gets its answer, empty when it failed
template <typename Then> void rpm(QObject *owner, const QStringList &arguments, const Then &then)
{
    auto *process = new QProcess(owner);
    QObject::connect(process, static_cast<void (QProcess::*)(int, QProcess::ExitStatus)>(&QProcess::finished), owner,
                     [process, then](int code, QProcess::ExitStatus) {
                         process->deleteLater();
                         then(code == 0 ? QString::fromUtf8(process->readAllStandardOutput()).trimmed() : QString());
                     });
    process->start(QStringLiteral("rpm"), arguments);
}
} // namespace

Phone::Phone(QObject *parent) : QObject(parent), m_size(QGuiApplication::primaryScreen()->size())
{
    const QJsonArray hole = list("cutouts").at(0).toArray();
    if (hole.size() == 4)
        m_cutout = QRect(hole.at(0).toInt(), hole.at(1).toInt(), hole.at(2).toInt(), hole.at(3).toInt());
    const QJsonArray corners = list("rounded_corners"); // [x, y, radius] from the top left one on, clockwise or not: in pairs
    for (int i = 0; i < corners.size(); i++) {
        int &place = i < 2 ? m_corner : m_cornerBelow;
        place = qMax(place, corners.at(i).toArray().at(2).toInt());
    }
}

QString Phone::data()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation);
}
QString Phone::pictures()
{
    return QStandardPaths::writableLocation(QStandardPaths::PicturesLocation);
}

QVariantList Phone::process(int pid)
{
    QVariantList found;
    const int own = int(QCoreApplication::applicationPid());
    for (int depth = 0; pid > 1 && pid != own && depth < 12; depth++, pid = parentOf(pid)) {
        QFile file(qt("/proc/{}/cmdline", pid));
        QStringList words;
        if (file.open(QIODevice::ReadOnly)) {
            const QList<QByteArray> line = file.readAll().split('\0');
            for (const QByteArray &word : line)
                words << QString::fromLocal8Bit(word);
        }
        found << QVariant(words);
    }
    return found;
}

void Phone::notificationsSeen(const QVariantList &ids)
{
    for (const QVariant &id : ids)
        NotificationManager::instance()->markNotificationDisplayed(id.toUInt());
}

QString Phone::newScreenshot()
{
    const QDir folder(qt("{}/Screenshots", pictures()));
    if (!folder.mkpath(QStringLiteral(".")))
        return {};
    return folder.filePath(QDateTime::currentDateTime().toString(QStringLiteral("'Screenshot_'yyyyMMdd_HHmmss'.png'")));
}

bool Phone::fillsTile(const QString &icon)
{
    static QHash<QString, bool> seen;
    if (icon.isEmpty())
        return false;
    if (const auto before = seen.constFind(icon); before != seen.cend())
        return *before;
    const bool fills = RoundPictures::fills(icon);
    // a program's own picture may be written after its desktop file, or changed: that one is looked at again next time
    if (fills || !icon.startsWith(QLatin1Char('/')))
        seen.insert(icon, fills);
    return fills;
}

bool Phone::close(QObject *window)
{
    auto *item = qobject_cast<QWaylandSurfaceItem *>(window);
    if (item == nullptr || item->surface() == nullptr)
        return false;
    QWaylandSurfaceOp op(QWaylandSurfaceOp::Close);
    return item->surface()->sendInterfaceOp(op);
}

double Phone::trialEnds()
{
    return double(Switch::trialEnds());
}

void Phone::keepHome(bool yes)
{
    if (yes)
        Switch::keep();
    else
        Switch::giveBack();
}

void Phone::askRemovable(const QString &desktopFile)
{
    if (!desktopFile.startsWith(QLatin1String("/usr/share/"))) { // an Android app's lies elsewhere
        emit known(desktopFile, true);
        return;
    }
    rpm(this, {QStringLiteral("-qf"), QStringLiteral("--qf"), QStringLiteral("%{NAME}"), desktopFile},
        [this, desktopFile](const QString &name) {
            if (name.isEmpty()) {
                emit known(desktopFile, false);
                return;
            }
            rpm(this, {QStringLiteral("-q"), QStringLiteral("--whatrequires"), name},
                [this, desktopFile](const QString &needing) { emit known(desktopFile, needing.isEmpty()); });
        });
}
