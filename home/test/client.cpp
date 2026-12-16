// A program for the tests: one window with a name and a color; with --field also something to type in. Its window may belong to a
// category.
#include "text.h"

#include <QClipboard>
#include <QGuiApplication>
#include <QQmlContext>
#include <QQuickView>
#include <QTimer>
#include <qpa/qplatformnativeinterface.h>

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    const QStringList words = QCoreApplication::arguments();
    const auto said = [&words](std::string_view name, std::string_view otherwise = {}) {
        const int at = words.indexOf(qt("--{}", name));
        return at < 0 ? qt(otherwise) : words.value(at + 1);
    };
    QQuickView view;
    view.setTitle(said("title", "Test"));
    view.rootContext()->setContextProperty(QStringLiteral("name"), view.title());
    view.rootContext()->setContextProperty(QStringLiteral("kind"), said("category"));
    view.rootContext()->setContextProperty(QStringLiteral("turned"), words.contains(QStringLiteral("--turned")));
    view.rootContext()->setContextProperty(QStringLiteral("paint"), said("color", "#24283b"));
    view.rootContext()->setContextProperty(QStringLiteral("field"),
                                           said("field")); // free, plain, number, phone, email, url, hidden
    if (words.contains(QStringLiteral("--copied")))
        QGuiApplication::clipboard()->setText(said("copied"));
    view.setResizeMode(QQuickView::SizeRootObjectToView);
    QSurfaceFormat format = view.format();
    format.setAlphaBufferSize(8);
    view.setFormat(format);
    view.setColor(Qt::transparent);
    view.setSource(QUrl::fromLocalFile(qt("{}/../../../test/Client.qml", QCoreApplication::applicationDirPath())));
    view.create();
    const QString category = said("category");
    if (!category.isEmpty()) {
        auto *native = QGuiApplication::platformNativeInterface();
        native->setWindowProperty(view.handle(), QStringLiteral("CATEGORY"), category);
        if (category == QLatin1String("dialog"))
            native->setWindowProperty(view.handle(), QStringLiteral("BACKGROUND_RECT"), QRect(0, 0, 1032, 900));
        if (category == QLatin1String("overlay"))
            native->setWindowProperty(view.handle(), QStringLiteral("MOUSE_REGION"), QRegion(0, 1500, 1032, 772));
    }
    if (words.contains(QStringLiteral("--turned"))) // an app that turns itself, as those with Qt do
        view.reportContentOrientationChange(Qt::LandscapeOrientation);
    view.showFullScreen();
    const int life = said("life", "0").toInt();
    if (life > 0)
        QTimer::singleShot(life, &app, &QCoreApplication::quit);
    // as the phone's own apps: a small window that belongs to the first one and comes after it
    QQuickView cover;
    // the Phone app's says what it is only later: its title, the one Silica gives every cover, is there before
    const bool late = words.contains(QStringLiteral("--late-cover"));
    if (late || words.contains(QStringLiteral("--cover"))) {
        cover.setColor(Qt::red);
        cover.setTransientParent(&view);
        cover.setTitle(QStringLiteral("_CoverWindow"));
        cover.resize(276, 374);
        cover.create();
        if (!late)
            QGuiApplication::platformNativeInterface()->setWindowProperty(cover.handle(), QStringLiteral("CATEGORY"),
                                                                          QStringLiteral("cover"));
        QTimer::singleShot(500, &cover, [&cover] { cover.setVisible(true); });
    }
    // as the keyboard: hidden and shown again, and nothing else
    const int again = said("again", "0").toInt();
    if (again > 0) {
        QTimer::singleShot(again, &view, &QWindow::hide);
        QTimer::singleShot(again + 1500, &view, &QWindow::showFullScreen);
    }
    // as the phone's own program asks: an answered question is lowered and later hidden, and the next one has the same window
    const int answer = said("answer", "0").toInt();
    if (answer > 0) {
        QTimer::singleShot(answer, &view, &QWindow::lower);
        QTimer::singleShot(answer + 2000, &view, &QWindow::hide);
        QTimer::singleShot(answer + 3000, &view, [&view] {
            view.raise();
            view.showFullScreen();
        });
    }
    return QGuiApplication::exec();
}
