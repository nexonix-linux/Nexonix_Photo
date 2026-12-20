# TODO

Core tasks have a check that runs their integration test file (`core/tests/<name>.rs`), which does not exist before the task and so fails until it does. GUI tasks have no automatic check: the session builds with `wsl -d Debian --user root -- sh scripts/check.sh`, runs the app in WSLg when it can, and says what it could not see.

## chore: project skeleton

- [x] chore: create the workspace with the core crate and an empty app window
  - Do: root `Cargo.toml` as a workspace with `resolver = "3"`, members `core` and `app`, `rust-version = "1.85"`, edition 2021. `core`: library `nexonix-photos-core`, empty `lib.rs`. `app`: binary `nexonix-photos` with `gtk4` 0.10 (feature `v4_18`) and `libadwaita` 0.8 (feature `v1_7`) as in `../Nexonix_Welcome`; an `adw::Application` with id `com.nexonix.Photos` that opens an empty `adw::ApplicationWindow` titled "Nexonix Photos", 900 x 640. `scripts/check.sh` already exists. Read docs/PROGRESS.md before generating `Cargo.lock`.
  - Done when: the window opens in WSLg and closes cleanly; `cargo test -p nexonix-photos-core` also runs on Windows.
  - Check: `wsl -d Debian --user root -- sh scripts/check.sh`

## feat: photo files in the core

- [x] feat: recognise the photo formats
  - Do: `core/src/format.rs`: an enum of the formats in docs/SPEC.md, `Format::from_path` (extension, case-insensitive; `jpg`, `jpeg`, `tif`, `tiff`, `heic`, `heif`), `is_library_format()` (JPEG, PNG, GIF, WebP, BMP, TIFF) and `is_viewer_format()` (all). Tests in `core/tests/format.rs`.
  - Done when: paths like `A.JPG`, `b.webp`, `c.heic`, `d.txt`, `e` and `f.cr2` are classified as the SPEC says.
  - Check: `cargo test -p nexonix-photos-core --test format`

- [x] feat: read the date taken and the details of a photo
  - Do: `core/src/details.rs`: `Details` with date taken (a local wall-clock `NaiveDateTime` from `chrono`), width and height (`Option`, read from the file header without decoding the pixels, swapped for EXIF orientations 5 to 8), file size and camera make and model (`Option<String>`). Date taken is the EXIF `DateTimeOriginal` (read with `kamadak-exif`), else the file's modification time converted to local time. Broken or missing EXIF is never an error. Tests build a small JPEG with EXIF in memory (write the bytes by hand or with the `image` crate plus a hand-made APP1 segment) in `core/tests/details.rs`.
  - Done when: a JPEG with an EXIF date returns it, one without returns the modification time, a PNG returns its size, and a text file renamed `.jpg` returns an error that does not panic.
  - Check: `cargo test -p nexonix-photos-core --test details`

- [x] feat: list a folder in natural order and find the neighbours of a photo
  - Do: `core/src/folder.rs`: `list_folder(dir)` returns the files of `dir` (not recursive) whose format is a viewer format, hidden files left out, sorted by natural order of the file name, case-insensitive (`img2` before `img10`); use the `natord` crate. `position(list, path)` returns the index. Tests in `core/tests/folder.rs` with a temporary folder.
  - Done when: the order, the hidden-file rule and the missing-folder error are covered.
  - Check: `cargo test -p nexonix-photos-core --test folder`

## feat: settings, index and thumbnails

- [x] feat: store the source folders and exclusions
  - Do: `core/src/settings.rs`: `Settings { sources, exclusions }` (lists of paths), default source is the user's Pictures folder from the `dirs` crate. Load and save as JSON in `<config dir>/nexonix/photos/settings.json` (the base directory is a parameter so tests use a temporary folder); a missing or broken file gives the defaults; saving writes a temporary file and renames it. Tests in `core/tests/settings.rs`.
  - Done when: defaults, a round trip and a corrupt file are covered.
  - Check: `cargo test -p nexonix-photos-core --test settings`

