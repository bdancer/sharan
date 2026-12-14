#pragma once

#include <QElapsedTimer>
#include <QObject>
#include <QPointF>

class QTouchEvent;

// Swipes from the top and the bottom edge, over whatever lies there. The window below gets the touch as always until it is clear
// that it is such a swipe; then it hears that its touch was canceled.
class Edges : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool top MEMBER m_top NOTIFY changed)
    Q_PROPERTY(bool bottom MEMBER m_bottom NOTIFY changed)
    Q_PROPERTY(qreal reach MEMBER m_reach NOTIFY changed)         // how far from the edge a swipe may begin
    Q_PROPERTY(qreal threshold MEMBER m_threshold NOTIFY changed) // how long it is before it counts
    Q_PROPERTY(int angle MEMBER m_angle NOTIFY changed)           // of the window in front: its edges count, not the glass's
    Q_PROPERTY(bool pulling READ pulling NOTIFY pullingChanged)

public:
    explicit Edges(QObject *parent = nullptr);
    bool pulling() const { return m_state == Pulling; }
    bool eventFilter(QObject *object, QEvent *event) override;

signals:
    void changed();
    void pullingChanged();
    void pulled(bool fromTop, qreal x);                                 // x: where it began, 0 to 1
    void moved(bool fromTop, qreal way);                                // away from the edge
    void released(bool fromTop, qreal way, qreal speed, bool canceled); // speed: per ms

private:
    enum State : quint8 { Idle, Watching, Pulling };

    bool touch(QObject *window, QTouchEvent *event);
    void begin(const QPointF &at);
    void follow(const QPointF &at);
    void finish(bool canceled);
    void become(State state);
    QPointF turned(const QPointF &at) const;

    bool m_top = false;
    bool m_bottom = false;
    qreal m_reach = 0;
    qreal m_threshold = 0;
    int m_angle = 0;
    State m_state = Idle;
    bool m_fromTop = false;
    QPointF m_start;
    qreal m_way = 0;
    qreal m_speed = 0;
    QElapsedTimer m_clock;
};
