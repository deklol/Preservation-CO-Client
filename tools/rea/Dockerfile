# Reproduced from the supplied FelixCo REA recipe; uses only a repository-local cache.
FROM node:24.22.1-bookworm-slim AS node
FROM eclipse-temurin:25-jdk-noble
COPY --from=node /usr/local/ /usr/local/
COPY references/tool-downloads/ghidra_12.2.zip /tmp/ghidra.zip
RUN echo "2c2cd776db3c1f6a097ba418922378ac3649cadd5e844a6f5f088ae628a7be67  /tmp/ghidra.zip" | sha256sum --check \
    && mkdir /opt/ghidra \
    && cd /opt/ghidra \
    && jar xf /tmp/ghidra.zip \
    && chmod +x ghidra_12.2_PUBLIC/support/analyzeHeadless ghidra_12.2_PUBLIC/Ghidra/Features/Decompiler/os/linux_x86_64/decompile \
    && rm /tmp/ghidra.zip
RUN apt-get update && apt-get install -y --no-install-recommends libarchive-tools \
    && rm -rf /var/lib/apt/lists/* \
    && npm install --global rea-agents@6.10.1 --omit=optional --no-audit --no-fund
ENV GHIDRA_INSTALL_DIR=/opt/ghidra/ghidra_12.2_PUBLIC
ENV REA_ANALYSIS_PROVIDER=ghidra
ENV REA_GHIDRA_CHECKPOINT_DIR=/evidence/checkpoints
ENV REA_GHIDRA_STARTUP_TIMEOUT_MS=1800000
WORKDIR /evidence
ENTRYPOINT ["rea"]
