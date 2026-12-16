# Builds, checks and tests the home screen: the Sailfish SDK's own targets and cross compilers (tools/image.py imports them) in a Fedora
# with the checkers, the profilers and a Wayland screen without a monitor.
FROM --platform=linux/386 sharan-home-tooling AS tooling
FROM --platform=linux/386 sharan-home-i486 AS i486
FROM --platform=linux/arm64 sharan-home-target AS aarch64
FROM --platform=linux/amd64 fedora:43
RUN dnf -y -q install clang clang-tools-extra clazy cppcheck lld make git-core dbus-daemon dbus-x11 python3 python3-dbus python3-gobject \
      python3-pillow perf procps-ng rpm-build xz fontconfig qt5-qtdeclarative-devel dconf nodejs \
      glibc.i686 gmp.i686 mpfr.i686 libmpc.i686 zlib-ng-compat.i686 libzstd.i686 libstdc++.i686 libgcc.i686 \
      valgrind valgrind.i686 heaptrack qemu-user-static-aarch64 && dnf clean all
COPY --from=tooling /opt/cross /opt/cross
COPY --from=i486 / /sdk/i486
COPY --from=aarch64 / /sdk/aarch64
COPY lipstick /opt/lipstick
COPY gl /sdk/i486/usr/lib/dri
RUN dnf -y -q install gdb wayland-devel && dnf clean all
# {fmt} 11.2.0 (MIT), only its headers
COPY fmt /opt/fmt
# CMake and Ninja build the home screen, see CMakeLists.txt
RUN dnf -y -q install cmake ninja-build && dnf clean all
