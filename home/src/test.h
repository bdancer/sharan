#pragma once

#include <QElapsedTimer>
#include <QImage>
#include <QMutex>
#include <QObject>
#include <QTouchDevice>
#include <QVector>
#include <atomic>
#include <utility>
#include <vector>

// Only in test builds: fingers, pictures and questions over D-Bus, for test/run.py
class Test : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "local.HomeTest")

public:
    Test();

public slots:
    Q_SCRIPTABLE void swipe(double x0, double y0, double x1, double y1, int ms,
                            int hold); // in shares of the screen; hold: at the end
    Q_SCRIPTABLE bool busy() const { return m_busy; }
    Q_SCRIPTABLE void screen(bool on); // what mce tells on a phone
    Q_SCRIPTABLE bool shot(const QString &file);
    Q_SCRIPTABLE void film();                            // every frame from now on, a quarter as wide
    Q_SCRIPTABLE int cut(const QString &folder);         // no more: into <folder>/<number>-<ms>.png
    Q_SCRIPTABLE QString ask(const QString &expression); // answered by Compositor.qml
    Q_SCRIPTABLE QString where(const QString &word); // "x y" of the item that shows this text or drawing, "" when there is none
    Q_SCRIPTABLE QString
    frames(); // "count longest late drawn": since the last time; ms, late: more than 25 ms after the one before

private:
    void finger(Qt::TouchPointState state, const QPointF &at);
    void swapped();
    void expose();

    QTouchDevice *m_screen = new QTouchDevice; // Qt keeps what is registered with it, and takes it away at its own end
    bool m_busy = false;
    QElapsedTimer m_clock;
    QElapsedTimer m_drawing;
    QVector<qint64> m_gaps;
    QVector<qint64> m_drawn;
    QElapsedTimer m_filming;
    std::atomic<bool> m_rolling{false};
    QMutex m_lock;
    std::vector<std::pair<qint64, QImage>> m_film;
};
