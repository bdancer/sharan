#pragma once

#include <cstdint>

// Which home screen the phone starts: "sharan on|off|status", and the ways back when ours does not come up:
// - until somebody says "Keep" on its screen it is on trial: without an answer a timer of systemd's, not of ours, brings the
//   original back after a few minutes, and a restart of the phone does it at once
// - the start line asks a script before every start (install/start): at the third start within ten minutes the original
//   starts in its place. A stop that was asked for is not such a start: stopped() below.
namespace Switch
{
constexpr int BOTH_UP = 5000;  // ms: the programs that systemd starts together are there
constexpr int SETTLED = 60000; // ms: a home screen that lived so long has started well
constexpr int TRIAL = 180;     // s

int command(int argc, char **argv);
void alone(); // ends the original's program that asks for networks: when the phone starts, systemd starts it beside this one
void settled();

std::int64_t trialEnds(); // ms since 1970, 0: it is not on trial
void keep();
void giveBack(); // ends this program, and systemd starts the original in its place
void stopped();  // after the last picture, when the program ends as it should: see switch.cpp

// Counts this start, before anything else is done. Does not come back when it is the original's turn.
class Start
{
public:
    Start(int argc, char **argv);
};
} // namespace Switch
