# /// script
# dependencies = ["pillow", "fonttools", "resvg-py", "playwright", "ziglang", "cargo-zigbuild"]
# ///
"""uv run image.py     makes the virtual phone on the Linux box, once: ~/sharan-test/phone/base.img, with what test_*.py need beside it

It has the public packages of the system, downloaded there, and the interface files as they are on the phone (stock-*, never
in the repo). Instead of Jolla's home screen a small program answers (home/), because there is no graphics chip; it says
whose files its session sees. The names of the packages are read from the phone. To make it new, remove that folder first.
"""

import io
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FOLDER, IMAGE, RELEASE = "sharan-test/phone", "sharan-vm", "5.2.0.18"  # the newest release whose packages are public
TARGET = "aarch64-unknown-linux-musl"

FETCH = r"""set -e; cd /w; mkdir k deb; D=http://deb.debian.org/debian
curl -fsS $D/dists/trixie/main/binary-arm64/Packages.xz | xz -d > deb/list
for p in "$(sed -n 's/^Depends: \(linux-image-6[^ ]*-arm64\) .*/\1/p' deb/list | head -1)" busybox-static; do
    f=$(awk -v p="Package: $p" '$0 == p {on = 1} on && /^Filename: / {print $2; exit}' deb/list)
    curl -fsS -o deb/one.deb $D/$f; (cd deb && ar x one.deb && tar xf data.tar.xz -C ../k && rm data.tar.xz)
done
cp k/boot/vmlinuz-* vmlinuz"""

INIT = r"""#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc none /proc; mount -t sysfs none /sys; mount -t devtmpfs none /dev
for m in $(cat /order); do insmod /m/$m 2>/dev/null; done
sleep 1
mkdir -p /new; mount -t ext4 /dev/vda /new || sh
mount --move /dev /new/dev; umount /sys; umount /proc
exec switch_root /new /usr/lib/systemd/systemd
"""
INITRD = r"""set -e; cd /w; mkdir -p ird/bin ird/m ird/proc ird/sys ird/dev; K=$(ls k/usr/lib/modules)
cp k/usr/bin/busybox ird/bin/; cp init ird/init; chmod 755 ird/init; depmod -b /w/k/usr $K; : > ird/order
for m in virtio_pci virtio_mmio virtio_blk ext4 virtio_net virtio_console overlay loop configfs; do
    for f in $(modprobe -d k/usr -S $K --show-depends $m 2>/dev/null | awk '/insmod/{print $2}'); do
        b=$(basename $f .xz); grep -qx $b ird/order && continue
        xz -dc $f > ird/m/$b 2>/dev/null || cp $f ird/m/$b; echo $b >> ird/order
    done
done
cd ird; find . | cpio -o -H newc 2>/dev/null | gzip -1 > ../initrd.gz"""

# as root, with qemu for the packages' own scripts
PACKAGES = r"""set -e; mkdir -p /tmp/fmt /w/root /w/repos; mount -t binfmt_misc none /tmp/fmt
printf '%s' ':arm64:M::\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\xb7\x00:\xff\xff\xff\xff\xff\xff\xff\x00\xff\xff\xff\xff\xff\xff\xff\xff\xfe\xff\xff\xff:/usr/bin/qemu-aarch64-static:F' > /tmp/fmt/register 2>/dev/null || true
i=0
for u in releases/RELEASE/jolla releases/RELEASE/jolla-hw/adaptation-common releases/RELEASE/hotfixes jolla-apps/RELEASE features/RELEASE/customers/jolla; do
    i=$((i+1)); printf '[j%s]\nname=j%s\nbaseurl=https://releases.jolla.com/%s/aarch64/\ngpgcheck=0\nenabled=1\n' $i $i $u > /w/repos/j$i.repo; done
D="dnf -y --installroot=/w/root --forcearch=aarch64 --releasever=5 --setopt=reposdir=/w/repos --setopt=install_weak_deps=0 --setopt=tsflags=nodocs --use-host-config"
$D install setup filesystem basesystem systemd 2>&1 | tail -3
$D install --skip-unavailable --skip-broken $(grep -vE "droid|aliendalvik|xt9|eas|encryption|kernel|modules|selinux|^sharan" /w/names.txt) 2>&1 | tail -3
rpmdb --root /w/root --dbpath /usr/lib/sysimage/rpm --exportdb > /w/root/root/db.hdr""".replace("RELEASE", RELEASE)

