# Progress notes

Facts for later sessions that the code does not show.

- Debian 13 toolchain in WSL2: rustc 1.85.1, GTK 4.18.6, libadwaita 1.7.6, `libgtk-4-dev` and `libadwaita-1-dev` are installed, `cc` exists. The Windows toolchain is much newer (rustc 1.100), so the workspace pins `rust-version = "1.85"`.
- Crates for rustc 1.85: `gtk4` 0.10 with `libadwaita` 0.8 (0.9 needs gtk4 0.11 and rustc 1.92), as in `../Nexonix_Welcome`. The lockfile of Welcome was made with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update`; do the same here.
- The cargo target directory for WSL builds is `/root/nexonix-photos-target` (the working tree is on `/mnt/c`, builds there are slow).
- The runner executes `Check:` commands with `cmd.exe`; `wsl` starts in the current folder, so `wsl -d Debian --user root -- sh scripts/check.sh` works as a check.
- WSLg is not a GNOME session: no system colour scheme setting, no portals. Drag and drop from Windows, the trash and the file chooser may behave differently from a real Nexonix session. Not verified yet: everything visual, the trash in a real session.
- The author's folder of real photos for manual checks is not set yet; ask for the path (a `/mnt/c/...` folder) before the Library is judged.
- Viewer windows decode with `gdk::Texture::from_file`; ran in WSLg with a PNG and a broken `.jpg` without errors or warnings, but the window contents were not inspected visually (no screenshot possible from the session).
- Zoom and pan (app/src/canvas.rs over core::zoom::View): the model is unit-tested; the gestures (wheel, pinch, drag, double click, keys) opened in WSLg without warnings but were not exercised by hand, and pinch needs a touchpad or touchscreen. Fit scales small images up to the window, so double click on a small photo goes fit -> 100% (smaller).
- Walking the list (app/src/viewer.rs): clamping at the ends is tested in core (`folder::step`); the keys, overlay buttons and preload ran in WSLg without warnings but were not pressed by hand. The preload decodes on the main thread in an idle callback (one photo, in the direction of the last step).
- Full screen, rotate (R / Shift+R) and Ctrl+C (copies the original texture, not the rotated view) compile and pass the checks but were not pressed by hand in WSLg; the clipboard under WSLg was not read back.
- Info panel (MenuButton popover in app/src/viewer.rs, `I` pops it up, rows from `Details::rows`): rebuilt on each open; compiles and tests pass, not looked at in WSLg. Date taken falls back to the file's modification time, so a photo without EXIF still shows a date; a file `details::read` rejects shows only its name.
- Delete (app/src/viewer.rs: `Delete` key and header button, `adw::AlertDialog`, `gio::File::trash`): compiles, no warnings; `gio trash` of a temp file works in WSL (lands in `~/.local/share/Trash/files`), but the dialog, the move to the next photo and the error toast were not clicked through in WSLg. With an empty list the viewer window closes; `Index::remove` is not wired because the Library does not exist yet.
