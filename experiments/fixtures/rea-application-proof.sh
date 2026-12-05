#!/usr/bin/env bash
set -euo pipefail
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
if command -v podman >/dev/null && timeout 15s podman info >/dev/null; then
  engine=podman
elif command -v docker >/dev/null && timeout 15s docker info >/dev/null; then
  engine=docker
else
  echo 'REA_APPLICATION_BLOCKED: no usable container engine'
  exit 1
fi
tmp="$(mktemp -d)"
active_pid=""
owned_name=""
mode="${1:-applications}"
case "$mode" in applications|evidence|environment|rust-metadata|managed) ;; *) exit 2 ;; esac
base="localhost/adf-rea-app-static:$mode-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
live="localhost/adf-rea-app-live:$mode-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
container_names() {
  timeout --kill-after=2s 10s "$engine" container ls -a --format '{{.Names}}'
}
remove_owned() {
  local names
  [[ -n "$owned_name" ]] || return 0
  names="$(container_names)" || return 1
  if grep -Fxq -- "$owned_name" <<<"$names"; then
    timeout --kill-after=2s 10s "$engine" container rm -f "$owned_name" || return 1
  fi
  names="$(container_names)" || return 1
  if grep -Fxq -- "$owned_name" <<<"$names"; then
    return 1
  fi
  echo "REA_APPLICATION_CONTAINER_CLEANUP_PASS $owned_name"
  owned_name=""
}
cleanup() {
  local status=$?
  trap - EXIT
  trap '' INT TERM
  if [[ -n "$active_pid" ]]; then
    kill -TERM "$active_pid" 2>/dev/null || true
    wait "$active_pid" 2>/dev/null || true
  fi
  if ! remove_owned; then
    echo "REA_APPLICATION_CONTAINER_CLEANUP_INCOMPLETE $owned_name" >&2
    status=1
  fi
  local images=("$base")
  if [[ "$mode" == applications ]]; then images=("$live" "$base"); fi
  timeout --kill-after=5s 30s "$engine" image rm "${images[@]}" >/dev/null 2>&1 || {
    echo "REA_APPLICATION_IMAGE_CLEANUP_INCOMPLETE" >&2
    if [[ "$status" == 0 ]]; then status=1; fi
  }
  rm -rf "$tmp"
  exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
run_bounded() {
  local status=0
  "$@" &
  active_pid=$!
  wait "$active_pid" || status=$?
  active_pid=""
  return "$status"
}
run_owned() {
  local mode="$1" limit="$2" status=0 names name
  shift 2
  name="adf-rea-$mode-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT-${tmp##*/}"
  [[ -z "$owned_name" ]] || return 1
  names="$(container_names)" || return 1
  if grep -Fxq -- "$name" <<<"$names"; then
    echo "REA_APPLICATION_CONTAINER_NAME_COLLISION $name" >&2
    return 1
  fi
  owned_name="$name"
  echo "REA_APPLICATION_CONTAINER_START $name limit=$limit"
  run_bounded timeout --signal=TERM --kill-after=5s "$limit" "$engine" run --init --name "$name" "${common[@]}" "$@" || status=$?
  if ! remove_owned; then
    echo "REA_APPLICATION_CONTAINER_CLEANUP_INCOMPLETE $name" >&2
    return 1
  fi
  return "$status"
}
mkdir -p "$tmp/static/app"
cat > "$tmp/static/app/package.json" <<'JSON'
{"name":"adf-rea-app","version":"1.0.0","main":"main.js"}
JSON
cat > "$tmp/static/app/main.js" <<'JS'
const {app, BrowserWindow, ipcMain} = require("electron");
const path = require("node:path");
app.setPath("userData", "/tmp/adf-rea-user-data");
ipcMain.handle("fixture:quote", (_event, value) => Number(value) + 7);
app.whenReady().then(() => {
  const win = new BrowserWindow({webPreferences:{preload:path.join(__dirname,"preload.js"),contextIsolation:true,nodeIntegration:false}});
  win.loadFile("index.html");
});
JS
cat > "$tmp/static/app/preload.js" <<'JS'
const {contextBridge, ipcRenderer} = require("electron");
contextBridge.exposeInMainWorld("fixture", {quote: value => ipcRenderer.invoke("fixture:quote",value)});
JS
cat > "$tmp/static/app/renderer.js" <<'JS'
document.querySelector("#run").addEventListener("click", async () => {
  document.querySelector("#result").textContent = String(await window.fixture.quote(5));
});
JS
cat > "$tmp/static/app/index.html" <<'HTML'
<!doctype html><meta charset="utf-8"><title>ADF fixture</title><button id="run">Run</button><output id="result"></output><script src="renderer.js"></script>
HTML
cp experiments/fixtures/rea-application-proof.mjs "$tmp/static/proof.mjs"
cp experiments/fixtures/rea-evidence-proof.mjs "$tmp/static/evidence.mjs"
cp experiments/fixtures/rea-environment-proof.mjs "$tmp/static/environment.mjs"
mkdir "$tmp/static/artifacts"
if [[ "$mode" == managed ]]; then
  cp experiments/fixtures/rea-managed-proof.mjs "$tmp/static/artifacts/managed.mjs"
  cat > "$tmp/static/artifacts/fixture.cs" <<'CS'
namespace Adf {
  public static class Fixture {
    public static int Added(int x) { return x * 17 + 77; }
    public const int Marker = 23942;
    public static int Stable(int x) { return x * 3 + 7; }
    public static int Changed(int x) {
      return x + 10;
      return x + 5;
    }
    public static int Caller(int x) { return Stable(x); }
    public static int Removed(int x) { return x * 13 + 99; }
  }
}
CS
fi
if [[ "$mode" == rust-metadata ]]; then
  printf '%s\n' 'fn main() { println!("ADF owned fixture"); }' > "$tmp/plain.rs"
  rustc --edition=2024 "$tmp/plain.rs" -o "$tmp/static/artifacts/plain.elf"
  python3 - "$tmp/metadata.bin" <<'PY'
import json, sys, zlib
payload = {"packages": [
    {"name":"adf-dep","version":"1","source":"crates.io","features":[]},
    {"name":"adf-dep","version":"2","source":"crates.io","dependencies":[0]},
    {"name":"adf-app","version":"1","source":"local","dependencies":[0,1],"root":True}
]}
with open(sys.argv[1], "wb") as f:
    f.write(zlib.compress(json.dumps(payload, separators=(",",":")).encode()))
PY
  objcopy --add-section ".dep-v0=$tmp/metadata.bin" "$tmp/static/artifacts/plain.elf" "$tmp/static/artifacts/audited.elf"
  cp experiments/fixtures/rea-rust-metadata-proof.mjs "$tmp/static/artifacts/rust-metadata.mjs"
fi
cat > "$tmp/static/Containerfile" <<'DOCKER'
FROM docker.io/library/node:24.22.1-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends procps ca-certificates curl unzip && rm -rf /var/lib/apt/lists/*
RUN npm install --ignore-scripts --no-audit --no-fund --prefix /opt/provider rea-agents@6.10.1 @electron/asar@4.3.4
COPY app /opt/proof/app
COPY proof.mjs evidence.mjs /opt/proof/
ARG ADF_PROOF_MODE=applications
RUN if [ "$ADF_PROOF_MODE" = environment ]; then npm install --ignore-scripts --no-audit --no-fund --prefix /opt/witness @modelcontextprotocol/client@2.3.1; fi
COPY environment.mjs /opt/witness/environment.mjs
COPY artifacts /opt/artifacts
RUN if [ "$ADF_PROOF_MODE" = managed ]; then apt-get update && apt-get install -y --no-install-recommends mono-mcs && rm -rf /var/lib/apt/lists/* && mkdir -p /opt/artifacts/left /opt/artifacts/right && mcs -target:library -optimize+ -out:/opt/artifacts/left/Fixture.dll /opt/artifacts/fixture.cs && mcs -target:library -optimize+ -define:RIGHT -out:/opt/artifacts/right/Fixture.dll /opt/artifacts/fixture.cs && sha256sum /opt/artifacts/left/Fixture.dll /opt/artifacts/right/Fixture.dll; fi
RUN /opt/provider/node_modules/.bin/asar pack /opt/proof/app /opt/proof/app.asar && sha256sum /opt/proof/app.asar /opt/provider/package-lock.json
ENV HOME=/tmp XDG_CACHE_HOME=/tmp/rea-cache XDG_CONFIG_HOME=/tmp/rea-config XDG_DATA_HOME=/tmp/rea-data
WORKDIR /tmp
USER node
ENTRYPOINT ["node", "/opt/proof/proof.mjs"]
DOCKER
run_bounded timeout --kill-after=10s "$([[ "$mode" == managed ]] && echo 360s || echo 180s)" "$engine" build --build-arg "ADF_PROOF_MODE=$mode" --tag "$base" --file "$tmp/static/Containerfile" "$tmp/static"
timeout 15s "$engine" image inspect --format '{{.Id}}' "$base"
common=(--rm --network none --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777 --memory 4g --pids-limit 256)
if [[ "$mode" == managed ]]; then
  run_owned managed 240s --entrypoint node "$base" /opt/artifacts/managed.mjs
  exit 0
fi
if [[ "$mode" == rust-metadata ]]; then
  run_owned rust-metadata 240s --entrypoint node "$base" /opt/artifacts/rust-metadata.mjs
  exit 0
fi
if [[ "$mode" == environment ]]; then
  run_owned environment 240s --entrypoint node "$base" /opt/witness/environment.mjs
  exit 0
fi
if [[ "$mode" == evidence ]]; then
  run_owned evidence 240s --entrypoint node "$base" /opt/proof/evidence.mjs
  exit 0
fi
run_owned static 150s "$base" static
mkdir "$tmp/live"
cat > "$tmp/live/Containerfile" <<DOCKER
FROM $base
USER root
RUN apt-get update && apt-get install -y --no-install-recommends xvfb xauth libgtk-3-0 libnss3 libasound2 libgbm1 libxss1 libx11-xcb1 libxcomposite1 libxdamage1 libxrandr2 libxtst6 libdrm2 libatk-bridge2.0-0 libatspi2.0-0 libglib2.0-0 libcups2 libdbus-1-3 fonts-liberation && rm -rf /var/lib/apt/lists/*
RUN mkdir /opt/electron && \
    curl --fail --location --retry 2 --output /tmp/electron.zip 'https://github.com/electron/electron/releases/download/v44.7.0/electron-v44.7.0-linux-x64.zip' && \
    echo '3ae7d5bdad61c664486c6ab61361dd084d064c8c08af8d13a687096e18ce555a  /tmp/electron.zip' | sha256sum -c - && \
    unzip -q /tmp/electron.zip -d /opt/electron && rm /tmp/electron.zip
USER node
ENTRYPOINT ["xvfb-run", "-a", "node", "/opt/proof/proof.mjs"]
DOCKER
echo "REA_APPLICATION_LIVE_BUILD_START $(date -u +%FT%TZ)"
run_bounded timeout --kill-after=10s 360s "$engine" build --tag "$live" --file "$tmp/live/Containerfile" "$tmp/live"
echo "REA_APPLICATION_LIVE_BUILD_FINISH $(date -u +%FT%TZ)"
timeout 15s "$engine" image inspect --format '{{.Id}}' "$live"
run_owned ready 30s "$live" ready
status=0
run_owned timeout-control 2s --entrypoint /bin/sh "$live" -c 'sleep 60' || status=$?
test "$status" -eq 124
echo "REA_APPLICATION_TIMEOUT_CONTROL_PASS"
run_owned live 210s "$live" live
