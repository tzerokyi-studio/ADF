#!/usr/bin/env bash
set -euo pipefail
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
if command -v podman >/dev/null && podman info >/dev/null; then
  engine=podman
elif command -v docker >/dev/null && docker info >/dev/null; then
  engine=docker
else
  echo 'REA_ANDROID_BLOCKED: no usable container engine'
  exit 1
fi
tmp="$(mktemp -d)"
image="localhost/adf-rea-android:$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
cleanup() {
  "$engine" image rm "$image" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
cp experiments/fixtures/rea-android-proof.mjs "$tmp/proof.mjs"
cat > "$tmp/Containerfile" <<'DOCKER'
FROM docker.io/library/node:24.22.1-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends procps ca-certificates curl openjdk-17-jdk-headless && rm -rf /var/lib/apt/lists/*
RUN npm install --ignore-scripts --no-audit --no-fund --prefix /opt/provider rea-agents@6.10.1
RUN mkdir -p /opt/proof && \
    curl --fail --location --retry 2 --output /opt/proof/jadx.jar 'https://github.com/1013503897/jadx-headless-mcp/releases/download/v0.7.1/jadx-headless-mcp-0.7.1-all.jar' && \
    echo '6e5eacf500b64292bfb73c49797c1958f6ee44646e43e868039ae7feb573ff75  /opt/proof/jadx.jar' | sha256sum -c - && \
    curl --fail --location --retry 2 --output /opt/proof/ApiDemos-debug.apk 'https://github.com/appium/android-apidemos/releases/download/v6.0.18/ApiDemos-debug.apk' && \
    echo 'a9eecf37b26cd084855c530db81c2bb1b91f4c1b095a04f47aa7c20e2791f686  /opt/proof/ApiDemos-debug.apk' | sha256sum -c -
COPY proof.mjs /opt/proof/
ENV HOME=/tmp XDG_CACHE_HOME=/tmp/rea-cache XDG_CONFIG_HOME=/tmp/rea-config XDG_DATA_HOME=/tmp/rea-data REA_JADX_MCP_JAR=/opt/proof/jadx.jar REA_JADX_HEAP_MIB=2048 REA_JADX_ACTIVE_PROCESSOR_COUNT=4
WORKDIR /tmp
USER node
ENTRYPOINT ["node", "/opt/proof/proof.mjs"]
DOCKER
"$engine" build --tag "$image" --file "$tmp/Containerfile" "$tmp"
"$engine" image inspect --format '{{.Id}}' "$image"
"$engine" run --rm --network none --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777 --memory 5g --pids-limit 256 "$image"
