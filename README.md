# Nexonix Photo

<p align="center">
  <img src="assets/icon/icon.svg" alt="Nexonix Photo icon" width="128">
</p>

A photo viewer and date-grouped photo library for Nexonix Linux, built with Rust, GTK 4 and libadwaita.

## Overview

Nexonix Photo does two jobs. It opens a single image fast, like Loupe, and it lets you browse the photos of your chosen folders by date, like a phone gallery. The Library only reads your files. The only thing the app changes is moving a photo to the trash, and only after you confirm. There is no network access and no telemetry.

## Features

- **Viewer:** JPEG, PNG, GIF, WebP, BMP, TIFF, AVIF, HEIC and SVG. Animated GIF and WebP play. A file that cannot be decoded shows an error page instead of a crash.
- **Zoom and pan:** scroll wheel, pinch, drag, double click for fit and 100%, keys `+`, `-`, `0` and `1`.
- **Rotate the view** with `R` and `Shift+R`. The file is never changed.
- **Full screen** with `F11`, copy to the clipboard with `Ctrl+C`, info panel with `I` (name, date taken, size, resolution, camera).
- **Delete to trash** with `Delete`, after a confirmation dialog.
- **Library:** a virtualised grid of thumbnails grouped by day, newest first, smooth with tens of thousands of photos. Dates come from EXIF `DateTimeOriginal`, with the file modification time as a fallback.
- **Folder view:** the photos of one folder in natural file name order.
- **Settings:** source folders and exclusions, kept in a JSON file.
- **Packaging:** a Debian package with a desktop entry, built by a release pipeline.

Not included: editing, RAW, video, albums, tags, faces, search, cloud, slideshow. HEIC, AVIF and SVG open in the viewer but have no thumbnails in the Library yet.

## Technologies Used

- Rust 1.85, as in Debian 13
- GTK 4 and libadwaita through `gtk4` 0.10 and `libadwaita` 0.8
- `core/`, a library crate without GTK: `image`, `kamadak-exif`, `rusqlite`, `serde`, `walkdir`, `dirs`
- `app/`, the GTK binary `nexonix-photos`, Linux only
- `debian/` for packaging and GitHub Actions for releases

## Getting Started

To get started with Nexonix Photo, follow these steps:

1. Install the build dependencies on Debian 13: `cargo`, `rustc` (1.85 or newer), `libgtk-4-dev`, `libadwaita-1-dev` and `pkg-config`.
2. Clone the repository and build it: `cargo build --release`.
3. Run `target/release/nexonix-photos`, or build the package with `dpkg-buildpackage -b -us -uc` and install the resulting `.deb`.
4. For HEIC, AVIF and WebP, install the loaders: `webp-pixbuf-loader`, `heif-gdk-pixbuf`, `libheif-plugin-libde265` and `libheif-plugin-aomdec`.

To run the checks and the `core` tests, use `scripts/check.sh` in Debian or WSL.

## Usage

Once the project is running, you can:

1. Start the app from the menu to open the Library, and click a photo to view it. The back button returns to the grid.
2. Run `nexonix-photos FILE...`, or open an image from the file manager, to get a viewer window for each file. Left and right arrows walk through the photos of that folder.
3. Use the **Folder** and **Library** buttons in the viewer to switch to a grid.
4. Add or remove source folders and exclusions on the settings page. The default source is your Pictures folder.
5. Press **Refresh** in the Library header to rescan the folders.

Settings live in `$XDG_CONFIG_HOME/nexonix/photos/`. The index and thumbnails live in `$XDG_CACHE_HOME/nexonix/photos/` and can be deleted at any time, the app rebuilds them.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
