#include "edges.h"

#include <QGuiApplication>
#include <QTouchEvent>
#include <lipstickcompositor.h>

Edges::Edges(QObject *parent) : QObject(parent)
{
    // On the program and not on the window: Lipstick's windows have a filter there which keeps the movements to itself
    qApp->installEventFilter(this);
}

bool Edges::eventFilter(QObject *object, QEvent *event)
{
    switch (event->type()) {
    case QEvent::TouchBegin:
    case QEvent::TouchUpdate:
    case QEvent::TouchEnd:
        return object == LipstickCompositor::instance() && touch(object, static_cast<QTouchEvent *>(event));
    case QEvent::TouchCancel:
        if (object == LipstickCompositor::instance() && m_state == Pulling && event->spontaneous())
            finish(true);
        return false;
    default:
        return false;
    }
}

bool Edges::touch(QObject *window, QTouchEvent *event)
{
    const auto &points = event->touchPoints();
    if (points.isEmpty())
        return false;
    const QPointF at = turned(points.first().pos());
    if (event->type() == QEvent::TouchBegin) {
        begin(at);
        return false;
    }
    if (m_state == Idle)
        return false;
    if (m_state == Watching) {
        const QPointF d = at - m_start;
        const qreal way = m_fromTop ? d.y() : -d.y();
        if (points.size() > 1 || event->type() == QEvent::TouchEnd || qAbs(d.x()) > m_threshold || way < -m_threshold) {
            become(Idle);
            return false;
        }
        if (way < m_threshold || way < qAbs(d.x()))
            return false;
        QTouchEvent cancel(QEvent::TouchCancel, event->device());
        QCoreApplication::sendEvent(window, &cancel);
        become(Pulling);
        const bool sideways = m_angle % 180 != 0;
        const auto *screen = LipstickCompositor::instance();
        emit pulled(m_fromTop, m_start.x() / qMax(1, sideways ? screen->height() : screen->width()));
    }
    follow(at);
    if (event->type() == QEvent::TouchEnd)
        finish(false);
    return true;
}

void Edges::begin(const QPointF &at)
{
    if (m_state == Pulling)
        finish(true);
    const auto *screen = LipstickCompositor::instance();
    const qreal height = m_angle % 180 != 0 ? screen->width() : screen->height();
    const bool fromTop = m_top && at.y() < m_reach;
    const bool fromBottom = m_bottom && at.y() > height - m_reach;
    m_fromTop = fromTop;
    m_start = at;
    m_way = m_speed = 0;
    m_clock.start();
    become(fromTop || fromBottom ? Watching : Idle);
}

void Edges::follow(const QPointF &at)
{
    const qreal way = m_fromTop ? at.y() - m_start.y() : m_start.y() - at.y();
    const qint64 ms = m_clock.restart();
    if (ms > 0)
        m_speed = .4 * m_speed + .6 * (way - m_way) / qreal(ms);
    m_way = way;
    emit moved(m_fromTop, qMax<qreal>(0, way));
}

void Edges::finish(bool canceled)
{
    const bool resting = m_clock.elapsed() > 100; // the finger stood still before it was lifted
    become(Idle);
    emit released(m_fromTop, qMax<qreal>(0, m_way), resting ? 0 : m_speed, canceled);
}

void Edges::become(State state)
{
    const bool was = pulling();
    m_state = state;
    if (was != pulling())
        emit pullingChanged();
}

QPointF Edges::turned(const QPointF &at) const
{
    const auto *screen = LipstickCompositor::instance();
    switch (m_angle) {
    case 90:
        return {at.y(), screen->width() - at.x()};
    case 180:
        return {screen->width() - at.x(), screen->height() - at.y()};
    case 270:
        return {screen->height() - at.y(), at.x()};
    default:
        return at;
    }
}
