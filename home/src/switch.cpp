#include "switch.h"

#include "text.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSaveFile>
#include <QSettings>
#include <QStringList>
#include <algorithm>
#include <array>
#include <cstdio>
#include <initializer_list>
#include <mdconfitem.h>
#include <sys/wait.h>
#include <unistd.h>
#include <vector>

namespace
{
const char *const ORIGINAL = "/usr/bin/lipstick";
const char *const OURS = "/usr/bin/sharan"; // "sharan-home" up to 0.2.0: a link of that name stays for the start lines of then
// May ours start now? Counts the starts and says no after too many, see the file itself. It comes with the package.
const char *const START = "/usr/libexec/sharan/start";
// The part of the package that root runs: updates, and Sharan's look in the phone's original apps
const char *const HELPER = "/usr/libexec/sharan/helper";
const char *const UNIT = "/usr/lib/systemd/user/lipstick.service";

// The command that the phone itself starts its home screen with, as its unit says it today: the way back is never an old copy
std::string originalCommand()
{
    QFile unit(QString::fromLatin1(UNIT));
    if (unit.open(QIODevice::ReadOnly)) {
        const QList<QByteArray> lines = unit.readAll().split('\n');
        for (const QByteArray &line : lines) {
            const QByteArray said = line.trimmed();
            if (said.startsWith("ExecStart=/") && !said.endsWith('\\') && !said.contains('\''))
                return said.mid(int(qstrlen("ExecStart="))).toStdString();
        }
    }
    return fmt::format("{} $LIPSTICK_OPTIONS --systemd", ORIGINAL);
}

// systemd reads this beside its own unit. The shell is there for the day when our program is gone and this file is not, and
// for the day when ours does not start any more: whatever goes wrong before "exec" ends with the original. No watchdog
// time here: it would hold for the original home screen too, which never says "I live", and systemd would end the way back.
std::string startLine()
{
    return fmt::format("# Made by \"sharan on\", taken away by \"sharan off\"\n"
                       "[Service]\n"
                       "TimeoutStopSec=10\n"
                       "ExecStart=\n"
                       "ExecStart=/bin/sh -c 'test -x {0} && {0} && exec {1} \"$@\"; exec \"$0\" \"$@\"' {2}\n",
                       START, OURS, originalCommand());
}

// It has the name for the questions about networks, and asks them in the original's way. Ours asks them itself, see questions.h.
const char *const ASKER = "sailfish-homescreen-services.service";
const char *const TRIAL_UNIT = "sharan-home-trial";

QString folder()
{
    return qt("{}/.config/systemd/user/lipstick.service.d", QDir::homePath());
}
QString dropIn()
{
    return qt("{}/50-sharan.conf", folder());
}
QString oldDropIn() // of the package "sharan-home", up to 0.1.5
{
    return qt("{}/50-sharan-home.conf", folder());
}
// "<boot> <end>": during which run of the phone the trial began, and when it is over
QString trial()
{
    return qt("{}/.config/sharan-home-trial", QDir::homePath());
}
// What the start script keeps: when ours was started, and that it gave up. The first is gone after a restart of the phone, the
// second one stays when ours never came as far as its first picture.
QString starts()
{
    return qt("{}/sharan-home-starts", qgetenv("XDG_RUNTIME_DIR").constData());
}
QString failedNow()
{
    return qt("{}/sharan-home-failed", qgetenv("XDG_RUNTIME_DIR").constData());
}
QString failedForGood()
{
    return qt("{}/.config/sharan-home-failed", QDir::homePath());
}

QByteArray read(const QString &name)
{
    QFile file(name);
    return file.open(QIODevice::ReadOnly) ? file.readAll().trimmed() : QByteArray();
}
bool write(const QString &name, std::string_view text)
{
    QFile file(name);
    return file.open(QIODevice::WriteOnly | QIODevice::Truncate) &&
           file.write(text.data(), qint64(text.size())) == qint64(text.size()) && file.flush();
}
// In one step: systemd never reads half of it, which would be a phone without any home screen
bool writeWhole(const QString &name, std::string_view text)
{
    QSaveFile file(name);
    return file.open(QIODevice::WriteOnly) && file.write(text.data(), qint64(text.size())) == qint64(text.size()) &&
           file.commit();
}
void remove(const QString &name)
{
    if (QFile::exists(name))
        QFile::remove(name);
}
// A new try: what the start script counted is forgotten
void forgetFailures()
{
    for (const QString &name : {starts(), failedNow(), failedForGood()})
        remove(name);
}
bool isOn()
{
    return QFile::exists(dropIn()) || QFile::exists(oldDropIn());
}

QByteArray boot()
{
    return read(QStringLiteral("/proc/sys/kernel/random/boot_id"));
}

// The program's group is for the home screen only: systemd's programs would not read the environment with a group that was lent
bool run(std::initializer_list<const char *> command)
{
    std::vector<char *> words(command.size() + 1, nullptr); // as execvp wants them, which changes nothing
    std::transform(command.begin(), command.end(), words.begin(), [](const char *word) { return const_cast<char *>(word); });
    const pid_t child = fork();
    if (child == 0) {
        if (setresgid(getgid(), getgid(), getgid()) == 0)
            execvp(words.front(), words.data());
        _exit(127);
    }
    int status = 0;
    return child > 0 && waitpid(child, &status, 0) == child && WIFEXITED(status) && WEXITSTATUS(status) == 0;
}

int say(std::string_view text, int code = 0)
{
    fmt::print(code == 0 ? stdout : stderr, "{}\n", text);
    return code;
}

/* ---------- the keyboard ---------- */

// The keyboard program (Maliit) loads what lies in the folders that its settings name, and reads them when it starts: the
// person's
// ~/.config/maliit.org/server.conf. With these three lines in it the keyboard is Sharan's, which lies beside the home screen's
// files; without them everything is as it was. Nothing of the original keyboard is touched.
const char *const KEYBOARD = "sharan-keyboard.qml";
const char *const KEYBOARD_SERVICE = "maliit-server.service";

// There after "keyboard off": the original keyboard is wanted with this home screen too, and "on" for the home screen leaves it.
// Beside the keyboard program's settings, where the Settings app may write as well.
QString otherKeyboard()
{
    return qt("{}/.config/maliit.org/sharan-keyboard-off", QDir::homePath());
}

bool keyboardIsOn()
{
    const QSettings file(QStringLiteral("maliit.org"), QStringLiteral("server"));
    return file.value(QStringLiteral("maliit/onscreen/active")).toString().startsWith(QLatin1String(KEYBOARD));
}
// False: it is not installed, or the file cannot be written
bool keyboard(bool on)
{
    QSettings file(QStringLiteral("maliit.org"), QStringLiteral("server"));
    if (!on && !QFile::exists(file.fileName()))
        return true;
    if (on) {
        const QString plugins =
            QDir::cleanPath(qt("{}/../share/sharan-home/keyboard/plugin", QCoreApplication::applicationDirPath()));
        if (!QFile::exists(qt("{}/{}", plugins, KEYBOARD)))
            return false;
        file.setValue(QStringLiteral("maliit/paths"), QStringList{plugins});
        file.setValue(QStringLiteral("maliit/onscreen/enabled"), QStringList{qt("{}:", KEYBOARD)});
        file.setValue(QStringLiteral("maliit/onscreen/active"), qt("{}:", KEYBOARD));
    } else {
        for (const char *key : {"maliit/paths", "maliit/onscreen/enabled", "maliit/onscreen/active"})
            file.remove(QLatin1String(key));
    }
    file.sync();
    return file.status() == QSettings::NoError;
}

/* ---------- the command ---------- */

// systemd starts a home screen three times in three minutes and then not at all: it must not count those that were meant
void forgetStarts()
{
    run({"systemctl", "--user", "--no-ask-password", "reset-failed", "lipstick.service"});
}

bool startAgain()
{
    forgetStarts();
    if (!run({"systemctl", "--user", "--no-ask-password", "daemon-reload"}) ||
        !run({"systemctl", "--user", "--no-ask-password", "--no-block", "restart", "lipstick.service"}))
        return false;
    // clients that don't find a new compositor by themselves
    run({"systemctl", "--user", "--no-ask-password", "--no-block", "try-restart", KEYBOARD_SERVICE, "jolla-signon-ui.service",
         "lipstick-security-ui.service"});
    return true;
}

int on()
{
    const std::string timer = fmt::format("{}.timer", TRIAL_UNIT); // of the trial before, if there is one
    if (run({"systemctl", "--user", "--no-ask-password", "--quiet", "is-active", timer.c_str()}))
        run({"systemctl", "--user", "--no-ask-password", "stop", timer.c_str()});
    // one that ended with an error would keep the name
    run({"systemctl", "--user", "--no-ask-password", "reset-failed", fmt::format("{}.service", TRIAL_UNIT).c_str(),
         timer.c_str()});
    const qint64 end = QDateTime::currentMSecsSinceEpoch() + qint64(Switch::TRIAL) * 1000;
    if (!QDir().mkpath(folder()) || !write(trial(), fmt::format("{} {}", boot().constData(), end)) ||
        !writeWhole(dropIn(), startLine()))
        return say(fmt::format("Cannot write {}", dropIn()), 1);
    remove(oldDropIn());
    forgetFailures();
    const bool typed = keyboardIsOn(); // the keyboard comes with the home screen, where the package has it and nobody said no
    keyboard(typed || !QFile::exists(otherKeyboard()));
    const bool timed =
        run({"systemd-run", "--user", "--no-ask-password", "--quiet", "--collect", fmt::format("--unit={}", TRIAL_UNIT).c_str(),
             fmt::format("--on-active={}", Switch::TRIAL + 5).c_str(), OURS, "back"});
    if (!timed || !startAgain()) {
        remove(dropIn());
        remove(trial());
        keyboard(typed);
        run({"systemctl", "--user", "--no-ask-password", "daemon-reload"});
        return say("systemd did not take the change. Nothing is different now.", 1);
    }
    return say(fmt::format("Sharan's own home screen is on. Tap Keep within {} minutes, or the original comes back.",
                           Switch::TRIAL / 60));
}

// Our colors in the original apps go back to those of the ambience when this home screen is switched off or removed.
// qml/Dress.qml keeps both in one setting: what the ambience had ("theirs") and what it wrote ("ours"), in the order below. A
// color that somebody has changed since stays. Not while Sharan's look lies over the original apps: its pages dress them alike.
void colorsBack()
{
    if (QFile::exists(QStringLiteral("/run/sharan")))
        return;
    MDConfItem saved(QStringLiteral("/apps/phone-home/ambience"));
    MDConfItem whole(QStringLiteral("/apps/phone-home/colors"));
    const QJsonObject kept = QJsonDocument::fromJson(saved.value().toString().toUtf8()).object();
    const QJsonArray theirs = kept.value(QLatin1String("theirs")).toArray();
    const QJsonArray ours = kept.value(QLatin1String("ours")).toArray();
    static constexpr std::array KEYS{"color/primary", "color/secondary", "color/highlight", "color/secondaryHighlight",
                                     "color_scheme"};
    for (int i = 0; i < int(KEYS.size()) && i < theirs.size() && i < ours.size(); i++) {
        MDConfItem item(qt("/desktop/jolla/theme/{}", KEYS.at(std::size_t(i))));
        if (item.value().toString() != ours.at(i).toVariant().toString())
            continue;
        if (theirs.at(i).isString())
            item.set(theirs.at(i).toString());
        else
            item.set(theirs.at(i).toInt()); // the last one: light or dark
        item.sync();                        // each one by itself, before the program is gone
    }
    if (!whole.value().toString().isEmpty()) { // these three are only set by us
        for (const char *const name : {"highlightDimmer", "highlightBackground", "error"}) {
            MDConfItem item(qt("/desktop/jolla/theme/color/{}", name));
            item.unset();
            item.sync();
        }
    }
    saved.unset();
    saved.sync();
    whole.unset();
    whole.sync();
}

int off()
{
    for (const QString &name : {dropIn(), oldDropIn()}) {
        if (QFile::exists(name) && !QFile::remove(name))
            return say(fmt::format("Cannot remove {}", name), 1);
    }
    remove(trial());
    keyboard(false);
    forgetFailures();
    // Ours gives the colors back when it ends (stopped() below). Here for the case that it is not the one that runs: after failed
    // starts the original does, and nobody would.
    colorsBack();
    run({"systemctl", "--user", "--no-ask-password", "--no-block", "start", ASKER});
    if (!startAgain())
        return say("systemd did not take the change", 1);
    return say("The original home screen is back");
}

// After an update: the home screen that is switched on starts again, as the new version and without a new trial
int restart()
{
    forgetFailures();
    if (!startAgain())
        return say("systemd did not take the change", 1);
    return say("The home screen starts again. Open apps close.");
}

// The keyboard alone: Settings has a switch for it
int keys(const QString &what)
{
    const bool ours = what == QLatin1String("on");
    if (what == QLatin1String("status"))
        return say(keyboardIsOn() ? "on" : "off");
    if (!ours && what != QLatin1String("off"))
        return 2;
    if (!keyboard(ours))
        return say(ours ? "Sharan's keyboard is not installed" : "The keyboard program's settings cannot be written", 1);
    remove(otherKeyboard());
    if (!ours && QDir().mkpath(QFileInfo(otherKeyboard()).path()))
        write(otherKeyboard(), "");
    run({"systemctl", "--user", "--no-ask-password", "--no-block", "try-restart", KEYBOARD_SERVICE});
    return say(ours ? "Sharan's keyboard is on" : "The original keyboard is back");
}

// Sharan's look in the phone's original apps: root's part of the package builds it on the phone and says what came of it
int skin(const QString &what)
{
    if (what != QLatin1String("on") && what != QLatin1String("off") && what != QLatin1String("status"))
        return 2;
    if (!QFile::exists(QString::fromLatin1(HELPER)))
        return say("This build of Sharan has no look for the original apps", 1);
    const std::string unit = fmt::format("sharan-do@skin-{}.service", what);
    if (what != QLatin1String("status") && !run({"systemctl", "--no-ask-password", "start", unit.c_str()}))
        return say(fmt::format("The phone did not allow it. With the developer's password: devel-su sharan skin {}", what), 1);
    return run({HELPER, "skin", "status"}) ? 0 : 1;
}

int status()
{
    const char *home = !isOn() ? "off"
                       : QFile::exists(failedNow()) || QFile::exists(failedForGood())
                           ? "on, but it failed to start: the original runs until \"sharan on\""
                       : QFile::exists(trial()) ? "on, until somebody taps Keep on trial"
                                                : "on";
    say(fmt::format("{}\nkeyboard {}", home, keyboardIsOn() ? "on" : "off"));
    std::fflush(stdout);
    if (QFile::exists(QString::fromLatin1(HELPER)))
        run({HELPER, "skin", "status"}); // the third line
    return 0;
}

// does not come back
void original(char **argv)
{
    forgetStarts();
    run({"systemctl", "--user", "--no-ask-password", "--no-block", "start", ASKER});
    static QByteArray name(ORIGINAL);
    argv[0] = name.data();
    execv(ORIGINAL, argv);
}

// The start line of an earlier version, or of an earlier Sailfish OS, becomes today's: for the next start, this one runs already
void renewStartLine()
{
    if (!isOn())
        return;
    const std::string line = startLine();
    if (read(dropIn()) == QByteArray::fromStdString(line).trimmed())
        return;
    if (writeWhole(dropIn(), line)) {
        remove(oldDropIn());
        run({"systemctl", "--user", "--no-ask-password", "daemon-reload"});
    }
}
bool managed = false; // systemd started this one as the phone's home screen
} // namespace

