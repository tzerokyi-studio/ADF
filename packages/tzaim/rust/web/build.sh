#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-12}"
export CARGO_TARGET_DIR="$PWD/target"
toolchain=1.99.1
version=0.2.130
out="$PWD/target/tzaim-playground"
rustup target add --toolchain "$toolchain" wasm32-unknown-unknown
if ! command -v wasm-bindgen >/dev/null || [[ "$(wasm-bindgen --version)" != "wasm-bindgen $version" ]]; then
    cli="$CARGO_TARGET_DIR/tzaim-wasm-cli-$version"
    if [[ ! -x "$cli/bin/wasm-bindgen" ]]; then
        cargo "+$toolchain" install wasm-bindgen-cli --version "$version" --locked --root "$cli"
    fi
    export PATH="$cli/bin:$PATH"
fi
test "$(wasm-bindgen --version)" = "wasm-bindgen $version"
cargo "+$toolchain" build --locked --release --target wasm32-unknown-unknown -p tzaim-ui --features gallery --example gallery
mkdir -p "$out"
wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/examples/gallery.wasm"
wasm-bindgen --target web --out-dir "$out" --out-name gallery "$wasm"
cp web/index.html "$out/index.html"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
rm -f "$out/playground-offline.html"
if wasm-bindgen --target no-modules --out-dir "$tmp" --out-name gallery "$wasm"; then
    python3 - "$tmp" "$out" <<'PY'
from pathlib import Path
import base64, sys
src, out = map(Path, sys.argv[1:])
js = (src / "gallery.js").read_text().replace("</script", "<\\/script")
wasm = base64.b64encode((src / "gallery_bg.wasm").read_bytes()).decode("ascii")
html = (out / "index.html").read_text()
start = html.index('<script type="module">')
end = html.index("</script>", start) + len("</script>")
script = ("<script>\n" + js + "\n(async()=>{try {"
          "const bytes=Uint8Array.from(atob('" + wasm + "'),c=>c.charCodeAt(0));"
          "await wasm_bindgen({module_or_path:bytes});"
          "}catch(e){document.getElementById('status').textContent='WASM loading failed: '+e;}})();\n</script>")
(out / "playground-offline.html").write_text(html[:start] + script + html[end:])
PY
fi
printf 'Static gallery: %s\n' "$out"
