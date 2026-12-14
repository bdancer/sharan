#pragma once

// The program lends its group to the home screen, so nobody who starts it may make it load code of his own.
namespace Guard
{
// Before anything of Qt: takes away what the caller could say about where plugins, modules and drivers are. Changes argc and
// argv. In a window of another display the group is given back.
void close(int &argc, char **argv);
} // namespace Guard
