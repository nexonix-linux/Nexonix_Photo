#!/bin/sh
# Runs in Debian (WSL2) with Rust 1.85 and GTK 4.18, like Debian 13. Usage: wsl -d Debian --user root -- sh scripts/check.sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR=/root/nexonix-photos-target
cargo check -p nexonix-photos
cargo test -p nexonix-photos-core