- [x] feat: build the SQLite index with an incremental scan
  - Do: `core/src/index.rs` with `rusqlite` (feature `bundled`) and `walkdir`. `Index::open(path)` creates the table (path, folder, modified time, size, date taken, width, height). `scan(&mut self, settings, on_progress)` walks every source folder, skips hidden directories (name starts with `.`), the exclusions, files that are not library formats, and images under 64 x 64 pixels; a file whose modified time and size match its row is not read again; rows of files that vanished are deleted. `remove(path)` deletes one row. `photos()` returns all rows newest first by date taken (ties by path). The database is derived data: if it cannot be opened or its schema version differs, delete and recreate it. Tests in `core/tests/index.rs` with generated images in a temporary tree.
  - Done when: a first scan, a second scan that reads nothing, an added, a changed and a deleted file, an exclusion, a hidden folder and a tiny image are covered.
  - Check: `cargo test -p nexonix-photos-core --test index`

- [x] feat: group the index by calendar day
  - Do: `core/src/group.rs`: `group_by_day(&[Photo]) -> Vec<DayGroup>` where `DayGroup` has the date and the index range of its photos in the input slice (input already sorted newest first). No label text here: the UI turns dates into "Today", "Yesterday" and locale dates. Tests in `core/tests/group.rs`.
  - Done when: empty input, one day, several days and photos taken just before and after midnight are covered.
  - Check: `cargo test -p nexonix-photos-core --test group`

- [x] feat: make and cache thumbnails
  - Do: `core/src/thumbs.rs`: `thumbnail(cache_dir, path)` returns the path of a thumbnail file, creating it when missing: longest side 256 px, EXIF orientation applied, JPEG (PNG when the source has transparency), the file name is a hash of path, modified time and size (use `blake3`). A source that changed gets a new thumbnail; unreadable or non-library files return an error. Tests in `core/tests/thumbs.rs`.
  - Done when: size, orientation, reuse of an existing thumbnail (the file is not rewritten) and a changed source are covered.
  - Check: `cargo test -p nexonix-photos-core --test thumbs`

## feat: viewer

- [x] feat: open files in viewer windows
  - Do: in `app`, handle the `open` signal: `nexonix-photos FILE...` makes one viewer window per file, showing the photo with `gtk::Picture` fitted to the window (use the GTK loaders so HEIC and AVIF work where installed). A file that fails to decode shows an `adw::StatusPage` with the file name and the reason. Without arguments the app shows a placeholder window "Library" (replaced in a later task). The window is an `adw::ApplicationWindow` with an `adw::HeaderBar`.
  - Done when: `nexonix-photos some.jpg` and a broken file both give a sensible window in WSLg.

- [x] feat: zoom and pan
  - Do: wheel and pinch zoom, drag to pan, double click toggles fit and 100%, keys `+`, `-`, `0` (fit) and `1` (100%). Zoom is around the pointer; it never loses the image completely off screen.
  - Done when: a large and a small photo both zoom and pan as described.

- [x] feat: walk the list with arrows
  - Do: the viewer window holds a **List** (docs/GLOSSARY.md) and a position. Opened from a file, the list is `core::folder::list_folder` of its folder. Left and right keys and two overlay buttons move to the previous and next photo; at the ends nothing happens. The title shows the file name and "3 / 100". Preload the next photo so stepping feels instant.
  - Done when: stepping through a folder of generated images works in both directions and stops at the ends.

- [x] feat: full screen, rotate the view and copy
  - Do: `F11` and a header button toggle full screen, `Esc` leaves it; `R` and `Shift+R` rotate the display by 90 degrees, the file stays untouched and the rotation resets when another photo is shown; `Ctrl+C` copies the image to the clipboard.
  - Done when: all four actions work.

- [x] feat: info panel
  - Do: `I` and a header button show a sidebar or popover with file name, date taken, size, resolution and camera, using `core::details`; rows with no value are left out.
  - Done when: a photo with EXIF and one without both show a sensible panel.

