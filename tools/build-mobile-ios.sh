#!/usr/bin/env bash
# Build the Meteorite showcase for iOS with the Dioxus mobile renderer.
#
# Usage: tools/build-mobile-ios.sh
#
# This script intentionally does nothing on Linux. iOS application bundles need
# Xcode, the Apple SDKs, and a signed simulator/device destination; a Rust
# target alone is not enough. The checked source and Dioxus.toml are shared with
# the verified Android target.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP="$ROOT/mobile/met-showcase-mobile"

die() { printf 'mobile-ios: %s\n' "$*" >&2; exit 65; }

[[ "$(uname -s)" == "Darwin" ]] ||
  die "iOS builds require macOS with Xcode; this host is $(uname -s)"

command -v xcrun >/dev/null 2>&1 ||
  die "missing xcrun; install Xcode and run 'xcode-select --switch /Applications/Xcode.app'"
xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1 ||
  die "the iPhoneOS SDK is unavailable; install it through Xcode"
command -v dx >/dev/null 2>&1 ||
  die "missing dx 0.7.10; install it with 'cargo install dioxus-cli --version 0.7.10 --locked'"
command -v rustup >/dev/null 2>&1 ||
  die "missing rustup"

installed="$(rustup target list --installed)"
grep -qx 'aarch64-apple-ios' <<<"$installed" ||
  die "missing aarch64-apple-ios; run 'rustup target add aarch64-apple-ios'"
grep -qx 'aarch64-apple-ios-sim' <<<"$installed" ||
  die "missing aarch64-apple-ios-sim; run 'rustup target add aarch64-apple-ios-sim'"

cd "$APP"

# The Dioxus bundle identifier and deployment target live in Dioxus.toml.
exec dx build --platform ios "$@"
