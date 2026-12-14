import QtQuick 2.6
import Nemo.Notifications 1.0

// Tells that a screenshot is in the gallery
Notification {
    appName: "Screenshot"
    appIcon: "icon-launcher-gallery"
    previewSummary: "Screenshot Saved"
    summary: previewSummary
    expireTimeout: 3000
    isTransient: true
}
