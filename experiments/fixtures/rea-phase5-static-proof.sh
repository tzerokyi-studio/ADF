#!/usr/bin/env bash
set -euo pipefail
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
if command -v podman >/dev/null && podman info >/dev/null; then engine=podman
elif command -v docker >/dev/null && docker info >/dev/null; then engine=docker
else echo "REA_PHASE5_BLOCKED: no usable container engine"; exit 1; fi
tmp="$(mktemp -d)"
image="localhost/adf-rea-phase5-static:$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
name="adf-rea-phase5-static-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
cleanup() {
  "$engine" rm -f "$name" >/dev/null 2>&1 || true
  "$engine" image rm "$image" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
names="$("$engine" container ls -a --format '{{.Names}}')"
if grep -Fxq "$name" <<< "$names"; then echo "Owned name already exists"; trap - EXIT; rm -rf "$tmp"; exit 1; fi
cp experiments/fixtures/rea-phase5-static-proof.mjs "$tmp/proof.mjs"
cat > "$tmp/Containerfile" <<'DOCKER'
FROM docker.io/library/node:24.22.1-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends python3 ca-certificates procps && rm -rf /var/lib/apt/lists/*
RUN npm install --ignore-scripts --no-audit --no-fund --prefix /opt/provider rea-agents@6.10.1 && sha256sum /opt/provider/package-lock.json
COPY proof.mjs /opt/proof/proof.mjs
ENV HOME=/tmp XDG_CACHE_HOME=/tmp/rea-cache XDG_CONFIG_HOME=/tmp/rea-config XDG_DATA_HOME=/tmp/rea-data
WORKDIR /tmp
USER node
ENTRYPOINT ["node","/opt/proof/proof.mjs"]
DOCKER
"$engine" build --tag "$image" --file "$tmp/Containerfile" "$tmp"
"$engine" image inspect --format '{{.Id}}' "$image"
status=0
timeout --kill-after=15s 1800s "$engine" run --rm --name "$name" --network none --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777 --memory 6g --cpus 12 --pids-limit 256 --env "ADF_REA_PHASE5_SLICES=${ADF_REA_PHASE5_SLICES:-}" "$image" || status=$?
names="$("$engine" container ls -a --format '{{.Names}}')"
if grep -Fxq "$name" <<< "$names"; then "$engine" rm -f "$name"; fi
names="$("$engine" container ls -a --format '{{.Names}}')"
if grep -Fxq "$name" <<< "$names"; then exit 1; fi
echo "REA_PHASE5_CONTAINER_CLEANUP_PASS $name"
exit "$status"
