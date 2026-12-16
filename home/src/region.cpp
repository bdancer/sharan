#include "region.h"

#include <QQuickItem>
#include <QQuickWindow>
#include <QRegion>
#include <numeric>
#include <qqml.h>

bool Region::set(QQuickItem *item, const QVariantList &rects) const
{
    QWindow *window = item ? item->window() : nullptr;
    const QRegion region = std::accumulate(rects.begin(), rects.end(), QRegion(), [](const QRegion &all, const QVariant &rect) {
        return all + rect.toRectF().toAlignedRect();
    });
    if (!window || region.isEmpty())
        return false;
    window->setProperty("MOUSE_REGION", region);
    window->setMask(region);
    return true;
}

void Module::registerTypes(const char *uri)
{
    qmlRegisterType<Region>(uri, 1, 0, "Region");
}
