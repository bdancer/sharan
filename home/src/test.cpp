#include "test.h"

#include "text.h"

#include <QDBusConnection>
#include <QDir>
#include <QOpenGLContext>
#include <QOpenGLExtraFunctions>
#include <QOpenGLFramebufferObject>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQmlExpression>
#include <QQuickItem>
#include <QTimer>
#include <algorithm>
#include <homeapplication.h>
#include <lipstickcompositor.h>
#include <qpa/qwindowsysteminterface.h>

namespace
{
// The uppermost item that is seen and shows this word
QPointF middleOf(const QQuickItem &item, const QString &word, const QRectF &screen)
{
    if (!item.isVisible() || item.opacity() < .1)
        return {};
    QPointF uppermost;
    const auto children = item.childItems();
    for (const QQuickItem *child : children) {
        const QPointF found = middleOf(*child, word, screen);
        if (!found.isNull())
            uppermost = found;
    }
    if (!uppermost.isNull())
        return uppermost;
    if (item.property("text").toString() != word && item.property("name").toString() != word)
        return {};
    const QPointF middle = item.mapToScene(QPointF(item.width() / 2, item.height() / 2));
    return screen.contains(middle) ? middle : QPointF();
}
} // namespace

Test::Test()
{
    m_screen->setType(QTouchDevice::TouchScreen);
    m_screen->setCapabilities(QTouchDevice::Position | QTouchDevice::Area);
    QWindowSystemInterface::registerTouchDevice(m_screen);
    const auto *window = LipstickCompositor::instance();
    connect(window, &QQuickWindow::beforeSynchronizing, this, [this] { m_drawing.start(); }, Qt::DirectConnection);
    connect(
        window, &QQuickWindow::afterRendering, this,
        [this] {
            m_drawn << m_drawing.nsecsElapsed() / 1000;
            if (m_rolling)
                expose();
        },
        Qt::DirectConnection);
    connect(window, &QQuickWindow::frameSwapped, this, &Test::swapped);
    QDBusConnection::sessionBus().registerObject(QStringLiteral("/test"), this, QDBusConnection::ExportScriptableSlots);
    QTimer::singleShot(100, this, [this] { screen(true); });
    QDBusConnection::sessionBus().registerService(QStringLiteral("local.HomeTest"));
}

void Test::swapped()
{
    if (m_clock.isValid())
        m_gaps << m_clock.restart();
    else
        m_clock.start();
}

QString Test::frames()
{
    const auto late = std::count_if(m_gaps.cbegin(), m_gaps.cend(), [](qint64 ms) { return ms > 25; });
    const qint64 longest = m_gaps.isEmpty() ? 0 : *std::max_element(m_gaps.cbegin(), m_gaps.cend());
    std::sort(m_drawn.begin(), m_drawn.end());
    const double drawn = m_drawn.isEmpty() ? 0 : double(m_drawn.at(m_drawn.size() / 2)) / 1000;
    QString said = qt("{} {} {} {:.2f}", m_gaps.size(), longest, late, drawn);
    m_gaps.clear();
    m_drawn.clear();
    m_clock.invalidate();
    return said;
}

void Test::finger(Qt::TouchPointState state, const QPointF &at)
{
    auto *window = LipstickCompositor::instance();
    QWindowSystemInterface::TouchPoint point;
    point.id = 1;
    point.state = state;
    point.pressure = state == Qt::TouchPointReleased ? 0 : 1;
    point.area = QRectF(at.x() * window->width() - 4, at.y() * window->height() - 4, 8, 8);
    QWindowSystemInterface::handleTouchEvent(window, m_screen, {point});
}

void Test::swipe(double x0, double y0, double x1, double y1, int ms, int hold)
{
    const QPointF from(x0, y0);
    const QPointF to(x1, y1);
    m_busy = true;
    finger(Qt::TouchPointPressed, from);
    auto *steps = new QTimer(this);
    auto *clock = new QElapsedTimer;
    clock->start();
    connect(steps, &QTimer::timeout, this, [this, steps, clock, from, to, ms, hold] {
        const qint64 now = clock->elapsed();
        if (now < ms + hold) {
            if (from != to && now < ms + 20)
                finger(Qt::TouchPointMoved, from + (to - from) * qMin(1., double(now) / qMax(1, ms)));
            return;
        }
        finger(Qt::TouchPointReleased, to);
        steps->deleteLater();
        delete clock;
        m_busy = false;
    });
    steps->start(8);
}

void Test::screen(bool on)
{
    LipstickCompositor::instance()->setUpdatesEnabled(on);
}

bool Test::shot(const QString &file)
{
    auto *window = LipstickCompositor::instance();
    return window->isVisible() && window->grabWindow().convertToFormat(QImage::Format_RGB32).save(file);
}

void Test::film()
{
    const QMutexLocker locked(&m_lock);
    m_film.clear();
    m_filming.start();
    m_rolling = true;
}

// In the thread that draws
void Test::expose()
{
    const QSize full = LipstickCompositor::instance()->size();
    const QSize small = full / 4;
    auto *gl = QOpenGLContext::currentContext()->extraFunctions();
    QOpenGLFramebufferObject picture(small);
    gl->glBindFramebuffer(GL_READ_FRAMEBUFFER, QOpenGLContext::currentContext()->defaultFramebufferObject());
    gl->glBindFramebuffer(GL_DRAW_FRAMEBUFFER, picture.handle());
    gl->glBlitFramebuffer(0, 0, full.width(), full.height(), 0, 0, small.width(), small.height(), GL_COLOR_BUFFER_BIT, GL_LINEAR);
    QImage frame(small, QImage::Format_RGBX8888);
    gl->glBindFramebuffer(GL_FRAMEBUFFER, picture.handle());
    gl->glReadPixels(0, 0, small.width(), small.height(), GL_RGBA, GL_UNSIGNED_BYTE, frame.bits());
    gl->glBindFramebuffer(GL_FRAMEBUFFER, QOpenGLContext::currentContext()->defaultFramebufferObject());
    const QMutexLocker locked(&m_lock);
    m_film.emplace_back(m_filming.elapsed(), std::move(frame));
}

int Test::cut(const QString &folder)
{
    m_rolling = false;
    const QMutexLocker locked(&m_lock);
    QDir().mkpath(folder);
    int number = 0;
    for (const auto &[ms, frame] : m_film)
        frame.mirrored().convertToFormat(QImage::Format_RGB32).save(qt("{}/{:04}-{:05}.png", folder, number++, ms));
    m_film.clear();
    return number;
}

QString Test::where(const QString &word)
{
    const auto *window = LipstickCompositor::instance();
    const QPointF at = middleOf(*window->contentItem(), word, QRectF(0, 0, window->width(), window->height()));
    return at.isNull() ? QString() : qt("{} {}", at.x() / window->width(), at.y() / window->height());
}

QString Test::ask(const QString &expression)
{
    auto *root = LipstickCompositor::instance();
    QQmlExpression question(QQmlEngine::contextForObject(root), root, expression);
    bool undefined = false;
    const QVariant answer = question.evaluate(&undefined);
    if (question.hasError())
        return qt("error: {}", question.error().toString());
    return undefined ? QStringLiteral("undefined") : answer.toString();
}
