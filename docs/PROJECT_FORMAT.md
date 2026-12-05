# Lectern project format, schema 12

A project is a named ordinary folder, for example `Gaussian integral/`, with
`deck.json` inside. First Save and Save As ask for a name and a parent location,
then create that named folder. If the name belongs to an existing readable
Lectern project, the app asks whether to overwrite its presentation data, naming
the exact destination and defaulting to Cancel. Other files in that folder are
preserved. Unrelated folders, files and named child symlinks are not overwritten.
The presentation title and new folder name agree. Names support Unicode but
must fit within 200 UTF-8 bytes and cannot be paths or contain control characters.

`assets/` is optional. Sources placed there can use project-relative live links.
Explicit Make project copy stores owned files beneath assets/owned/; linking
alone does not copy files.
Exports will use a user-chosen destination. Neither empty support folder is
created on save; existing folders and their contents are retained. `.lectern.lock`
is a small, persistent hidden advisory lock file, not evidence of a stale
session; never remove it to bypass a busy-project warning. Opening a project
does not modify it. Where their structure is supported, older schemas decode
in memory without rewriting files. Compatibility is optional for all 1.x versions;
keep originals. The file stays unchanged until Save. New saves use schema 12;
older Lectern builds that only support schema 1 cannot open those new saves.

Rename stages a new title and folder name, marked as unsaved. Save shows the
exact old/new folder paths before moving a saved project. It moves all contents
together, preserving relative asset links. Cancel keeps the pending change in
the app and leaves the folder untouched. Ordinary Save on an older project
never silently renames its containing folder. Use Save As to create a dedicated
named copy if its old folder contains other work.

This remains a documented JSON schema specific to Lectern, stored in standard,
readable files. No custom binary container is used. The user chose named
folders for editing, with standard editable-project ZIP sharing added in 1.5.

`deck.json` contains UTF-8 structured JSON, independent of rendered HTML:

- `schema_version`: currently `12`; earlier schemas have limited in-memory decoding where their structure is supported. Other versions
  and unknown fields are rejected without rewriting the project.
- `default_font`: the presentation font family, initially `Adwaita Sans`.
  Text styles use optional `font_family`: null inherits the default, and a named
  family is a persistent per-box override. Font names are bounded and validated;
  no font file paths or arbitrary CSS are accepted.
- `id`, `title`: stable presentation ID and display name.
- `dimensions`: width and height in slide coordinates, independent of viewport
  size. The model supports 16:9 sizes, default 1280 × 720.
- `theme_id`: `lectern-default` (Light), `lectern-dark`, or an embedded theme ID; `template`: `blank`, `academic` or an embedded layout ID,
  plus institution, department, and optional logo asset reference.
- `sections`: stable IDs and titles; each slide may reference a section ID.
- `assets`: stable ID, media type (`png`, `jpeg`, `svg`, `pdf`), and source. A
  `project` source uses a relative path beneath `assets/`; an `external` source
  records an absolute path. Asset paths do not determine element geometry.
- `math_macros`: a map of deck-wide macro definitions.
- `slides`: ordered stable IDs, titles, optional section references, and ordered
  elements. Element order determines stacking. Each element has a stable ID,
  `rect` (`x`, `y`, `width`, `height`), and tagged `content`.

Content types are `text` (text and explicit typography), `math` (LaTeX, caption,
font size/color/panel style), `diagram` (the trusted bundled Gaussian drawing
and caption), and `figure` (an asset reference). IDs must be unique across the
deck. Coordinates must be finite with positive sizes, within the bounded pasteboard
defined in the schema-8 section below.
JSON numbers retain full `f64` precision through save/load. Rendering follows
these stored rectangles; it never derives coordinates from asset dimensions.
The authoritative definitions and field names are in `src/model.rs`.

