# Repository-local REA 7.0.0 static analysis image; see docs/rea.md for provenance.
FROM node:24.22.1-bookworm-slim@sha256:be8204d4bd327363357f532187b752ff62759c31bedf98e9e18fc08c9cbd605c AS node
FROM eclipse-temurin:25-jdk-noble@sha256:4ddc1a8bdaf283421df5487411aff10b797ccf1e06a339041005114c8f489b5c
COPY --from=node /usr/local/ /usr/local/
COPY references/tool-downloads/ghidra_12.2.zip /tmp/ghidra.zip
RUN echo "2c2cd776db3c1f6a097ba418922378ac3649cadd5e844a6f5f088ae628a7be67  /tmp/ghidra.zip" | sha256sum --check \
    && mkdir /opt/ghidra \
    && cd /opt/ghidra \
    && jar xf /tmp/ghidra.zip \
    && chmod +x ghidra_12.2_PUBLIC/support/analyzeHeadless ghidra_12.2_PUBLIC/Ghidra/Features/Decompiler/os/linux_x86_64/decompile \
    && rm /tmp/ghidra.zip
COPY references/tool-downloads/rea-agents-7.0.0.tgz /tmp/rea-agents.tgz
RUN node -e 'const fs=require("node:fs"),crypto=require("node:crypto");if(crypto.createHash("sha512").update(fs.readFileSync("/tmp/rea-agents.tgz")).digest("base64")!=="aIQx6EVG94lYF0B6CR9LZY0Su+rfhekljIgEdCrAvB/YwIeL9heJYgDDXvKn/2XIbuggNLAs512JmWmAodGMng==")throw Error("REA package integrity mismatch")'
RUN apt-get update && apt-get install -y --no-install-recommends libarchive-tools \
    && rm -rf /var/lib/apt/lists/* \
    && npm install --global /tmp/rea-agents.tgz --omit=optional --no-audit --no-fund \
    && rea --version && rea-agents --version \
    && rm /tmp/rea-agents.tgz
ENV GHIDRA_INSTALL_DIR=/opt/ghidra/ghidra_12.2_PUBLIC
ENV REA_ANALYSIS_PROVIDER=ghidra
ENV REA_GHIDRA_CHECKPOINT_DIR=/evidence/checkpoints/rea7.0.0
ENV REA_GHIDRA_STARTUP_TIMEOUT_MS=1800000
WORKDIR /evidence
ENTRYPOINT ["rea"]
