# Nexonix Photos

An app that opens one photo quickly and shows all of a person's photos by date.

## Language

**Photo**:
An image file of a supported format.
_Avoid_: Picture, image (for the file), media

**Viewer**:
The screen or window that shows one **Photo** large, with zoom, rotation and a step to the neighbours in its **List**.
_Avoid_: Preview, lightbox

**Library**:
The grid of all **Photos** found in the **Source folders**, grouped by day, newest first.
_Avoid_: Gallery, timeline, all photos

**Folder view**:
The grid of the **Photos** of one folder, in file name order, without day headers.
_Avoid_: Folder gallery, directory view

**List**:
The ordered sequence of **Photos** a **Viewer** walks with its arrows; it is the one the **Viewer** was opened from (the folder of a file opened from the file manager, the **Library**, or a **Folder view**).
_Avoid_: Playlist, queue, album

**Source folder**:
A folder the user told the **Library** to read, together with everything below it. The default is the Pictures folder.
_Avoid_: Library folder, watched folder, root

**Exclusion**:
A folder inside a **Source folder** that the **Library** skips.
_Avoid_: Ignore list, blacklist

**Date taken**:
The day a **Photo** is placed under in the **Library**: the EXIF original date, or the file's modification time when there is none.
_Avoid_: Creation date, timestamp

**Index**:
The record of every **Photo** in the **Source folders** with its **Date taken** and size, kept in the cache so the **Library** opens at once.
_Avoid_: Database (for users), catalogue

**Thumbnail**:
A small cached picture of a **Photo** shown in the **Library** and in a **Folder view**.
_Avoid_: Preview, icon
