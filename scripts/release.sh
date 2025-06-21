#!/bin/bash

# Set locale for reproducibility
export LC_ALL=C
export LANG=C

# Ensure script will fail correctly.
set -o errexit -o nounset -o pipefail

# A bash script to build minimal rust projects, as per: https://github.com/johnthagen/min-sized-rust

# Check that the relevant tools are available
command -v cargo >/dev/null 2>&1 || { echo >&2 "cargo is required but it's not installed. Aborting."; exit 1; }
command -v rustup >/dev/null 2>&1 || { echo >&2 "rustup is required but it's not installed. Aborting."; exit 1; }
if [[ "$OSTYPE" != "darwin"* ]]; then
    command -v upx >/dev/null 2>&1 || { echo >&2 "upx is required but it's not installed. Aborting."; exit 1; }
fi

# Parse the nightly version from rust-toolchain.toml
nightly_version=$(grep -E 'channel\s*=\s*"nightly-[0-9]{4}-[0-9]{2}-[0-9]{2}"' rust-toolchain.toml | sed -E -n 's/^.*"nightly-([0-9]{4}-[0-9]{2}-[0-9]{2})".*$/\1/p')
if [[ -z "$nightly_version" ]]; then
    echo >&2 "Could not parse nightly version from rust-toolchain.toml. Aborting."
    exit 1
fi

# NOTE: some optimisations made in profile.release in `Cargo.toml` file.
echo >&2 ">>> Installing required toolchains."
rustup toolchain install nightly-"$nightly_version"
rustup component add rust-src --toolchain nightly

# Setup constants
triple="$(rustc -Vv | grep host | sed -E -n 's/^host: (.*)$/\1/p')"
binary_name="$(cargo metadata --format-version 1 | jq -r '.packages[].targets[] | select( .kind | map(. == "bin") | any ) | select ( .src_path | contains(".cargo/registry") | . != true ) | .name')"
root_location="$(git rev-parse --show-toplevel)"

# Cleanup any previous builds, so we konw for sure that there isn't any pollution.
mkdir -p "$root_location/target/$triple/release"
binary_file_location="$(cd "$root_location/target/$triple/release" && pwd)/$binary_name"
rm -f "$binary_file_location"

echo >&2 ">>> Building $binary_name to $binary_file_location"

# Disable col/line information in panics.
RUSTFLAGS="-Zlocation-detail=none"
# Change all debug calls/impls into no-ops.
RUSTFLAGS+=" -Zfmt-debug=none"

RUSTFLAGS="$RUSTFLAGS" cargo +nightly build \
    -Z build-std=std,panic_abort \
    -Z build-std-features="optimize_for_size" \
    -Z build-std-features=panic_immediate_abort \
    --target "$triple" \
    --release

# Compress the resulting binary if not on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo >&2 ">>> Compressing using upx"
    upx --best --lzma "$binary_file_location"
else
    # https://github.com/upx/upx/issues/777
    # https://github.com/upx/upx/issues/424
    echo >&2 ">>> Skipping compression on macOS"
fi

# Get the file size
if [[ "$OSTYPE" == "darwin"* ]]; then
    file_size=$(stat -f%z "$binary_file_location")
else
    file_size=$(stat -c%s "$binary_file_location")
fi

if [[ $file_size -ge 1073741824 ]]; then
    size_readable=$(echo "scale=2; $file_size/1073741824" | bc)
    size_unit="GB"
elif [[ $file_size -ge 1048576 ]]; then
    size_readable=$(echo "scale=2; $file_size/1048576" | bc)
    size_unit="MB"
elif [[ $file_size -ge 1024 ]]; then
    size_readable=$(echo "scale=2; $file_size/1024" | bc)
    size_unit="KB"
else
    size_readable=$file_size
    size_unit="bytes"
fi

echo "File size: $size_readable $size_unit"
echo "$binary_file_location"
