#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# Build or test the native macOS Beonux Clock app backed by ffi/.
#
#   scripts/build_macos.sh app     builds dist/Beonux Clock.app
#   scripts/build_macos.sh test    builds and runs the native Swift test suite
#
# Optional environment variables:
#   MACOS_UNIVERSAL=1       build a universal arm64 + x86_64 binary
#   CODESIGN_IDENTITY=...   sign the bundle with hardened runtime + sandbox entitlements
set -euo pipefail

mode=${1:-app}
cd "$(dirname "$0")/.."

target_dir=${CARGO_TARGET_DIR:-target}
out_dir=${MACOS_OUT_DIR:-dist}
module_cache=${SWIFT_MODULE_CACHE:-/tmp/beonux-clock-swift-cache}
mkdir -p "$module_cache"

shared_sources=(
    macos/Sources/ClockBridge.swift
    macos/Sources/ClockModel.swift
)

app_sources=(
    "${shared_sources[@]}"
    macos/Sources/ClockView.swift
    macos/Sources/main.swift
)

compile_arch() {
    local rust_target=$1
    local swift_target=$2
    local out_bin=$3
    cargo build --release --locked --offline --target "$rust_target" -p beonux-clock-ffi
    swiftc -O -whole-module-optimization \
        -target "$swift_target" \
        -module-cache-path "$module_cache" \
        -module-name BeonuxClock \
        -I ffi/include \
        -L "$target_dir/$rust_target/release" \
        -lbeonux_clock_ffi \
        -framework AppKit \
        -framework SwiftUI \
        -o "$out_bin" \
        "${app_sources[@]}"
}

build_icon() {
    local icns_out=$1
    local icon_tool="$target_dir/release/make-macos-icon"
    mkdir -p "$(dirname "$icon_tool")"
    swiftc -O \
        -module-cache-path "$module_cache" \
        -framework AppKit \
        -framework CoreGraphics \
        -o "$icon_tool" \
        scripts/make_macos_icon.swift
    "$icon_tool" "$icns_out"
}

case $mode in
app)
    bundle="$out_dir/Beonux Clock.app"
    rm -rf "$bundle"
    mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
    if [ "${MACOS_UNIVERSAL:-0}" = "1" ]; then
        arm_bin="$target_dir/release/BeonuxClock-arm64"
        x64_bin="$target_dir/release/BeonuxClock-x86_64"
        compile_arch aarch64-apple-darwin arm64-apple-macos14.0 "$arm_bin"
        compile_arch x86_64-apple-darwin x86_64-apple-macos14.0 "$x64_bin"
        lipo -create -output "$bundle/Contents/MacOS/BeonuxClock" "$arm_bin" "$x64_bin"
    else
        cargo build --release --locked --offline -p beonux-clock-ffi
        swiftc -O -whole-module-optimization \
            -module-cache-path "$module_cache" \
            -module-name BeonuxClock \
            -I ffi/include \
            -L "$target_dir/release" \
            -lbeonux_clock_ffi \
            -framework AppKit \
            -framework SwiftUI \
            -o "$bundle/Contents/MacOS/BeonuxClock" \
            "${app_sources[@]}"
    fi
    cp macos/Resources/Info.plist "$bundle/Contents/Info.plist"
    cp macos/Resources/PrivacyInfo.xcprivacy "$bundle/Contents/Resources/PrivacyInfo.xcprivacy"
    build_icon "$bundle/Contents/Resources/AppIcon.icns"
    if [ -n "${CODESIGN_IDENTITY:-}" ]; then
        codesign --force --options runtime --timestamp \
            --entitlements macos/Resources/BeonuxClock.entitlements \
            --sign "$CODESIGN_IDENTITY" \
            "$bundle"
        codesign --verify --deep --strict "$bundle"
    fi
    echo "built: $bundle"
    ;;
test)
    cargo build --locked --offline -p beonux-clock-ffi
    runner="$target_dir/debug/beonux-clock-macos-tests"
    mkdir -p "$(dirname "$runner")"
    swiftc -Onone -parse-as-library \
        -module-cache-path "$module_cache" \
        -module-name BeonuxClockTests \
        -I ffi/include \
        -L "$target_dir/debug" \
        -lbeonux_clock_ffi \
        -framework AppKit \
        -o "$runner" \
        "${shared_sources[@]}" \
        macos/Tests/ClockTests.swift
    "$runner"
    ;;
*)
    echo "build_macos.sh: unknown mode '$mode' (expected 'app' or 'test')" >&2
    exit 2
    ;;
esac