int Switch::command(int argc, char **argv)
{
    if (setresgid(getgid(), getgid(), getgid()) != 0)
        return say("The group could not be given back", 1);
    if (getuid() == 0) { // root's words are for root's part: "devel-su sharan skin on", and what the units of 0.2.0 still call
        static QByteArray name(HELPER);
        argv[0] = name.data();
        execv(HELPER, argv);
        return say("Run this as the phone's user, not as root", 1);
    }
    const QCoreApplication app(argc, argv);
    const QString what = QCoreApplication::arguments().value(1);
    if (what == QLatin1String("on"))
        return on();
    if (what == QLatin1String("off"))
        return off();
    if (what == QLatin1String("back")) // the timer, when the trial is over
        return QFile::exists(trial()) ? off() : 0;
    if (what == QLatin1String("restart"))
        return isOn() ? restart() : say("Sharan's home screen is off");
    if (what == QLatin1String("status"))
        return status();
    const QString more = QCoreApplication::arguments().value(2);
    const int code = what == QLatin1String("keyboard") ? keys(more) : what == QLatin1String("skin") ? skin(more) : 2;
    if (code != 2)
        return code;
    return say("sharan on|off|status\nsharan keyboard on|off|status\nsharan skin on|off|status", 2);
}

void Switch::alone()
{
    if (QFile::exists(dropIn()))
        run({"systemctl", "--user", "--no-ask-password", "--no-block", "stop", ASKER});
}

