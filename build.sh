#!/bin/sh
# build.sh: one command for everything in the tenon project.
#
# Project: tenon (fork of paperback).
#
# @usage  ./build.sh test    run all Rust tests
#         ./build.sh build   build the web app into dist/
#         ./build.sh serve   build, then serve dist/ at http://localhost:8377
#         ./build.sh check-paper   prove the recovery steps printed on the PDFs work
#         ./build.sh example       remake the worked example in examples/2-of-3
#         ./build.sh simulate      build, then drive the app in Chrome, Firefox and Safari
#                                  like people would (docs/simulations/README.md)
#         ./build.sh publish       build, then put dist/ on the public website (GitHub Pages)
#         ./build.sh clean   delete dist/ and target/
# @env    PORT   port for "serve" (default 8377)
# @exit   0 on success; non-zero if a step fails (the script stops there)
#
# Needs: Rust with the wasm32-unknown-unknown target, and the wasm-bindgen
# command-line tool in the exact version named below. See README.md, "Set up".
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-22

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

# Prints the path of the BIP-39 English word list (2048 words).
# It ships inside the tiny-bip39 crate that cargo has already downloaded;
# this asks cargo where that crate is.
wordlist_path() {
    manifest="$(cargo metadata --format-version 1 | python3 -c '
import json, sys
for package in json.load(sys.stdin)["packages"]:
    if package["name"] == "tiny-bip39":
        print(package["manifest_path"])')"
    echo "$(dirname "$manifest")/src/langs/english.txt"
}

# Remakes the worked example in examples/2-of-3: a fresh 2-of-3 backup of a
# public example secret plus a break-glass set, as PDFs, a picture of every
# page, values.json, and a README that walks through every number.
# Needs pdftoppm (from poppler: "brew install poppler") for the pictures and
# the Python package "cryptography". Keys are random, so every run replaces
# the whole example with a different one.
run_example() {
    folder=examples/2-of-3
    cargo build -q -p tenon-web --example make_example
    rm -rf "$folder"
    mkdir -p "$folder/pages"
    # The PDF code prints a debug copy of the main document; it is not needed here.
    target/debug/examples/make_example "$folder" >/dev/null
    for pdf in "$folder"/*.pdf; do
        # 72 dots per inch, grey: small files that still show the layout.
        # The PDFs themselves are the full-quality copies.
        pdftoppm -r 72 -gray -png "$pdf" "$folder/pages/$(basename "$pdf" .pdf)"
    done
    python3 tools/explain_example.py "$(wordlist_path)" "$folder"
    python3 tools/check_printed_algorithm.py "$(wordlist_path)" < "$folder/values.json"
}

# Proves the recovery steps printed on every PDF are complete and correct.
# It makes fresh backups, then recovers them with tools/check_printed_algorithm.py,
# a separate program that follows only the printed steps. Needs python3 with the
# "cryptography" package (python3 -m pip install cryptography).
run_check_paper() {
    cargo build -q -p tenon-web --example dump_vectors
    wordlist="$(wordlist_path)"
    dump=target/debug/examples/dump_vectors
    {
        "$dump" 2 3 0 "correct horse battery staple"
        "$dump" 3 5 1 "$(python3 -c 'print("a longer secret that needs several QR codes. " * 60)')"
        "$dump" 1 1 0 "x"
        "$dump" 5 7 0 "five of seven"
    } | python3 tools/check_printed_algorithm.py "$wordlist"
}

# Publishes the built app to GitHub Pages: https://williammunnich.github.io/tenon/
#
# How: GitHub serves whatever is in the repository's "gh-pages" branch. This
# makes a fresh one-commit branch holding only the contents of dist/ and
# replaces the old gh-pages branch with it (a forced push; that branch holds
# nothing but generated files, so no work can be lost). No GitHub Actions
# workflow is involved. This changes a public website: run it on purpose.
run_publish() {
    run_build
    remote="$(git remote get-url origin)"
    source_commit="$(git rev-parse --short HEAD)"
    work="$(mktemp -d)"
    cp -R dist/. "$work/"
    # .nojekyll tells GitHub to serve the files as they are, with no processing.
    touch "$work/.nojekyll"
    (
        cd "$work"
        git init -q -b gh-pages
        git add -A
        git -c user.name="$(git -C "$OLDPWD" config user.name)" \
            -c user.email="$(git -C "$OLDPWD" config user.email)" \
            commit -q -m "Built app from source commit $source_commit"
        git push -q --force "$remote" gh-pages
    )
    rm -rf "$work"
    echo "Published source commit $source_commit. It can take a minute to appear."
}

case "${1:-}" in
    test)  run_tests ;;
    build) run_build ;;
    serve) run_serve ;;
    check-paper) run_check_paper ;;
    simulate)
        # Drives the built app in Chrome, Firefox and Safari like people would
        # (three-device meetings, mistakes, accidents). See docs/simulations/README.md.
        run_build
        shift
        python3 tools/simulate/run.py "$@" ;;
    example) run_example ;;
    publish) run_publish ;;
    clean) rm -rf dist target ;;
    *)
        echo "usage: ./build.sh test|build|serve|check-paper|example|simulate|publish|clean" >&2
        exit 2
        ;;
esac
