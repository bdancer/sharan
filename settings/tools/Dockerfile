# A computer without a screen that draws with the processor: docker build -t sharan-settings - < tools/Dockerfile   (check.py does it)
FROM debian:trixie
RUN apt-get update && apt-get install -y --no-install-recommends libegl1 libgles2 libegl-mesa0 libgl1-mesa-dri libglib2.0-0t64 libcurl4t64 dbus linux-perf
