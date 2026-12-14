import QtQuick 2.6
import Qt.labs.folderlistmodel 2.1

// The keyboard that the phone came with: the one file in the folder where the keyboard program looks when nobody tells it another
Loader {
    source: there.count ? there.get(0, "fileURL") : ""
    FolderListModel { id: there; folder: "file:///usr/lib64/maliit/plugins"; nameFilters: ["*.qml"]; showDirs: false }
}