Milestone 2 has native New, Open Project Folder, Save, Save As, and Rename
Presentation. A new presentation contains one blank slide. Startup retains the
three-slide sample for acceptance checks. Milestone 3 adds validated visual
editing, history, slide ordering and font selection.
Milestone 5 adds linked-figure rendering/monitoring and relinking; Milestone 6 adds shared template branding and derived section roadmaps; export
remains later work. Opening a chosen project follows its
validated local image paths. Bounded native decoders produce session-only PNG
previews, served through internal ID/revision URLs; raw file paths, SVG DOM and
rendered HTML are not stored in slides. Missing or invalid sources retain their
metadata/geometry and show placeholders. Ordinary Save keeps link paths intact.
Save As converts project-relative links (and history snapshots) into absolute
links to the original sources, preserving their live meaning without copying
files. Rename-and-Save moves project-relative sources with the folder. See
[linked figures](LINKED_FIGURES.md) for limits, behavior and acceptance tests.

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
Rename still refuses collisions; it does not merge two folders. Save As keeps relative image links pointing at their original files using
absolute paths.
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


## PDF figure extension

Schema 2 assets now also accept media_type `pdf` for linked single-page PDFs.
No page selection field is stored because multipage input is rejected. As with
other figures, only link metadata and geometry are saved, never rasterized PNG
previews. Older builds that do not recognize `pdf` reject such decks safely;
existing PNG/JPEG/SVG projects retain their format and behavior.

Milestone 6 edits the existing template and sections metadata through validated
operations. Removing sections clears affected slide assignments atomically; undo
restores them. Logo links use the same bounded preview pipeline as figures. See
[templates and roadmap](TEMPLATES.md) for behavior and acceptance tests.

## Equation alignment and slide organization

Math style accepts optional `align`: `left`, `center` or `right`. Missing alignment
keeps older equations centered. Center is omitted when saving; non-center choices
are saved. This is a schema-2 extension: older builds reject equations carrying
an unfamiliar alignment field safely. Text uses its existing style.align field.
Alignment survives object clipboard transfer and slide duplication. No rendered
HTML is saved. Duplicate slide assigns new slide and object IDs, retains section
and asset references, and copies source/styles/geometry. Numbering stays derived.
Delete slide removes only the slide from the deck and supports undo; it does not
remove source files or section definitions. The final slide cannot be deleted.

## Video extension

Schema 2 accepts content `video` with an asset_id and playback object containing
boolean looping/muted settings. Playback defaults to not looping and muted if the
playback object is absent. Asset media_type also accepts mp4, gif and webm. M4V
uses mp4 metadata. Existing decks retain their format/behavior; older builds
reject video types safely. Figure objects and logos remain static formats.
Only linked metadata, geometry and settings persist. Posters, active playback,
blob URLs and imported bytes do not. Relative/absolute link rules match figures,
including Save As/history rebasing and rename behavior. See [video](VIDEO.md).

Milestone 7 exports are derived standalone files, separate from project persistence.
No rendered HTML, frozen bytes or export progress is saved into deck.json. See
[export](EXPORT.md) for snapshot/font behavior and output limits.

## Schema 3: embedded designs and explicit paint roles

`designs` holds `palettes` and `templates` lists with validated lectern-design
template-v1 / palette-v1 / theme-v2 definitions. Selected IDs must resolve to a built-in or the appropriate
embedded kind. Import sources are not saved as paths or needed after Save.
See [customization](CUSTOMIZATION.md) for complete fields, bounds and semantics.
No rendered HTML, CSS, pixels or imported executable resources are stored.

Legacy schemas 1/2 migrate in memory without rewriting files. All existing color
strings remain literal fixed overrides, regardless of matching palette colors.
Schema 3 text/math style.color additionally accepts `role:<supported-role>`;
new insertions bind explicitly. Equation style.background_role defaults to
`surface` when absent, or holds a validated palette role; cross-deck clipboard
may freeze it as a six-digit hex color. The Background visibility flag remains
independent. Default font and per-object family overrides retain their semantics.

Design import/selection and branding Apply are atomic undo steps; histories hold
structured definitions. Template changes leave saved slide content/geometry
unchanged. Clipboard keeps role bindings within a presentation and freezes
resolved object colors when pasting into another presentation. Shared code/task
and panel border colors follow the destination palette. Old builds reject
schema 4 safely. Unknown fields/IDs/roles and invalid embedded definitions fail
load without replacing the current presentation or rewriting disk data.

