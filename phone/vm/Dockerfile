# A phone without a phone: Jolla's public packages in an arm64 machine (qemu), with Debian's kernel
FROM fedora:43
RUN dnf -y -q install qemu-user-static-aarch64 qemu-system-aarch64-core qemu-img e2fsprogs dnf cpio busybox rpm-build python3 util-linux xz kmod file
RUN dnf -y -q install openssl createrepo_c diffutils procps-ng
