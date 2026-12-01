# Compatibility harness for the supplied legacy binaries, not a production server.
FROM mcr.microsoft.com/dotnet/runtime:8.0-bookworm-slim@sha256:21b0f8ba67bef2f121781d17a8e21956aeaa2d8da8e4b5db0da1ea8f91e2b6a1
RUN dpkg --add-architecture i386 \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
       wine wine32:i386 wine64 xvfb xauth iproute2 procps util-linux fonts-liberation \
    && rm -rf /var/lib/apt/lists/*
RUN apt-get update && apt-get install -y --no-install-recommends imagemagick xdotool \
       libgl1-mesa-dri libgl1-mesa-dri:i386 \
    && rm -rf /var/lib/apt/lists/*
ENV WINEPREFIX=/tmp/wine WINEARCH=win32 WINEDEBUG=-all \
    WINEDLLOVERRIDES=mscoree,mshtml= DOTNET_ROLL_FORWARD=Major
COPY scripts/linux/server-lab-entry.sh /opt/server-lab-entry.sh
COPY scripts/linux/server-db-init.sh /opt/server-db-init.sh
WORKDIR /lab
ENTRYPOINT ["bash", "/opt/server-lab-entry.sh"]
