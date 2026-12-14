// Test copy only: when a program crashes, its log says where, and the texts come from our folder instead of the phone's.
// Built by bench.py, loaded by run-nested.sh and bench.py.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <execinfo.h>
#include <signal.h>
#include <string.h>
#include <unistd.h>
#include <sys/prctl.h>

int open64(const char *path, int flags, int mode)
{
    static int (*real)(const char *, int, ...);
    static const char theirs[] = "/usr/share/translations";
    char ours[512];
    if (!real) real = dlsym(RTLD_NEXT, "open64");
    if (path && !strncmp(path, theirs, sizeof theirs - 1) && strlen(path) < sizeof ours) {
        strcpy(ours, path);
        memcpy(ours, "/tmp", 4);
        path = ours;
    }
    return real(path, flags, mode);
}

static void crashed(int sig, siginfo_t *info, void *context)
{
    void *at[64];
    char name[32] = "CRASH in thread ";
    prctl(PR_GET_NAME, name + 16);
    write(2, name, strlen(name));
    write(2, "\n", 1);
    backtrace_symbols_fd(at, backtrace(at, 64), 2);
    signal(sig, SIG_DFL);
    raise(sig);
}

__attribute__((constructor)) static void start(void)
{
    void *at[1];
    static char stack[65536];
    stack_t other = { .ss_sp = stack, .ss_size = sizeof stack };
    struct sigaction action = { .sa_sigaction = crashed, .sa_flags = SA_SIGINFO | SA_ONSTACK };
    backtrace(at, 1);       // loads what it needs now, not in the middle of a crash
    sigaltstack(&other, 0);
    sigaction(SIGSEGV, &action, 0);
    sigaction(SIGBUS, &action, 0);
    sigaction(SIGABRT, &action, 0);
}
