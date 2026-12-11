#!/usr/bin/env bash
set -euo pipefail
# Run in a disposable checkout in the same toolchain image as the App.
producer_sha=${1:-5c70e891ebb208e4fd6e9cc37a96014f420dba78}
producer_version=${2:-0.73.1}
mkdir /tmp/fixed-bindgen
python3 -c 'import shutil, sys, urllib.request; shutil.copyfileobj(urllib.request.urlopen(sys.argv[1]), sys.stdout.buffer)' "https://codeload.github.com/commitkin/demo-rust-bindgen/tar.gz/$producer_sha" |
  tar xz -C /tmp/fixed-bindgen --strip-components=1
cp -R /source /tmp/consumer
cd /tmp/consumer
rustc -vV
clang --version
cargo fetch --locked
patch='patch.crates-io.bindgen.path="/tmp/fixed-bindgen"'
cargo update --offline --config "$patch" -p bindgen --precise "$producer_version"
cargo test --frozen --config "$patch" --test rusticl -- --nocapture

