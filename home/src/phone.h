#pragma once

#include <QObject>
#include <QRect>
#include <QVariant>

// What our interface has to know about this phone and can't ask from QML
class Phone : public QObject
{
    Q_OBJECT
    Q_PROPERTY(int width READ width CONSTANT)
    Q_PROPERTY(int height READ height CONSTANT)
    Q_PROPERTY(QRect cutout READ cutout CONSTANT) // the camera hole, with the phone held upright
    Q_PROPERTY(int corner READ corner CONSTANT)   // the round corners of the glass, at the top and at the bottom
    Q_PROPERTY(int cornerBelow READ cornerBelow CONSTANT)
    Q_PROPERTY(QString data READ data CONSTANT) // where programs keep the person's data
    Q_PROPERTY(QString pictures READ pictures CONSTANT)

public:
    explicit Phone(QObject *parent = nullptr);

    int width() const { return m_size.width(); }
    int height() const { return m_size.height(); }
    QRect cutout() const { return m_cutout; }
    int corner() const { return m_corner; }
    int cornerBelow() const { return m_cornerBelow; }
    static QString data();
    static QString pictures();

    // The command lines of a process and of those that started it, up to this program: which app a window belongs to, see
    // windows.js
    Q_INVOKABLE static QVariantList process(int pid);
    Q_INVOKABLE static void notificationsSeen(const QVariantList &ids);
    Q_INVOKABLE static QString newScreenshot();
    Q_INVOKABLE static bool fillsTile(const QString &icon); // see pictures.h
    // Asks a window to close. False when its program has no ear for that
    Q_INVOKABLE static bool close(QObject *window);
    // Whether an app can be uninstalled: nothing that is installed needs its package. The answer is known().
    Q_INVOKABLE void askRemovable(const QString &desktopFile);
    // The first minutes after "sharan-home on", see switch.h: when they end, in ms since 1970, or 0
    Q_INVOKABLE static double trialEnds();
    Q_INVOKABLE static void keepHome(bool yes);

signals:
    void known(const QString &desktopFile, bool removable);

private:
    QSize m_size;
    QRect m_cutout;
    int m_corner = 0;
    int m_cornerBelow = 0;
};