DISK = r"""set -e; cd /w; truncate -s 5G base.img; mkfs.ext4 -q -F base.img; mkdir /mnt/d; mount -o loop base.img /mnt/d; R=/mnt/d
cp -a root/. $R/; tar -C $R -xf stock.tar --keep-directory-symlink
cp lipstick $R/usr/bin/lipstick; chmod 755 $R/usr/bin/lipstick
cat > $R/etc/systemd/system/vmshell.service <<'X'
[Unit]
DefaultDependencies=no
After=local-fs.target
[Service]
ExecStart=/bin/bash --noprofile --norc
StandardInput=tty
StandardOutput=tty
StandardError=tty
TTYPath=/dev/ttyAMA0
Environment=PS1= HOME=/root PATH=/usr/sbin:/usr/bin:/sbin:/bin
Restart=always
X
mkdir -p $R/etc/systemd/system/sysinit.target.wants; ln -sf ../vmshell.service $R/etc/systemd/system/sysinit.target.wants/
for u in serial-getty@ttyAMA0 systemd-resolved; do ln -sf /dev/null $R/etc/systemd/system/$u.service; done
rm -f $R/etc/resolv.conf; echo nameserver 10.0.2.3 > $R/etc/resolv.conf; echo 10.0.2.2 sailfish.bnblab.io >> $R/etc/hosts
printf 'NAME="Jolla Jolla Phone"\nID=jp2601\n' > $R/etc/hw-release
mkdir ca; openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -keyout ca/key.pem -out ca/cert.pem -subj /CN=sailfish.bnblab.io -addext subjectAltName=DNS:sailfish.bnblab.io -addext basicConstraints=critical,CA:TRUE 2>/dev/null
chmod 644 ca/key.pem; cp ca/cert.pem $R/etc/pki/ca-trust/source/anchors/test.pem
sync; umount $R"""

# the first start: the list of the packages in the phone's own format, and no questions of a new phone
FIRST = f"""
import sys; sys.path.insert(0, "/w")
from vm import VM
v = VM("/w/base.img"); v.up()
L = "/usr/lib/sysimage/rpm/rpmdb.sqlite"
print(v.run(f"rpmdb --importdb < /root/db.hdr; rm -f /root/db.hdr {{L}} {{L}}-shm {{L}}-wal; rpm -qa | wc -l", 600), "packages")
print(v.run("update-ca-trust; ssu release {RELEASE}; ssu dr aliendalvik; ssu ur", 300))
v.run('su defaultuser -s /bin/sh -c "mkdir -p /home/defaultuser/.config; touch /home/defaultuser/.config/jolla-startupwizard-done"')
v.reboot(); v.run("sleep 30"); print(v.run("cat /home/defaultuser/stub-log; systemctl is-active user@100000")); v.off()
"""


def ssh(command, **more):
    return subprocess.run(["ssh", "cachyos", command], check=True, **more)


def home_screen():
    import ziglang

    env = os.environ | {
        "CARGO_ZIGBUILD_ZIG_PATH": str(Path(ziglang.__file__).with_name("zig.exe" if os.name == "nt" else "zig"))
    }
    to = HERE.parent / "build/vm"
    subprocess.run(
        ["cargo", "zigbuild", "--quiet", "--release", "--target", TARGET, "--target-dir", str(to)],
        cwd=HERE / "home",
        check=True,
        env=env,
    )
    return to / TARGET / "release/lipstick"


def stock():
    """Jolla's files in the folders that we show, as they are on the phone. They go to the Linux box and nowhere else."""
    sys.path.insert(0, str(HERE.parent))
    import release

    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as tar:
        for place, (target, folder) in release.PLACES.items():
            for f in sorted(Path(folder).glob("*" if place in ("fonts", "over/KeyEntry") else "**/*")):
                if f.is_file():
                    i = tarfile.TarInfo(f"{target[1:]}/{f.relative_to(folder).as_posix()}")
                    i.size, i.mode = f.stat().st_size, 0o644
                    with f.open("rb") as d:
                        tar.addfile(i, d)
    return buf.getvalue()


def main():
    names = subprocess.run(
        ["ssh", "jolla", "rpm -qa --qf '%{NAME}\\n' | sort"], check=True, stdout=subprocess.PIPE
    ).stdout
    files = {
        "names.txt": names,
        "lipstick": home_screen().read_bytes(),
        "stock.tar": stock(),
        "Dockerfile": (HERE / "Dockerfile").read_bytes(),
        "vm.py": (HERE / "vm.py").read_bytes(),
        "init": INIT.encode(),
        "first.py": FIRST.encode(),
    }
    steps = {"fetch.sh": FETCH, "initrd.sh": INITRD, "packages.sh": PACKAGES, "disk.sh": DISK}
    files |= {n: s.encode() for n, s in steps.items()}
    with tempfile.TemporaryFile() as f:
        with tarfile.open(fileobj=f, mode="w") as tar:
            for n, d in files.items():
                i = tarfile.TarInfo(n)
                i.size, i.mode = len(d), 0o644
                tar.addfile(i, io.BytesIO(d))
        f.seek(0)
        ssh(f"mkdir -p sharan-test && mkdir {FOLDER} && tar x -C {FOLDER}", stdin=f)
    ssh(f"cd {FOLDER} && docker build -q -t {IMAGE} - < Dockerfile")
    for s in [f"sh /w/{n}" for n in steps] + ["python3 /w/first.py"]:
        print("==", s, flush=True)
        ssh(f"cd {FOLDER} && docker run --rm --privileged -v $PWD:/w {IMAGE} {s}", stdin=subprocess.DEVNULL)
    ssh(f"touch {FOLDER}/ready")


if __name__ == "__main__":
    main()
