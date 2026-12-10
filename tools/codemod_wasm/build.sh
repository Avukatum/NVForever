#!/usr/bin/env bash
set -euo pipefail
# Called by the Wasm CI job with its verified SDK and an empty runner temp directory.
: "${WASI_SDK_PATH:?}" "${RUNNER_TEMP:?}" "${GITHUB_WORKSPACE:?}"
cd "$GITHUB_WORKSPACE"
out="$RUNNER_TEMP/codemod-wasm-output"
mkdir -p "$out"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_RELEASE_DEBUG=0
export RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER=
export WASI_SDK="$WASI_SDK_PATH"
export CC_wasm32_wasip2="$WASI_SDK_PATH/bin/wasm32-wasip2-clang"
export CXX_wasm32_wasip2="$WASI_SDK_PATH/bin/wasm32-wasip2-clang++"
export AR_wasm32_wasip2="$WASI_SDK_PATH/bin/llvm-ar"
export CXXSTDLIB_wasm32_wasip2=c++ CXXSTDLIB=c++
registry="${CARGO_HOME:-$HOME/.cargo}/registry/src"
prefix="-ffile-prefix-map=$registry=/cargo-registry -fmacro-prefix-map=$registry=/cargo-registry -ffile-prefix-map=$GITHUB_WORKSPACE=/nvf-src -fmacro-prefix-map=$GITHUB_WORKSPACE=/nvf-src"
base_flags="--remap-path-prefix=$registry=/cargo-registry --remap-path-prefix=$GITHUB_WORKSPACE=/nvf-src"
{
  git rev-parse HEAD HEAD^{tree}
  rustc -Vv; cargo -Vv; rustup show active-toolchain
  rustup target list --installed
  printf 'runner_image=%s image_version=%s\n' "${ImageOS:-unknown}" "${ImageVersion:-unknown}"
  printf 'wasi_sdk_archive_sha256=%s\n' "${WASI_SDK_SHA256:?}"
  cat /etc/os-release
  cat "$WASI_SDK_PATH/VERSION"
  sha256sum "$CC_wasm32_wasip2" "$CXX_wasm32_wasip2" "$AR_wasm32_wasip2"
  "$CC_wasm32_wasip2" --version
  sha256sum crates/fnv-codemod/js-host/Cargo.lock crates/fnv-codemod/luau-host/Cargo.lock crates/fnv-codemod/tests/fixtures/rust-sdk-v02/Cargo.lock
  find crates/nvforever-codemod schemas/codemod -name '*.wit' -type f -print0 | sort -z | xargs -0 sha256sum
  printf 'target=wasm32-wasip2 profile=release locked=true incremental=0\nrepo_remap=/nvf-src registry_remap=/cargo-registry\n'
} > "$out/build-info.txt"
for guest in js-host luau-host; do
  cargo metadata --manifest-path "crates/fnv-codemod/$guest/Cargo.toml" --locked --format-version 1 --filter-platform wasm32-wasip2 > "$out/$guest-metadata.json"
done
cargo metadata --manifest-path crates/fnv-codemod/tests/fixtures/rust-sdk-v02/Cargo.toml --locked --format-version 1 --filter-platform wasm32-wasip2 > "$out/scope-fixture-metadata.json"

export CARGO_TARGET_DIR="$RUNNER_TEMP/codemod-wasm-js"
export CFLAGS_wasm32_wasip2="$prefix" RUSTFLAGS="$base_flags"
cargo build --manifest-path crates/fnv-codemod/js-host/Cargo.toml --target wasm32-wasip2 --release --locked
cp "$CARGO_TARGET_DIR/wasm32-wasip2/release/nvforever_js_host.wasm" "$out/js_host.wasm"

export CARGO_TARGET_DIR="$RUNNER_TEMP/codemod-wasm-luau"
export LUAU_CXXFLAGS="-fexceptions -fwasm-exceptions -mllvm -wasm-use-legacy-eh=false $prefix"
export CFLAGS_wasm32_wasip2="-fwasm-exceptions -mllvm -wasm-use-legacy-eh=false $prefix"
export CXXFLAGS_wasm32_wasip2="$LUAU_CXXFLAGS"
export RUSTFLAGS="$base_flags -L native=$WASI_SDK_PATH/share/wasi-sysroot/lib/wasm32-wasip2/eh -L native=$WASI_SDK_PATH/share/wasi-sysroot/lib/wasm32-wasip2 -l static=c++abi -l static=unwind"
cargo build --manifest-path crates/fnv-codemod/luau-host/Cargo.toml --target wasm32-wasip2 --release --locked
cp "$CARGO_TARGET_DIR/wasm32-wasip2/release/nvforever_luau_host.wasm" "$out/luau_host.wasm"

export CARGO_TARGET_DIR="$RUNNER_TEMP/codemod-wasm-fixture"
unset LUAU_CXXFLAGS CXXFLAGS_wasm32_wasip2 CFLAGS_wasm32_wasip2
export RUSTFLAGS="$base_flags"
cargo build --manifest-path crates/fnv-codemod/tests/fixtures/rust-sdk-v02/Cargo.toml --target wasm32-wasip2 --release --locked
cp "$CARGO_TARGET_DIR/wasm32-wasip2/release/rust_sdk_v02_fixture.wasm" "$out/scope_fixture.wasm"
sha256sum "$out"/*.wasm >> "$out/build-info.txt"
