#include "pictures.h"

#include "text.h"

#include <MDConfItem>
#include <QColor>
#include <QImageReader>
#include <QPainter>
#include <algorithm>
#include <array>
#include <iterator>
#include <string>
#include <unistd.h>
#include <vector>

namespace
{
constexpr double CURVE = 17. / 62; // of a tile's corners, see Look.qml

QImage tinted(QImage image, const QColor &color)
{
    if (image.isNull() || !color.isValid())
        return image;
    image = image.convertToFormat(QImage::Format_ARGB32_Premultiplied);
    QPainter painter(&image);
    painter.setCompositionMode(QPainter::CompositionMode_SourceIn);
    painter.fillRect(image.rect(), color);
    return image;
}

QImage read(std::string_view path, const QSize &wanted)
{
    QImageReader reader(qt(path));
    const QSize real = reader.size();
    if (real.isValid() && wanted.width() > 0 && (wanted.width() < real.width() || path.ends_with(".svg")))
        reader.setScaledSize(real.scaled(wanted.width(), qMax(wanted.width(), wanted.height()), Qt::KeepAspectRatio));
    return reader.read();
}

// The folders with icons, the best size for "wanted" first
std::vector<std::string> folders(int wanted)
{
    std::vector<std::string> list;
    const QString theme =
        MDConfItem(QStringLiteral("/desktop/sailfish/silica/theme_icon_subdir")).value(QStringLiteral("z1.5")).toString();
    for (const std::string_view kind : {"icons", "icons-monochrome"})
        list.push_back(fmt::format("/usr/share/themes/sailfish-default/silica/{}/{}", theme, kind));
    constexpr std::array sizes{86, 108, 128, 172, 256, 512};
    const auto *const enough = std::lower_bound(sizes.begin(), sizes.end(), wanted);
    const auto add = [&list](int size) { list.push_back(fmt::format("/usr/share/icons/hicolor/{0}x{0}/apps", size)); };
    std::for_each(enough, sizes.end(), add);
    std::for_each(std::make_reverse_iterator(enough), sizes.rend(), add);
    list.emplace_back("/usr/share/icons/hicolor/scalable/apps");
    list.emplace_back("/usr/share/pixmaps");
    return list;
}

std::string find(std::string_view name, int wanted)
{
    constexpr std::string_view url = "file://";
    if (name.starts_with(url)) // a picture of its own, as some programs name it
        name.remove_prefix(url.size());
    if (name.starts_with('/'))
        return std::string(name);
    for (const std::string &folder : folders(wanted)) {
        for (const std::string_view ending : {"png", "svg"}) {
            std::string path = fmt::format("{}/{}.{}", folder, name, ending);
            if (access(path.c_str(), R_OK) == 0)
                return path;
        }
    }
    return {};
}
} // namespace

QImage ThemePictures::requestImage(const QString &id, QSize *size, const QSize &wanted)
{
    const std::string words = id.toStdString(); // name?color
    const std::string_view all = words;
    const size_t mark = all.find('?');
    const std::string path = find(all.substr(0, mark), wanted.width());
    const QColor color = mark == std::string_view::npos ? QColor() : QColor(qt(all.substr(mark + 1)));
    QImage image = path.empty() ? QImage() : tinted(read(path, wanted), color);
    if (size != nullptr)
        *size = image.size();
    return image;
}

QImage RoundPictures::requestImage(const QString &id, QSize *size, const QSize &wanted)
{
    const QImage image = read(find(id.toStdString(), wanted.width()), wanted);
    QImage round(image.size(), QImage::Format_ARGB32_Premultiplied);
    round.fill(Qt::transparent);
    if (!image.isNull()) {
        QPainter painter(&round);
        painter.setRenderHint(QPainter::Antialiasing);
        painter.setPen(Qt::NoPen);
        painter.setBrush(image);
        painter.drawRoundedRect(round.rect(), CURVE * image.width(), CURVE * image.height());
    }
    if (size != nullptr)
        *size = round.size();
    return round;
}

bool RoundPictures::fills(const QString &id)
{
    constexpr int SIDE = 62;
    const std::string path = find(id.toStdString(), SIDE);
    const QImage image = path.empty() ? QImage() : read(path, {SIDE, SIDE});
    if (image.width() != image.height() || image.width() < SIDE)
        return false;
    // the middles of the sides, and the corners of our shape: there its curve is this far from the side
    constexpr int INSIDE = int(SIDE * CURVE * .293) + 2;
    const std::array places{QPoint(SIDE / 2, 1), QPoint(1, SIDE / 2), QPoint(INSIDE, INSIDE), QPoint(SIDE - 1 - INSIDE, INSIDE)};
    return std::all_of(places.begin(), places.end(), [&image](const QPoint &at) {
        constexpr int SOLID = 240;
        const QPoint other(image.width() - 1 - at.x(), image.height() - 1 - at.y());
        return qAlpha(image.pixel(at)) > SOLID && qAlpha(image.pixel(other)) > SOLID;
    });
}

QImage TintedPictures::requestImage(const QString &id, QSize *size, const QSize &wanted)
{
    const std::string words = id.toStdString(); // color/path
    const std::string_view all = words;
    const size_t slash = std::min(all.find('/'), all.size());
    QImage image = tinted(read(all.substr(slash), wanted), QColor(qt("#{}", all.substr(0, slash))));
    if (size != nullptr)
        *size = image.size();
    return image;
}
