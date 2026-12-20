# Nexonix Photos

## Goal
A photo app for Nexonix Linux, for the author and anyone who installs it. It does two jobs: open a single image fast (a viewer, like Loupe), and browse all photos on the computer by date (a library, like the gallery on Android). Finished for this round = the app is a `.deb` with a release pipeline, opens images from the file manager, shows a date-grouped library of the chosen folders, and the author has used it on a real folder of photos.

## Features

### Viewer
- `nexonix-photos FILE...` opens each file in its own viewer window, with no library behind it. A desktop entry registers the app for the supported image types and uses `%U`.
- Supported formats in the viewer: JPEG, PNG, GIF, WebP, BMP, TIFF, AVIF, HEIC, SVG. RAW is not supported. A file that cannot be decoded (for example HEIC without its loader) shows an error page with the file name and the reason, not a crash and not an empty window.
- Animated GIF and WebP play in the viewer.
- Zoom and pan: scroll wheel and pinch zoom, drag to pan, double click switches between fit-to-window and 100%, keys `+`, `-`, `0` (fit) and `1` (100%).
- Rotate the view with `R` (clockwise) and `Shift+R`. Rotation is only in the display; the file is never changed.
- Full screen with `F11` and a button; `Esc` leaves it.
- `Ctrl+C` copies the image to the clipboard.
- `Delete` moves the file to the trash after a confirmation dialog. This is the only action that changes files. Afterwards the viewer shows the next photo of the same **list**, or the previous one when the deleted one was last; with an empty list the window goes back (or closes when there is nothing to go back to).
- An info panel (`I` and a button) shows file name, date taken, file size, resolution and, when the file has it, camera make and model.
- Left and right arrows and on-screen buttons move through the **list** the viewer was opened from; at the ends nothing happens (no wrap-around). The title shows the file name and the position ("3 / 100").
- Two buttons go from the viewer to a grid: **Folder** (the photos of the folder of the current photo) and **Library**. They use different icons; a house icon is not used, it reads as the home folder.

### The list the viewer walks
- Opened from the file manager: the photos of that file's folder, in natural order of file name (case-insensitive, `img2` before `img10`), hidden files left out.
- Opened from the **Library**: the **Library** in the order it shows (newest first).
- Opened from a **Folder view**: that folder, in the order the folder view shows.

### Library
- A grid of thumbnails grouped by calendar day in the local time zone, newest day first and newest photo first inside a day. Headers read "Today", "Yesterday", and then the date written in the user's locale.
- The date of a photo is the EXIF `DateTimeOriginal` (taken as local time) and, when it is missing, the modification time of the file.
- It must stay smooth with tens of thousands of photos: the grid is virtualised and thumbnails load lazily, off the UI thread.
- The Library reads photos from the **source folders**. The default is the user's Pictures folder. The settings page adds and removes source folders (a folder chosen with the system dialog, any folder, up to the whole home) and **exclusions**. Hidden folders (starting with a dot) are always skipped. Images smaller than 64 × 64 pixels are not in the Library (they are almost always icons).
- An empty Library shows an empty state with a button "Add folder".
- On start the Library shows the **index** at once and updates it in the background (new, changed and removed files); a progress indicator shows while this runs. A header button "Refresh" does it again on demand. The Library does not watch folders for changes.
- Only HEIC, AVIF and SVG files are missing from the Library (no thumbnails for them); they open in the viewer when opened from the file manager.
- The Library only reads: no albums, tags, faces, search or cloud.

### Folder view
- The same grid for one folder: photos of that folder only, ordered like the viewer list from the file manager (natural file name order), no day headers. Thumbnails of formats without a thumbnail (HEIC, AVIF, SVG) show a placeholder; clicking opens them in the viewer.

### Application windows
- Opening a file from the file manager gives a viewer window. Starting the app from the menu gives the Library window; clicking a photo shows the viewer in the same window with a back button, and the viewer list is the Library.

### Settings and storage
- Settings (source folders, exclusions) are a JSON file in `$XDG_CONFIG_HOME/nexonix/photos/`.
- The index and the thumbnails are in `$XDG_CACHE_HOME/nexonix/photos/`. They are derived data: deleting the folder loses nothing, the app rebuilds it.
- No network access, no telemetry. The app writes only to these two folders and to the trash.

### Packaging
- Debian package `nexonix-photos` with the binary and a desktop entry (icon `com.nexonix.Photos`, installed as a scalable SVG in hicolor), and a release pipeline that publishes the `.deb` for the Nexonix APT repository.

## Out of scope
- Editing in this round (see "Planned next").
- Video, RAW, albums, tags, faces, search, cloud, sharing, slideshow, printing, setting the wallpaper.
- Windows and macOS builds of the GTK app.
- Watching folders for changes.
- Translations (strings stay English but are not hard-coded in a way that blocks adding them).

## Planned next (not part of this run, kept here so it is not lost)
- Basic editing: save the rotated or flipped photo (in place or as a copy), crop, save and save a copy.
- Automatic Library updates by watching the source folders.
- A Tauri shell over the same core crate for Windows, if wanted.
- Library thumbnails for HEIC, AVIF and SVG.
- In `Nexonix_Linux`: make Photos the default app for images in `nexonix-desktop-settings`, and remove Loupe by listing the dependencies of `gnome-core` explicitly in `nexonix-desktop` (`gnome-core` depends on Loupe hard).

## Technical decisions
- Rust workspace with two members: `core/` (library `nexonix-photos-core`, no GTK or glib, works on Windows too) and `app/` (binary `nexonix-photos`, GTK4 + libadwaita, Linux only). Stack decision for the whole project: `../docs/adr/0001-app-stack.md`.
- `core` holds everything that is not drawing: format recognition, dates, folder lists, the index, thumbnails, settings. Pure Rust crates: `image`, `kamadak-exif`, `rusqlite` (bundled), `serde`, `walkdir`, `dirs`. Its tests run on Windows and in WSL. See `adr/0001-pure-rust-core-and-own-cache.md`.
- The viewer decodes with the GTK stack (so HEIC and AVIF work wherever Debian has the loaders); the core produces only thumbnails.
- `gtk4` 0.10 with `libadwaita` 0.8 and rustc 1.85 (Debian 13); see PROGRESS.md.
- The app looks like libadwaita and follows the system colour scheme. It ships no CSS of its own: Nexonix colours come from the system theme (`Nexonix_Theme`).
- Application id `com.nexonix.Photos` (provisional, domain not owned). Binary `nexonix-photos`.

## Current state
Empty repository with these documents.
