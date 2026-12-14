# The apps' own tests without a phone: docker build -t sharan-arm64 - < arm64.Dockerfile   (used by check.py --emulated)
FROM debian:trixie
RUN dpkg --add-architecture arm64 && apt-get update && apt-get install -y --no-install-recommends \
    qemu-user-static gcc-aarch64-linux-gnu libc6-dev-arm64-cross cmake make curl ca-certificates \
    libc6:arm64 libstdc++6:arm64 libegl1:arm64 libgles2:arm64 libegl-mesa0:arm64 libgl1-mesa-dri:arm64
# the phone has libjpeg-turbo 3, Debian 2
RUN curl -sfL -o /tmp/jpeg.tar.gz https://github.com/libjpeg-turbo/libjpeg-turbo/releases/download/3.1.0/libjpeg-turbo-3.1.0.tar.gz \
    && echo "9564c72b1dfd1d6fe6274c5f95a8d989b59854575d4bbee44ade7bc17aa9bc93  /tmp/jpeg.tar.gz" | sha256sum -c - \
    && tar xzf /tmp/jpeg.tar.gz -C /tmp && cd /tmp/libjpeg-turbo-3.1.0 \
    && cmake -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR=aarch64 -DCMAKE_C_COMPILER=aarch64-linux-gnu-gcc \
       -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_INSTALL_LIBDIR=lib/aarch64-linux-gnu -DENABLE_STATIC=OFF . && make -j8 install
