#!/bin/sh
# Runs inside the debian:13 container so GTK4 and libadwaita match Nexonix Linux. Usage: ci.sh check|build
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
deps="build-essential cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config"
case "${1:-}" in
check)
	apt-get install -y -qq $deps rustfmt rust-clippy > /dev/null
	cargo fmt --all --check
	cargo clippy --locked --workspace -- -D warnings
	cargo test --locked --workspace
	;;
build)
	apt-get install -y -qq $deps debhelper dpkg-dev jq > /dev/null
	version=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "nexonix-photos") | .version')
	sed -i "1s/(.*)/($version)/" debian/changelog
	dpkg-buildpackage -b -us -uc
	mkdir -p out
	cp "../nexonix-photos_${version}_amd64.deb" out/nexonix-photos.deb
	;;
*)
	echo "usage: ci.sh check|build" >&2
	exit 1
	;;
esac
