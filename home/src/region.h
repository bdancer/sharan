#pragma once

// The QML module Sharan.Keyboard, which the keyboard program (Maliit) loads into itself for Sharan's keyboard, see
// ../keyboard/Keyboard.qml. Maliit lets a keyboard say one rectangle that takes touches; the halves of the keyboard on its side
// and the words between them are three, and the page between them belongs to the app. Region.set gives the keyboard's window
// what Maliit itself gives it for its one rectangle (setInputRegion of its Lipstick platform): MOUSE_REGION, which Lipstick
// asks before it hands the window a touch, and the mask, the input region of the window's surface. Any home screen on Lipstick
// goes by both, the phone's own and Sharan's.
#include <QQmlExtensionPlugin>
#include <QVariantList>

class QQuickItem;

class Region : public QObject
{
    Q_OBJECT

public:
    using QObject::QObject;
    // in the pixels of the item's window; never none: an empty region is the whole window. False: nothing was set, as before the
    // item is in its window
    Q_INVOKABLE bool set(QQuickItem *item, const QVariantList &rects) const;
};

class Module : public QQmlExtensionPlugin
{
    Q_OBJECT
    // QQmlExtensionInterface_iid, written out: moc sees no Qt headers here
    Q_PLUGIN_METADATA(IID "org.qt-project.Qt.QQmlExtensionInterface")

public:
    void registerTypes(const char *uri) override;
};
