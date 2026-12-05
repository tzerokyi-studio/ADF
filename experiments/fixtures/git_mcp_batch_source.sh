#!/usr/bin/env bash
set -euo pipefail
mode="${1:?local or projects}"
case "$mode" in local|projects) ;; *) exit 2;; esac
root="$(git rev-parse --show-toplevel)"
tmp="$(mktemp -d "${RUNNER_TEMP:-/tmp}/adf-git-mcp.XXXXXX")"
name="adf-git-mcp-${mode}-$(basename "$tmp" | tr '[:upper:]' '[:lower:]')"
image="localhost/$name:proof"
if command -v podman >/dev/null && timeout 15s podman info >/dev/null 2>&1; then
  engine=podman
elif command -v docker >/dev/null && timeout 15s docker info >/dev/null 2>&1; then
  engine=docker
else
  rm -rf -- "$tmp"
  echo "ADF_GIT_MCP_SOURCE_UNKNOWN: no container engine"
  exit 3
fi
cleanup() {
  timeout --kill-after=2s 10s "$engine" container rm -f "$name" >/dev/null 2>&1 || true
  timeout --kill-after=5s 30s "$engine" image rm "$image" >/dev/null 2>&1 || true
  rm -rf -- "$tmp"
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
mkdir -p "$tmp/context/source"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0
if [[ "$mode" == local ]]; then
  upstream=https://github.com/modelcontextprotocol/servers.git
  revision=b502fd9fc711de7285977396db3b8a732d1c9f64
else
  upstream=https://github.com/github/github-mcp-server.git
  revision=1a3b6a7a9151343200f3566ac24ea5db29f7319e
fi
git init -q "$tmp/upstream"
timeout --kill-after=5s 120s git -C "$tmp/upstream" -c credential.helper= fetch --depth=1 "$upstream" "$revision"
test "$(git -C "$tmp/upstream" rev-parse FETCH_HEAD)" = "$revision"
if [[ "$mode" == local ]]; then
  git -C "$tmp/upstream" archive "$revision" src/git | tar -x -C "$tmp/context/source"
  mkdir "$tmp/context/adf"
  git -C "$root" archive HEAD tools/verify tools/transform tools/analyze experiments/fixtures/git_mcp_batch_probe.py | tar -x -C "$tmp/context/adf"
  cat > "$tmp/context/Containerfile" <<'EOF'
FROM docker.io/library/python:3.13-bookworm
RUN git --version && python -m pip install --no-cache-dir uv && uv --version
COPY source/src/git /source
RUN uv sync --locked --no-dev --project /source
COPY adf /adf
ENV PYTHONDONTWRITEBYTECODE=1
WORKDIR /tmp
ENTRYPOINT ["/source/.venv/bin/python","/adf/experiments/fixtures/git_mcp_batch_probe.py","local"]
EOF
else
  git -C "$tmp/upstream" archive "$revision" | tar -x -C "$tmp/context/source"
  cp "$root/experiments/fixtures/git_mcp_project_bridge.go" "$tmp/context/source/pkg/github/adf_source_wire_test.go"
  cat > "$tmp/context/Containerfile" <<'EOF'
FROM docker.io/library/golang:1.27.4-bookworm
COPY source /source
WORKDIR /source
RUN go version && go test -buildvcs=false -c -o /project.test ./pkg/github
ENV ADF_PROJECT_WIRE_OUT=/tmp/adf-project-wire.json
WORKDIR /source/pkg/github
ENTRYPOINT ["/bin/sh","-ec","/project.test -test.timeout=5m -test.run '^(TestADFSourceWireExport|TestTypedProjectsWireOutputs|TestTypedProjectsSequentialPagination|Test_ProjectsWrite_UpdateProjectItems_MixedOutcomeKeepsIsErrorFalse|Test_ProjectsWrite_UpdateProjectItems_TransportFailureAbortsLaterChunks)$' -test.v; printf 'ADF_PROJECT_WIRE='; cat /tmp/adf-project-wire.json; printf '\\n'"]
EOF
fi
timeout --kill-after=10s 600s "$engine" build --tag "$image" --file "$tmp/context/Containerfile" "$tmp/context"
timeout 15s "$engine" image inspect --format '{{.Id}}' "$image"
common=(--rm --init --network none --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777 --memory 6g --pids-limit 256 --name "$name")
if [[ "$mode" == local ]]; then
  timeout --kill-after=10s 180s "$engine" run "${common[@]}" "$image"
else
  timeout --kill-after=10s 360s "$engine" run "${common[@]}" "$image" | tee "$tmp/source.log"
  python3 - "$tmp/source.log" "$tmp/wire.json" <<'PY'
import sys,json
from pathlib import Path
rows=[x.removeprefix('ADF_PROJECT_WIRE=') for x in Path(sys.argv[1]).read_text().splitlines() if x.startswith('ADF_PROJECT_WIRE=')]
if len(rows)!=1: raise SystemExit('missing/ambiguous source wire')
Path(sys.argv[2]).write_text(json.dumps(json.loads(rows[0])))
PY
  python3 "$root/experiments/fixtures/git_mcp_batch_probe.py" projects "$tmp/wire.json"
fi
