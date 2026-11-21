# Lectern project format, schema 1

A project is a local folder with `deck.json`, `assets/`, and `exports/`.
Lectern creates the latter two directories on save. `.lectern.lock` is a small,
persistent advisory lock file, not evidence of a stale session; never remove
it to bypass a busy-project warning. Opening a project does not modify it.

`deck.json` contains UTF-8 structured JSON, independent of rendered HTML:

- `schema_version`: currently `1`. Unsupported versions and unknown fields
  are rejected without rewriting the project. There are no migrations yet.
- `id`, `title`: stable presentation ID and display name.
- `dimensions`: width and height in slide coordinates, independent of viewport
  size. Schema 1 supports 16:9 sizes, default 1280 × 720.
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
three-slide sample for acceptance checks. Slide/object editing comes next.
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

Save As asks before replacing an existing deck and rechecks the approved bytes
before replacement. Conflicting changes require reopening or another folder.
Advisory locking coordinates Lectern writers; it cannot stop an unrelated
program that ignores the lock from racing the final check. Filesystem/hardware
behavior still determines power-loss durability. The native application is not
yet Flatpak-sandboxed.

Limits: 8 MiB JSON, 256 slides, 10,000 total elements, bounded text and metadata,
validated references and styles. Saves refuse linked deck files and linked lock/assets/exports
members; no project-supplied HTML or JavaScript is executed.
A load error leaves the current presentation available. Save errors retain the
current document, its unsaved marker, and the previous deck on disk when
replacement has not occurred. There is no automatic recovery journal yet.
