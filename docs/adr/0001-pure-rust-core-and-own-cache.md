# A GTK-free core with its own index and thumbnail cache

The logic that is not drawing (formats, dates, folder lists, the index, thumbnails, settings) lives in the crate `nexonix-photos-core`, which uses only pure Rust crates and builds on Windows, so a Tauri shell can be added later without a rewrite. The **Index** is an SQLite file and the **Thumbnails** are small files, both in `$XDG_CACHE_HOME/nexonix/photos/`; they are derived data and deleting them loses nothing.

Considered options:
- The freedesktop thumbnail cache (`~/.cache/thumbnails`, shared with the file manager) and GdkPixbuf for decoding: it is the Linux norm and decodes HEIC and AVIF, but it ties the library code to GLib and Linux paths, and it has no index for dates and folders, which the **Library** needs.
- No database, scan and read EXIF at every start: nothing to keep in step, but the start grows with the number of photos and the author's own collection is only a lower bound.

Consequences: the **Library** has no thumbnails for HEIC, AVIF and SVG (the `image` crate does not decode them without native libraries); they open in the **Viewer**, which decodes with GTK. Thumbnails are not shared with the file manager.