## Schema 4: named theme text styles

Text style may store `preset`: title, heading, body or caption, and explicit
`preset_overrides` booleans for font_family/font_size/color. Missing preset is
Custom; missing overrides means all three inherit while bound. The stored style
fields remain valid fallback/current snapshots; the renderer resolves unoverridden
properties from the selected theme's named style. A null preset font inherits the
presentation font. Reset clears flags; Custom captures current values and detaches
the named binding. Manual color roles remain independent of named typography.
Legacy typography is never inferred from matching values. Schemas 1–3 migrate
in memory with no bindings and preserve content/geometry/overrides.

Personal library data is separate from deck.json; Apply remembers custom designs
for later sessions, while selected definitions remain embedded for independent
project portability. Undo does not remove library entries. See
[customization](CUSTOMIZATION.md) and the bundled [Help guide](HELP.md).

## Schema 5: private presenter notes

Each slide has optional `notes`: plain UTF-8 text, empty when missing and omitted
when empty on Save. Maximum 32 KiB per slide / 1 MiB combined; null characters
are invalid. SetSlideNotes is a validated atomic operation. Slide duplication,
reorder/deletion and history retain notes with slide identity. Schemas 1–4 migrate
in memory without rewriting files until Save. Older builds reject schema 5.

Notes stay in structured project data, never slide HTML, thumbnails, object
clipboard, audience/next-preview documents or HTML/PDF exports. Timer, display
choice and live navigation state are not persisted. See [presenter mode](PRESENTER.md).


## Schema 6: interactive HTML source and static companion

`interactive_html` content has `asset_id` (media_type `html`) and
`poster_asset_id` (a static PNG/JPEG/SVG/single-page PDF asset). Both are linked
sources, using existing project-relative/external path semantics and safe Save As
rebasing. Deck JSON/clipboard carry links, not HTML markup or running state.
SetInteractiveSources replaces both links atomically without touching geometry.
Object clipboard version 2 carries the pair; ordinary objects retain version 1.
Schemas 1–5 migrate in memory; old builds reject schema 6. HTML cannot be a static
figure, companion or template logo. See [interactive HTML](INTERACTIVE_HTML.md).


### Descriptor locks and document portals

Saving holds a nonblocking open-file-description POSIX lock on `.lectern.lock`.
Where supported, it also retains the existing flock lock for compatibility.
Document-portal FUSE forwards the POSIX lock but rejects flock with ENOSYS;
unsupported mechanisms are skipped only when the other lock was acquired.
Contention or any other locking error still prevents saving. Both locks are
explicitly released, including when another descriptor was inherited by a child.
Current native and Flatpak builds therefore coordinate through portal aliases.
Avoid editing one project concurrently in an older development build, which only
uses flock, and the Flatpak. Revision checks and atomic writes remain in place.

When Open grants only a project directory through the document portal, that root
directory cannot itself be renamed. Rename and Save requests its containing
folder through the normal folder picker. Lectern uses Documents.GetHostPaths on
its own grants to verify that the selected parent is the original host parent,
then checks the exact saved revision through that parent alias before renaming.
Choosing an unrelated folder, cancelling, or detecting an external edit leaves
the project unchanged. No blanket filesystem grant is required.

## 1.1 Save access

Primary Save still invokes the existing Save operation (Ctrl+S). The adjacent
arrow offers Save As (Ctrl+Shift+S); the presentation menu no longer duplicates
it. Rename, confirmation, portal parent selection/cancellation, locking and
revision/overwrite protection are unchanged. No schema change accompanies the
new header or explicit named-role picker.


## 1.2 development: rich text (schema 7)

New creation uses `content.type: "text"` for prose, inline/display mathematics,
fenced code and nested lists. Raw source is stored in `text`; no rendered HTML
is saved. See [source syntax](RICH_TEXT.md). Text style adds `panel` (default
false), `background_role` (default `surface`, validated role or fixed hex), and
`code_font_family` (default `monospace`, independently validated family name).
The code family applies to inline and fenced code; exports freeze resolved fonts.
Existing internal `math` fixtures remain readable where supported; no old-project
conversion or compatibility guarantee is part of 1.2. Retain original projects
before trying this development build. Unsupported schema versions fail validation.


