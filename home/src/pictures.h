#pragma once

#include <QQuickImageProvider>

// image://theme/<name>: an icon of an app or of the system, by its name or its path
class ThemePictures : public QQuickImageProvider
{
public:
    ThemePictures() : QQuickImageProvider(Image, ForceAsynchronousImageLoading) {}
    QImage requestImage(const QString &id, QSize *size, const QSize &wanted) override;
};

// image://round/<name>: the same in the shape of our tiles, for an icon that fills() one
class RoundPictures : public QQuickImageProvider
{
public:
    RoundPictures() : QQuickImageProvider(Image, ForceAsynchronousImageLoading) {}
    QImage requestImage(const QString &id, QSize *size, const QSize &wanted) override;
    // Whether nothing of a plate behind this icon would be seen if it was as large as the plate
    static bool fills(const QString &id);
};

// image://tint/<aarrggbb>/<path>: a line drawing in one color
class TintedPictures : public QQuickImageProvider
{
public:
    TintedPictures() : QQuickImageProvider(Image) {}
    QImage requestImage(const QString &id, QSize *size, const QSize &wanted) override;
};
