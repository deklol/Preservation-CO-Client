# Static Flash reference inspection. No Adobe runtime or game scripts are executed.
FROM eclipse-temurin:25-jdk-noble@sha256:4ddc1a8bdaf283421df5487411aff10b797ccf1e06a339041005114c8f489b5c
RUN apt-get update && apt-get install -y --no-install-recommends libfontconfig1 fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*
COPY references/tool-downloads/ffdec_26.6.0.zip /tmp/ffdec.zip
RUN echo "91ca988d223ba111e0c73b70b2c4929e1d042083cae9c5be13bf605c5f5c2615  /tmp/ffdec.zip" | sha256sum --check \
    && mkdir /opt/ffdec && cd /opt/ffdec && jar xf /tmp/ffdec.zip && rm /tmp/ffdec.zip
WORKDIR /evidence
COPY scripts/linux/flash-entry.sh /opt/flash-entry.sh
ENTRYPOINT ["bash", "/opt/flash-entry.sh"]
