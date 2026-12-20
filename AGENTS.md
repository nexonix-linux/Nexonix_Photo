# Nexonix Photos

Photo viewer and date-grouped library for Nexonix Linux: GTK4 + libadwaita in Rust, with the logic in a UI-free crate. Details: docs/SPEC.md, plan: docs/TODO.md, discoveries: docs/PROGRESS.md, terms: docs/GLOSSARY.md, decisions: docs/adr/. Project-wide context: ../PRODUCT.md and ../ROADMAP.md, stack decision in ../docs/adr/0001-app-stack.md.

## Commands
- The dev machine is Windows. The GUI cannot be built on Windows; everything GTK runs in Debian under WSL2 (`wsl -d Debian --user root -- ...`; `wsl` opens in the current folder).
- Core tests, native on Windows: `cargo test -p nexonix-photos-core`
- Checks in WSL (Rust 1.85, GTK 4.18): `wsl -d Debian --user root -- sh scripts/check.sh` (runs `cargo check` of the app and the core tests with `CARGO_TARGET_DIR=/root/nexonix-photos-target`)
- Run the app (WSLg shows the window): `wsl -d Debian --user root -- sh -c "CARGO_TARGET_DIR=/root/nexonix-photos-target DISPLAY=:0 WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/mnt/wslg/runtime-dir cargo run -p nexonix-photos"`
- Package: `dpkg-buildpackage -b -us -uc` in WSL.

## Layout
- `core/` library `nexonix-photos-core`: formats, dates, folder lists, index, thumbnails, settings. No GTK, no glib, no Linux-only calls.
- `app/` binary `nexonix-photos`: windows, viewer, library grid, settings page.
- `data/` desktop entry. `debian/` packaging. `scripts/` helpers for checks and CI.

## Conventions
- `main` is merged only by the user, or when the user asks. Work happens on `type/description` branches cut from `dev` and merged back into `dev`.
- Cargo: `rust-version = "1.85"` and `resolver = "3"` in the workspace. Keep `Cargo.lock`; if it must be regenerated use `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update`, otherwise a new Windows toolchain picks crates that need a newer rustc than Debian 13 has.
- New logic that does not draw goes into `core` with unit tests. Tests build their own images in memory or in a temporary folder; no binary fixtures in the repo.
- The app writes only to its config and cache folders and to the trash. No network, no telemetry. It never changes a photo file.
- WSLg is not a GNOME session: the colour scheme and portals behave differently. Record anything not verified in a real Nexonix session in PROGRESS.md.
- Code, comments and UI strings in English. Default: no comments.
