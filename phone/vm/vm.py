"""The virtual phone: start it and run commands in its root shell. Runs in the container, see image.py."""

import re
import socket
import subprocess
import time


class VM:
    def __init__(self, disk, log="/tmp/vm.log"):
        self.disk, self.log = disk, open(log, "ab")  # noqa: SIM115    until the end
        self.p = subprocess.Popen(
            [
                "qemu-system-aarch64",
                "-M",
                "virt",
                "-cpu",
                "cortex-a76",
                "-accel",
                "tcg,thread=multi",
                "-smp",
                "6",
                "-m",
                "3G",
                "-nographic",
                "-kernel",
                "/w/vmlinuz",
                "-initrd",
                "/w/initrd.gz",
                "-append",
                "console=tty0 selinux=0 systemd.log_target=journal",
                "-drive",
                f"file={disk},format=raw,if=virtio,cache=unsafe",
                "-nic",
                "user,model=virtio",
                "-monitor",
                "none",
                "-serial",
                "unix:/tmp/ser,server=on,wait=on",
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        for _ in range(100):
            try:
                self.c = socket.socket(socket.AF_UNIX)
                self.c.connect("/tmp/ser")
                break
            except OSError:
                time.sleep(0.2)
        else:
            raise SystemExit("the machine does not start")

    def run(self, cmd, seconds=180):
        """What a command says. Waits for the shell while the phone is starting."""
        n, end, asked, buf = str(time.time_ns()).encode(), time.time() + seconds, 0, b""
        self.c.settimeout(1)
        while time.time() < end:
            if not asked or (b"B" + n not in buf and time.time() - asked > 15):
                self.c.sendall(
                    b"stty -echo cols 150 rows 50 2>/dev/null; echo B''%s; { %s\n} 2>&1; echo E''%s:$?\n"
                    % (n, cmd.encode(), n)
                )
                asked = time.time()
            try:
                d = self.c.recv(65536)
            except TimeoutError:
                continue
            if not d:
                raise SystemExit("the machine is gone")
            self.log.write(d)
            self.log.flush()
            buf += d
            if m := re.search(b"B" + n + rb"\r?\n(.*?)E" + n + rb":(\d+)", buf, re.DOTALL):
                return m[1].decode(errors="replace").replace("\r", "").strip()
        raise SystemExit(f"no answer to {cmd!r}\n{buf[-1500:]!r}")

    def until(self, cmd, seconds=300):
        """Waits until the command succeeds, returns the seconds that it took"""
        start = time.time()
        while time.time() < start + seconds:
            if "YES!" in (said := self.run(f"{cmd} && echo YES'!'")):
                return time.time() - start
            time.sleep(2)
        raise SystemExit(f"FAIL never true: {cmd}\n{said}")

    def up(self):
        return self.until("systemctl is-active -q init-done.service", 600)

    def boot_id(self):
        return self.run("cat /proc/sys/kernel/random/boot_id", 60)

    def reboot(self):
        was, end = self.boot_id(), time.time() + 900
        self.run("systemctl reboot >/dev/null 2>&1 &")
        while time.time() < end:
            try:
                now = self.boot_id()
                if re.search(r"[0-9a-f-]{36}", now) and was not in now:
                    return self.up()
            except SystemExit:
                pass
            time.sleep(2)
        raise SystemExit("FAIL the phone did not start again")

    def off(self):
        self.run("sync; (sleep 1; systemctl poweroff -f) >/dev/null 2>&1 &")
        try:
            self.p.wait(120)
        except subprocess.TimeoutExpired:
            self.p.kill()