- [x] feat: delete a photo to the trash
  - Do: `Delete` and a header button show an `adw::AlertDialog` "Move to trash?" with a destructive "Move to Trash" and a "Cancel"; confirming trashes the file with GIO (`gio::File::trash`) and shows the next photo of the list (the previous one if it was last; an empty list goes back, or closes the window). An error shows a toast. When the Library exists later, the index row is removed with `Index::remove`.
  - Done when: a file in a temporary folder ends up in the trash and the viewer moves on.

## feat: library

- [x] feat: library window with the day-grouped grid
  - Do: starting without files shows the **Library**: open the index in a background thread, show what it has at once, then scan in the background with a progress indicator and refresh the grid when it ends. Grid sections per day with headers "Today", "Yesterday" and the locale date; the grid is virtualised (for example a list view whose rows are day headers or rows of thumbnails sized to the window width) and loads thumbnails lazily off the UI thread through `core::thumbs`. Formats with no thumbnail do not appear. An empty Library shows an `adw::StatusPage` with a button "Add folder" (wired in a later task). A header button "Refresh" scans again.
  - Done when: a folder of a few thousand generated images shows and scrolls smoothly in WSLg and the day headers are right.

- [x] feat: open a photo from the library in the same window
  - Do: clicking a thumbnail replaces the grid with the viewer inside the same window and a back button; the viewer's **List** is the Library in its order; `Esc` and the back button return to the grid at the same scroll position.
  - Done when: stepping with arrows follows the Library order across day boundaries.

- [x] feat: folder view and the Folder and Library buttons in the viewer
  - Do: a **Folder view** grid for one folder (natural file name order, no day headers; HEIC, AVIF and SVG show a placeholder and open in the viewer). In the viewer, a "Folder" button (grid icon) opens the folder view of the current photo's folder and a "Library" button (a different icon, not a house) opens the Library; clicking a photo in the folder view opens the viewer with that folder as its list. A viewer opened from a file turns into a window with these screens when one of the buttons is used.
  - Done when: from a photo opened from a file, "Folder" shows all photos of its folder, a click opens one with the folder as its list, and "Library" shows the Library.

- [ ] feat: settings page for sources and exclusions
  - Do: a settings page (`Ctrl+,` and a header menu) with two lists, "Photo folders" and "Skipped folders", each with an add button (`gtk::FileDialog`, folders only) and a remove button per row; changes are saved through `core::settings` and start a background rescan. The empty state's "Add folder" opens the same dialog.
  - Done when: adding a folder makes its photos appear and adding it to the skipped list removes them.

## chore: packaging and release

- [ ] chore: add the desktop entry and the Debian package
  - Do: `data/com.nexonix.Photos.desktop` (name "Nexonix Photos", `Exec=nexonix-photos %U`, icon `image-x-generic` until the Nexonix icon pack exists, categories, `MimeType` for the supported types), `debian/` as in `../Nexonix_Welcome/debian` (cargo build, installs the binary and the desktop entry), `Recommends` for the GdkPixbuf loaders that add HEIC, AVIF and WebP in Debian 13 (verify the package names with `apt-cache` in WSL).
  - Done when: `dpkg-buildpackage -b -us -uc` in WSL produces `nexonix-photos_*.deb` and `dpkg-deb --info` shows the dependencies.

- [ ] chore: add the release pipeline
  - Do: load the `ci` skill and follow `../Nexonix_Welcome/.github/workflows/release.yml` and `../Nexonix_Welcome/scripts/ci.sh` (checks and the `.deb` build in a `debian:13` container, the `.deb` as its own release asset). `cargo fmt --check` and `cargo clippy -- -D warnings` for `core` and `app` go into the check job. Say in docs/PROGRESS.md that the workflow has not run on GitHub.
  - Done when: the workflow file parses as YAML, `scripts/ci.sh check` passes in WSL and no placeholder is left.