void Switch::settled()
{
    alone();
}

std::int64_t Switch::trialEnds()
{
    return read(trial()).split(' ').value(1).toLongLong();
}

void Switch::keep()
{
    remove(trial());
}

void Switch::giveBack()
{
    remove(dropIn());
    remove(oldDropIn());
    remove(trial());
    keyboard(false); // the keyboard program ends with this home screen and reads its settings again
    QCoreApplication::quit();
}

void Switch::stopped()
{
    if (!managed)
        return;
    remove(starts()); // a stop that was asked for is no failed start: the next start is the first one again
    if (!isOn())
        colorsBack();
}

Switch::Start::Start(int argc, char **argv)
{
    for (int i = 1; i < argc; i++)
        managed = managed || qstrcmp(argv[i], "--systemd") == 0;
    managed = managed && !qEnvironmentVariableIsEmpty("XDG_RUNTIME_DIR");
    if (!managed)
        return;
    const QByteArray mark = read(trial());
    if (!mark.isEmpty() && !mark.startsWith(boot())) { // the phone was restarted, and nobody had said that this one is good
        remove(dropIn());
        remove(oldDropIn());
        remove(trial());
        keyboard(false);
    }
    if (!isOn())
        original(argv);
    renewStartLine();
    run({"systemctl", "--user", "--no-ask-password", "stop", ASKER});
}
