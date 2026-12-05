#!/usr/bin/env bash
set -euo pipefail
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
mode="${1:-reconstruction}"
case "$mode" in reconstruction|matching) ;; *) exit 2 ;; esac
if command -v podman >/dev/null && podman info >/dev/null; then
  engine=podman
elif command -v docker >/dev/null && docker info >/dev/null; then
  engine=docker
else
  echo 'REA_NATIVE_BLOCKED: no usable container engine'
  exit 1
fi
tmp="$(mktemp -d)"
base="localhost/adf-rea-native-base:$mode-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
deep="localhost/adf-rea-native-deep:$mode-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
cleanup() {
  "$engine" image rm "$deep" "$base" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
mkdir "$tmp/input"
mkdir "$tmp/input/matching"
if [[ "$mode" == matching ]]; then
  cp experiments/fixtures/rea-native-matching-proof.mjs "$tmp/input/matching/proof.mjs"
  cat > "$tmp/match.c" <<'C'
FN int adf_stable(int x) { return x * 3 + 7; }
FN int adf_changed(int x) { return x + VERSION * 5; }
FN int adf_old(int x) { return x ^ 0x13579; }
FN int adf_removed(int x) { return x * 13 + 99; }
int main(void) { return adf_old(adf_removed(adf_stable(adf_changed(2)))); }
FN int adf_new(int x) { return x ^ 0x13579; }
FN int adf_added(int x) { return x * 17 + 77; }
int main(void) { return adf_new(adf_added(adf_stable(adf_changed(2)))); }
C
  cc -O2 -g0 -fno-pie -no-pie -DVERSION=1 "$tmp/match.c" -o "$tmp/input/matching/left"
  cc -O2 -g0 -fno-pie -no-pie -DVERSION=2 "$tmp/match.c" -o "$tmp/input/matching/right"
  sha256sum "$tmp/input/matching/left" "$tmp/input/matching/right"
  cp experiments/fixtures/rea-native-ambiguity-proof.mjs "$tmp/input/matching/ambiguity.mjs"
  cat > "$tmp/ambiguity.c" <<'C'
// Keep a real named internal call with a literal argument in both builds.
__attribute__((noipa,used)) int adf_marker(const char *s) { return (unsigned char)s[0]; }
FN int adf_lalias1(int x) { return x + 42; }
FN int adf_lalias2(int x) { return x + 42; }
FN int adf_lrename(int x) { return x ^ 0x32457; }
FN int adf_lbehavior(int x) { return adf_marker("ADF structural fixture marker") + x + 7; }
FN int adf_lexternal(int x) { puts("ADF external fixture marker"); return x + 7; }
int main(int argc, char **argv) {
  int x = argc > 1 ? atoi(argv[1]) : 2;
  return adf_lalias1(x) + adf_lalias2(x+1) + adf_lrename(x) + adf_lbehavior(x) + adf_lexternal(x);
}
FN int adf_ralias1(int x) { return x + 42; }
FN int adf_ralias2(int x) { return x + 42; }
FN int adf_rrename(int x) { return x ^ 0x32457; }
FN int adf_rbehavior(int x) { return adf_marker("ADF structural fixture marker") + x + 8; }
FN int adf_rexternal(int x) { puts("ADF external fixture marker"); return x + 8; }
int main(int argc, char **argv) {
  int x = argc > 1 ? atoi(argv[1]) : 2;
  return adf_ralias1(x) + adf_ralias2(x+1) + adf_rrename(x) + adf_rbehavior(x) + adf_rexternal(x);
}
C
  for v in 1 2; do
    cc -O2 -g0 -fno-ipa-icf -fno-pie -no-pie -DVERSION="$v" "$tmp/ambiguity.c" -o "$tmp/input/matching/ambiguity-$v"
  done
  cp "$tmp/input/matching/ambiguity-2" "$tmp/input/matching/ambiguity-stripped"
  nm --defined-only "$tmp/input/matching/ambiguity-2" | awk '$3 == "adf_rrename" {print "0x"$1}' > "$tmp/input/matching/stripped-entry.txt"
  test "$(wc -l < "$tmp/input/matching/stripped-entry.txt")" -eq 1
  strip --strip-all "$tmp/input/matching/ambiguity-stripped"
  readelf --sections --wide "$tmp/input/matching/ambiguity-stripped" > "$tmp/stripped-sections.txt"
  if grep -q '[.]symtab' "$tmp/stripped-sections.txt"; then exit 1; fi
  sha256sum "$tmp/input/matching/ambiguity-1" "$tmp/input/matching/ambiguity-2" "$tmp/input/matching/ambiguity-stripped"
fi
cat > "$tmp/original.c" <<'C'
static __attribute__((noinline)) uint32_t adjust(uint32_t x) {
    return (x ^ 0x37u) + 11u;
}
__attribute__((noinline)) uint32_t adf_quote(uint32_t x) {
    return adjust(x) ^ 0x55u;
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    char *end = 0;
    unsigned long n = strtoul(argv[1], &end, 10);
    if (!argv[1][0] || *end || n > 255) return 2;
    printf("%u\n", adf_quote((uint32_t)n));
    return 0;
}
C
cc --version | head -n 1
cc -O0 -fno-inline -fno-pie -no-pie -Wl,--export-dynamic "$tmp/original.c" -o "$tmp/input/authority"
strip --strip-all "$tmp/input/authority"
rm "$tmp/original.c"
sha256sum "$tmp/input/authority"
readelf --dyn-syms --wide "$tmp/input/authority"
if readelf --sections --wide "$tmp/input/authority" | grep -q '[.]symtab'; then
  echo 'Unexpected ordinary symbol table'
  exit 1
fi
readelf --dyn-syms --wide "$tmp/input/authority" | grep -q ' adf_quote$'
if readelf --dyn-syms --wide "$tmp/input/authority" | grep -q ' adjust$'; then
  echo 'Unexpected helper export'
  exit 1
fi
printf 'not an ELF file\n' > "$tmp/input/invalid"
cp experiments/fixtures/rea-native-proof.mjs "$tmp/input/proof.mjs"
cat > "$tmp/input/Containerfile" <<'DOCKER'
FROM docker.io/library/node:24.22.1-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends procps python3-venv binutils ca-certificates curl unzip libfontconfig1 libfreetype6 && rm -rf /var/lib/apt/lists/*
RUN python3 -m venv /opt/elf-env && /opt/elf-env/bin/pip install --disable-pip-version-check pwntools==4.15.0 pyelftools==0.33 unicorn==2.1.2
RUN npm install --ignore-scripts --no-audit --no-fund --prefix /opt/provider rea-agents@6.10.1
COPY authority invalid proof.mjs /opt/proof/
COPY matching /opt/matching/
ENV REA_PWNTOOLS_PYTHON=/opt/elf-env/bin/python HOME=/tmp XDG_CACHE_HOME=/tmp/rea-cache XDG_CONFIG_HOME=/tmp/rea-config XDG_DATA_HOME=/tmp/rea-data TERM=xterm
WORKDIR /tmp
USER node
ENTRYPOINT ["node", "/opt/proof/proof.mjs"]
DOCKER
"$engine" build --tag "$base" --file "$tmp/input/Containerfile" "$tmp/input"
"$engine" image inspect --format '{{.Id}}' "$base"
common=(--rm --network none --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:rw,exec,nosuid,nodev,mode=1777 --memory 6g --pids-limit 256)
if [[ "$mode" == reconstruction ]]; then
  "$engine" run "${common[@]}" "$base" static | tee "$tmp/static.log"
fi
mkdir "$tmp/deep"
cat > "$tmp/deep/Containerfile" <<DOCKER
FROM $base
USER root
RUN mkdir -p /opt/jdk /opt/ghidra && \
    curl --fail --location --retry 2 --output /tmp/jdk.tar.gz 'https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk_x64_linux_hotspot_25.0.5.1_2.tar.gz' && \
    echo '760f91b22c3efc9bd1b64ff950598231be82928cc807e30691a0e7a2995a62c0  /tmp/jdk.tar.gz' | sha256sum -c - && \
    tar -xzf /tmp/jdk.tar.gz -C /opt/jdk --strip-components=1 && rm /tmp/jdk.tar.gz
RUN curl --fail --location --retry 2 --output /tmp/ghidra.zip 'https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_12.2_build/ghidra_12.2_PUBLIC_20261016.zip' && \
    echo '2c2cd776db3c1f6a097ba418922378ac3649cadd5e844a6f5f088ae628a7be67  /tmp/ghidra.zip' | sha256sum -c - && \
    unzip -q /tmp/ghidra.zip -d /opt/ghidra && rm /tmp/ghidra.zip
ENV JAVA_HOME=/opt/jdk GHIDRA_INSTALL_DIR=/opt/ghidra/ghidra_12.2_PUBLIC PATH=/opt/jdk/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
ARG ADF_NATIVE_MODE=reconstruction
RUN if [ "\$ADF_NATIVE_MODE" = matching ]; then npm install --ignore-scripts --no-audit --no-fund --prefix /opt/matching @modelcontextprotocol/client@2.3.1; fi
USER node
DOCKER
"$engine" build --build-arg "ADF_NATIVE_MODE=$mode" --tag "$deep" --file "$tmp/deep/Containerfile" "$tmp/deep"
"$engine" image inspect --format '{{.Id}}' "$deep"
if [[ "$mode" == matching ]]; then
  name="adf-rea-match-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
  names="$("$engine" container ls -a --format '{{.Names}}')"
  if grep -Fxq "$name" <<< "$names"; then exit 1; fi
  status=0
  timeout --kill-after=15s 600s "$engine" run "${common[@]}" --name "$name" --entrypoint /bin/sh "$deep" -c '
    old=0; new=0
    node /opt/matching/proof.mjs || old=$?
    node /opt/matching/ambiguity.mjs || new=$?
    echo "REA_NATIVE_BATCH_STATUS original=$old ambiguity=$new"
    test "$old" -eq 0 && test "$new" -eq 0
  ' | tee "$tmp/matching.log" || status=$?
  names="$("$engine" container ls -a --format '{{.Names}}')"
  if grep -Fxq "$name" <<< "$names"; then
    "$engine" rm -f "$name"
  fi
  names="$("$engine" container ls -a --format '{{.Names}}')"
  if grep -Fxq "$name" <<< "$names"; then exit 1; fi
  echo "REA_NATIVE_MATCH_CLEANUP_PASS $name"
  if [[ "$status" -eq 0 ]]; then
    rustup run 1.99.1 rustc --edition=2024 -D warnings experiments/fixtures/rea-native-correspondence-fixture.rs -o "$tmp/native-fixture"
    python3 experiments/fixtures/rea-native-correspondence-parity.py "$tmp/matching.log" "$tmp/native-fixture" "$tmp/input/matching/ambiguity-1" "$tmp/input/matching/ambiguity-2"
  fi
  exit "$status"
fi
"$engine" run "${common[@]}" "$deep" deep | tee "$tmp/deep.log"

python3 experiments/fixtures/rea-native-reconstruct.py "$tmp/static.log" "$tmp/deep.log" "$tmp/input/authority" "$tmp/reconstruction.rs" "$tmp/reconstruction.tsv"
rustc --edition=2024 -D warnings "$tmp/reconstruction.rs" -o "$tmp/reconstruction"
ADF_REA_NATIVE_AUTHORITY="$tmp/input/authority" ADF_REA_NATIVE_CANDIDATE="$tmp/reconstruction" ADF_REA_NATIVE_CONTRACT="$tmp/reconstruction.tsv" cargo test --manifest-path packages/rustify/Cargo.toml --locked -p rustify-gate --test adf_composition rea_native_static_reconstruction -- --ignored --nocapture
