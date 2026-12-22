#!/bin/sh
# build.sh: one command for everything in the tenon project.
#
# Project: tenon (fork of paperback).
#
# @usage  ./build.sh test    run all Rust tests
#         ./build.sh build   build the web app into dist/
#         ./build.sh serve   build, then serve dist/ at http://localhost:8377
#         ./build.sh clean   delete dist/ and target/
# @env    PORT   port for "serve" (default 8377)
# @exit   0 on success; non-zero if a step fails (the script stops there)
#
# Needs: Rust with the wasm32-unknown-unknown target, and the wasm-bindgen
# command-line tool in the exact version named below. See README.md, "Set up".
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-21

set -eu

# Run from the folder this script is in, whatever folder it was called from.
cd "$(dirname "$0")"

# Optional machine-specific settings (for example a PATH for Rust). The file is
# not in git; see README.md, "Set up".
if [ -f ./.local-env.sh ]; then
    . ./.local-env.sh
fi

# Must equal the wasm-bindgen version in pkg/tenon-web/Cargo.toml. The tool
# refuses to run if the two differ.
WASM_BINDGEN_VERSION="0.2.130"
WASM="target/wasm32-unknown-unknown/release/tenon_web.wasm"

# Prints a SHA-256 fingerprint line for each file given (works on macOS and Linux).
# @param $@ files to fingerprint
sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}

# Runs every Rust test: upstream paperback-core's and tenon-web's.
run_tests() {
    cargo test --workspace
}

# Builds the web app into dist/.
run_build() {
    if ! command -v wasm-bindgen >/dev/null 2>&1; then
        echo "wasm-bindgen is not installed. Run:" >&2
        echo "  cargo install wasm-bindgen-cli --version $WASM_BINDGEN_VERSION --locked" >&2
        exit 1
    fi
    found="$(wasm-bindgen --version | awk '{print $2}')"
    if [ "$found" != "$WASM_BINDGEN_VERSION" ]; then
        echo "wasm-bindgen is version $found; this project needs $WASM_BINDGEN_VERSION." >&2
        exit 1
    fi

    # 1. Rust -> WebAssembly.
    cargo build -p tenon-web --target wasm32-unknown-unknown --release

    # 2. Start from an empty dist/ so no stale file survives.
    rm -rf dist
    mkdir -p dist/pkg
    cp web/index.html web/style.css web/app.js web/sw.js web/icon.svg web/manifest.webmanifest dist/

    # 3. Generate the JavaScript glue next to the .wasm file.
    #    --target web: plain browser modules, no bundler needed.
    wasm-bindgen "$WASM" --target web --no-typescript --out-dir dist/pkg

    # 4. Stamp the service worker with a fingerprint of the build, so browsers
    #    notice a new version (see web/sw.js).
    stamp="$(cat dist/index.html dist/style.css dist/app.js dist/pkg/tenon_web.js dist/pkg/tenon_web_bg.wasm | sha256_of | cut -c1-16)"
    sed "s/__BUILD__/$stamp/" web/sw.js > dist/sw.js

    # 5. List every file's fingerprint, so anyone can compare a hosted copy
    #    with their own build.
    (cd dist && find . -type f ! -name SHA256SUMS | sort | while read -r file; do sha256_of "$file"; done > SHA256SUMS)

    echo "Built dist/ (build $stamp)."
}

# Serves dist/ on this computer only. localhost counts as a "secure context",
# so the camera and the service worker work there.
run_serve() {
    run_build
    port="${PORT:-8377}"
    echo "Open http://localhost:$port  (Ctrl-C to stop)"
    python3 -m http.server "$port" --bind 127.0.0.1 --directory dist
}

case "${1:-}" in
    test)  run_tests ;;
    build) run_build ;;
    serve) run_serve ;;
    clean) rm -rf dist target ;;
    *)
        echo "usage: ./build.sh test|build|serve|clean" >&2
        exit 2
        ;;
esac
