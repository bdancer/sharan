#include "guard.h"

#include <algorithm>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <string_view>
#include <sys/auxv.h>
#include <unistd.h>
#include <vector>

namespace
{
using namespace std::string_view_literals;

// Parts of names. None of them is in what the phone's own systemd gives its home screen (looked at on Sailfish OS 5.2).
constexpr std::array PLACES{"PLUGIN"sv,      "IMPORT_PATH"sv,  "LIBRARY_PATH"sv, "DRIVERS_PATH"sv, "MODULES"sv,   "MODULE_DIR"sv,
                            "MODULE_PATH"sv, "PLATFORM_DIR"sv, "QT_QUICK_"sv,    "HYBRIS_"sv,      "QML_DEBUG"sv, "QT_CONF"sv};

bool places(std::string_view name)
{
    return std::any_of(PLACES.begin(), PLACES.end(),
                       [name](std::string_view part) { return name.find(part) != std::string_view::npos; });
}
} // namespace

void Guard::close(int &argc, char **argv)
{
    if (getauxval(AT_SECURE) == 0)
        return;
    std::vector<std::string> gone;
    for (char **line = environ; line != nullptr && *line != nullptr; line++) {
        const std::string_view entry(*line);
        const std::string_view name = entry.substr(0, entry.find('='));
        if (places(name))
            gone.emplace_back(name);
    }
    for (const std::string &name : gone)
        unsetenv(name.c_str());

    int kept = 0;
    const char *said = std::getenv("QT_QPA_PLATFORM");
    std::string_view platform = said != nullptr ? said : "";
    for (int i = 0; i < argc; i++) {
        if (std::strstr(argv[i], "platformpluginpath") != nullptr || std::strstr(argv[i], "qmljsdebugger") != nullptr) {
            i++; // with its value
            continue;
        }
        if (i + 1 < argc && std::strcmp(argv[i], "-platform") == 0)
            platform = argv[i + 1];
        argv[kept++] = argv[i];
    }
    argv[kept] = nullptr;
    argc = kept;

    // The group is lent to the phone's display. A copy that somebody starts in a display of his own would draw there what only
    // the home screen may read, the notifications: it gets no more rights than he has.
    if (platform.substr(0, 7) == "wayland"sv) {
        if (setresgid(getgid(), getgid(), getgid()) != 0)
            _exit(1);
        // said when a home screen starts there, not for a command such as "sharan off" typed in the Terminal app
        if (argc < 2 || argv[1][0] == '-')
            std::fputs("sharan: not the phone's display, so without the group\n", stderr);
    }
}