## 1.3 development: bounded off-slide geometry (schema 8)

The content/rectangle shape is unchanged; the geometry policy changes. Rectangles
may cross the paper or be fully off-slide. Their entire bounds must lie in the
region from (−slide width, −slide height) to (2×slide width, 2×slide height).
Dimensions are finite, at least one unit, and at most twice the corresponding
slide dimension. Invalid edits/loads fail validation; old files are never rewritten
on Open. Backward compatibility is optional during development. Snapping,
reference, selection, guides and pasteboard view are UI state, never persisted.
Output clips at the paper. See [canvas behavior and checks](CANVAS.md).


## 1.4 refinements: reveal groups and font inheritance (schema 10)

`slide.appearances` is an ordered list of nonempty steps, for example:

```json
[{"objects":[{"object_id":"title","play":false},{"object_id":"video","play":true}]}]
```

Each real object may occur once across the whole sequence. Step/reference counts
are bounded by the slide's object count and existing deck limits; dangling,
duplicate, empty or malformed groups fail atomically. `play:true` is valid only
for a video object and means reveal-and-play on that forward advance. There are
no executable expressions or playback positions in saved data. Delete prunes
references and empty groups; slide duplication remaps IDs and retains flags;
paste starts always visible. Element stacking and reveal order are independent.

`deck.default_code_font` is a validated family name, initially `monospace`.
`text.style.code_font_family` is null to inherit it or an explicit family override,
matching the existing optional text family behavior. The combined native toggle
clears both font overrides or allows separate custom choices; theme text-style
inheritance remains intact. Clipboard includes source text/code defaults so a
paste into another presentation retains appearance. No fonts are installed.

The format remains data-only and bounded. Old nonempty schema-9 sequences do not
have guaranteed compatibility. Keep originals; failed Open never rewrites them.
Current step, media playback and UI preferences are never saved.


## 1.5 development: owned source files (schema 11)

An asset source can be `{"kind":"owned","path":"assets/owned/<filename>"}`.
The path is relative, safe, directly beneath assets/owned/, never an external path.
`project` remains a relative LIVE LINK and `external` an absolute LIVE LINK;
relative placement alone does not imply ownership. Copying explicitly changes
source metadata without changing IDs/references, geometry or authored content.
Files are never embedded in deck.json. Open validates data without rewriting it.
No compatibility/migration guarantee applies to previous 1.x versions.

Save As copies current/history owned files; Rename moves them with the folder.
Undo/Redo retains file references and never deletes originals or owned files.
Failed copies may retain unreferenced files, while document updates remain atomic.
ZIP shares a frozen current deck and referenced sources as owned files, excluding
unused metadata, history and unrelated files. Includes private notes; font files
are not bundled. Extract externally, then Open the resulting ordinary folder.
See [ownership, archive limits and acceptance checks](PORTABLE_PROJECTS.md).


## 1.5 refinements: HTML reveal interaction (schema 12)

Reveal references add `interact` (boolean, defaultfalse), valid only for HTML
objects. Existing video `play` is video-only, so both flags cannot be true on any
one object. These flags request activation only on the configured forward reveal;
runtime iframe/player instances are transient, never saved. See [appearances](APPEARANCES.md).
ZIP members now start at deck.json/assets rather than inside a wrapper folder;
extract into a named directory and Open that directory. All 1.x compatibility is
optional; preserve originals on invalid/unsupported Open.

## Video playback placement (1.8)

Schema13 video content retains playback metadata alongside the asset ID:

```json
{"type":"video","asset_id":"clip-id","playback":{"looping":false,"muted":true,"placement":"slide"}}
```

`placement` is `fullscreen` (default, including when absent) or `slide`. It controls
manual and reveal-and-play playback in native presentations and HTML. It does not
change the element rectangle, editor preview or native PowerPoint video placement.
