# Lectern project format, schema 2

A project is a named ordinary folder, for example `Gaussian integral/`, with
`deck.json` inside. First Save and Save As ask for a name and a parent location,
then create that named folder. If the name belongs to an existing readable
Lectern project, the app asks whether to overwrite its presentation data, naming
the exact destination and defaulting to Cancel. Other files in that folder are
preserved. Unrelated folders, files and named child symlinks are not overwritten.
The presentation title and new folder name agree. Names support Unicode but
must fit within 200 UTF-8 bytes and cannot be paths or contain control characters.

`assets/` is optional and reserved for project assets when that feature is used.
Exports will use a user-chosen destination. Neither empty support folder is
created on save; existing folders and their contents are retained. `.lectern.lock`
is a small, persistent hidden advisory lock file, not evidence of a stale
session; never remove it to bypass a busy-project warning. Opening a project
does not modify it. Schema-1 projects open through an in-memory migration that
adds the original default font and inheriting text-box styles, preserving IDs,
geometry and source. The file stays unchanged until Save. New saves use schema 2;
older Lectern builds that only support schema 1 cannot open those new saves.

Rename stages a new title and folder name, marked as unsaved. Save shows the
exact old/new folder paths before moving a saved project. It moves all contents
together, preserving relative asset links. Cancel keeps the pending change in
the app and leaves the folder untouched. Ordinary Save on an older project
never silently renames its containing folder. Use Save As to create a dedicated
named copy if its old folder contains other work.

This remains a documented JSON schema specific to Lectern, stored in standard,
readable files. No custom binary container is used. The user chose named
folders for editing and optional standard ZIP sharing later; archive support is
not implemented in Milestone 2.

`deck.json` contains UTF-8 structured JSON, independent of rendered HTML:

- `schema_version`: currently `2`; schema 1 migrates in memory. Other versions
  and unknown fields are rejected without rewriting the project.
- `default_font`: the presentation font family, initially `Adwaita Sans`.
  Text styles use optional `font_family`: null inherits the default, and a named
  family is a persistent per-box override. Font names are bounded and validated;
  no font file paths or arbitrary CSS are accepted.
- `id`, `title`: stable presentation ID and display name.
- `dimensions`: width and height in slide coordinates, independent of viewport
  size. The model supports 16:9 sizes, default 1280 × 720.
- `theme_id`: currently `lectern-default`; `template`: `blank` or `academic`,
  plus institution, department, and optional logo asset reference.
- `sections`: stable IDs and titles; each slide may reference a section ID.
- `assets`: stable ID, media type (`png`, `jpeg`, `svg`), and source. A
  `project` source uses a relative path beneath `assets/`; an `external` source
  records an absolute path. Asset paths do not determine element geometry.
- `math_macros`: a map of deck-wide macro definitions.
- `slides`: ordered stable IDs, titles, optional section references, and ordered
  elements. Element order determines stacking. Each element has a stable ID,
  `rect` (`x`, `y`, `width`, `height`), and tagged `content`.

Content types are `text` (text and explicit typography), `math` (LaTeX, caption,
font size/color/panel style), `diagram` (the trusted bundled Gaussian drawing
and caption), and `figure` (an asset reference). IDs must be unique across the
deck. Coordinates must be finite, positive in size, and inside the slide.
JSON numbers retain full `f64` precision through save/load. Rendering follows
these stored rectangles; it never derives coordinates from asset dimensions.
The authoritative definitions and field names are in `src/model.rs`.

Milestone 2 has native New, Open Project Folder, Save, Save As, and Rename
Presentation. A new presentation contains one blank slide. Startup retains the
three-slide sample for acceptance checks. Milestone 3 adds validated visual
editing, history, slide ordering and font selection.
Theme/template editing, linked-figure rendering, and export are later work.
Asset metadata is validated and preserved, but opening a deck does not grant
permission to read its external files. Figures currently show a placeholder.
Save As to another folder is refused for projects with relative asset links,
until asset copying is implemented; ordinary Save keeps their paths intact.

## Save and failure behavior

Save validates the entire deck, locks the project, compares the exact previous
`deck.json` bytes, writes a unique temporary file in the same folder, syncs it,
and atomically renames it over `deck.json`. It preserves existing file
permissions, then syncs the directory. A directory-sync warning means the rename
succeeded but durability could not be confirmed. Temporary files created by a
failed operation are cleaned up; unrelated files are retained.

First Save and Save As create a new named project or, after explicit confirmation,
replace an existing project's deck.json. The revision shown at confirmation is
rechecked under the normal save lock: a subsequent external edit blocks overwrite.
Cancel is read-only. Existing assets, exports and unrelated files remain intact.
Rename still refuses collisions; it does not merge two folders. Relative project
assets still block Save As until asset copying is implemented.
Advisory locking coordinates Lectern writers; it cannot stop an unrelated
program that ignores the lock from racing the final check. Filesystem/hardware
behavior still determines power-loss durability.

Folder rename prepares and syncs the new deck first, holds the project lock,
then moves the folder to a sibling name without overwrite or copy/delete
fallback, and commits the deck by atomic file replacement. If replacement
fails after the move, it attempts to restore the original folder name. If that
rollback also fails, the error identifies where to reopen the previous saved
deck. Folder move and deck replacement are two separate filesystem operations:
a crash between them can leave the new folder name with the previous saved
title. There is no cross-operation transaction or recovery journal. The native
application is not yet Flatpak-sandboxed.

Limits: 8 MiB JSON, 256 slides, 10,000 total elements, bounded text and metadata,
validated references and styles. Saves refuse linked deck files and linked lock/assets/exports
members; no project-supplied HTML or JavaScript is executed.
A load error leaves the current presentation available. Save errors retain the
current document, its unsaved marker, and the previous deck on disk when
replacement has not occurred. There is no automatic recovery journal yet.

## Font availability

Family selection uses installed fonts; font names/overrides are saved, not font
files. The stage and inline editor share the resolved family and exact text
styling. Missing fonts use the browser's sans-serif fallback. Portable font
embedding/licensing and frozen export fonts belong to later export work. KaTeX's
bundled mathematics fonts remain unchanged.
