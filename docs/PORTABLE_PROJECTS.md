# Project-owned assets and editable ZIP sharing (1.5)

The user accepted 1.4 and authorized this 1.5 development work. Installed/published
1.3.0 remains separate. Backward compatibility is optional for all 1.x versions;
keep originals and use disposable projects for testing. The user subsequently authorized the GitHub1.5.0 release; installed1.3.0 remains
unchanged. Publishing does not install or update the app.

## Links and project copies

New figures, videos and HTML objects start linked. Relative `project` links still
follow a source inside the project; absolute `external` links follow an external
source or selected portal grant. Neither is automatically owned.

Select media and click **Make project copy**. Confirmation explains that the
original stays unchanged and shared sources update together. HTML copies its
source AND static preview as one undo step. Save an unsaved presentation first
when prompted; cancelling either dialog keeps links unchanged. Copied files live
inside `assets/owned/` with generated names, avoiding basename collisions. IDs,
shared references, geometry, reveal steps and playback settings stay unchanged.
**Source details** and the status distinguish Linked from Project copy.

**Presentation menu → Make project copies of all assets** also handles the
presentation logo and every referenced source. Already-owned sources are skipped.
It is disabled when there are no linked sources to collect. Missing, invalid or
oversized input prevents the entire document edit, rather than silently skipping
it. Source files are validated before any copies are created. A write/storage
failure may leave unreferenced copies; originals and document state are preserved.

Undo restores live links; Redo restores owned references. Copied files remain on
disk so history works. No automatic deletion or cleanup is performed. Undo cannot
recreate an external original that someone moved/deleted. Relink chooses another
live source; Make project copy can detach it again.

Save As copies owned files needed by both the current deck and its Undo/Redo
history. Relative live links continue pointing at their originals. Rename moves
all project contents together. Existing asset files are never overwritten: matching
bytes can be reused, conflicting bytes cause an error before deck replacement.
A failed new project copy can leave an incomplete destination folder; retain the
error, fix permissions/storage or choose a fresh destination, then retry. The source
project stays available. Cross-project object paste remains link-based; its status
shows Linked and Make project copy can collect it into the destination. Same-project
paste reuses the existing source ID.

## Editable ZIP

**Presentation menu → Export project ZIP** freezes the current editable project
with every referenced asset, including video, HTML plus preview and the logo.
It preserves slides, editable sources, embedded designs, fonts by family name,
notes, sections, styles, geometry and reveal groups. It includes **private presenter
notes**, stated in the picker and archive README. ZIP files use owner-only file
permissions when written by Lectern.

The ZIP is named after the presentation by default. Its root contains
`deck.json`, `README.txt` and `assets/owned/…`, with no extra wrapper folder. It excludes undo history, unreferenced asset
metadata, unrelated project files, lock files and old exports. Names are generated,
so identical original basenames do not collide. Existing source paths/portal grants
are replaced by relative owned references. The current project and its live links
are unchanged; ZIP export adds no document history and does not Save pending edits.
A never-saved deck can export a ZIP if all referenced sources are accessible.

Extract the ENTIRE ZIP into a folder named after the presentation, then Open
that folder (or its deck.json). For example, `Presentation Name.zip` extracts
into `Presentation Name/deck.json` and `Presentation Name/assets/…`. Direct ZIP import/editing is not
implemented. Assets no longer depend on the originals; the extracted folder uses
the normal selected-directory grant. Font files are not bundled or installed:
matching font families may need to be present on the recipient machine. HTML
objects must already be self-contained under the existing offline rules; packaging
does not crawl adjacent folders, download libraries or activate scripts/media.

The archive is standard ZIP32 with uncompressed STORE members; image/video files
are usually already compressed. No new dependency or archive executable is used
by the app. Copies and ZIPs allow **256 MiB total source data**, bounded by existing
per-format limits: **32 MiB static/HTML/GIF**, **512 MiB MP4/WebM** (therefore at most
256 MiB for a video in this package), plus **8 MiB deck JSON**. A missing/corrupt
source or size failure preserves prior ZIP output. Output cannot replace a source,
project data or the asset store, including files retained only for history.

**Export HTML** continues to embed sources and portable fonts in one standalone
file through its existing button. It excludes private notes; interaction remains
explicit and isolated. There is no second HTML ZIP option. PDF stays static.

## Checks and recovery

Run from the repository root with the approved offline tools:

```sh
bash dev/cargo.sh test --locked
node dev/tests/geometry.test.cjs
node dev/tests/appearances.test.cjs
node dev/tests/inline-editor.test.cjs
node dev/tests/math.test.cjs
node dev/tests/interactive.test.cjs
bash dev/cargo.sh build --locked
LECTERN_VERIFY_APPEARANCE=light GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_5=1 ./target/debug/lectern
LECTERN_VERIFY_APPEARANCE=dark GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_5=1 ./target/debug/lectern
```

Expected: passing suites, warning-free build and `1.5 PORTABLE PROJECT CHECK PASSED`.
Generated `.cache/v15-portable-*` fixtures contain logs, archives, an extracted
project and fresh-process HTML. Independent Python `zipfile` CRC/member/byte
verification is invoked by the native suite using `dev/test-portable-zip.py`.
Fresh-process native checks reopen the extracted deck, decode its sources,
export embedded HTML and present it with original generated links unavailable.
For focused source-control captures at different panel widths, add
`LECTERN_VERIFY_1_5_CAPTURE=1` to the native 1.5 command.
Do not rebuild while a native suite runs. On failure preserve its exact log and
fixture, fix the cause, rebuild offline and rerun the affected check. No download,
installation, sound test or extra filesystem permission is needed.

## Manual acceptance

For a development checkout, launch `./target/debug/lectern` freshly from its root.
An installed recipient can use `flatpak run io.github.sawyer_greaves.Lectern`. Use copies.

1. In an unsaved presentation link a figure, muted video and self-contained HTML
   with a preview. Try cancelling Make project copy; then confirm and use the
   real Save picker. Check Project copy status/details, same geometry and IDs,
   Undo/Redo and relinking. Shared references and HTML/preview update together.
2. Add a linked logo and several assets sharing original basenames. Use Make
   project copies of all assets. Rename or edit only your disposable originals;
   copies keep working. Save/reopen, Rename and Save As. With an undone copy in
   history, Save As and Redo; the destination must retain that owned asset too.
3. Export project ZIP with unsaved edits. Extract elsewhere and Open it with
   original test sources unavailable. Edit, save/reopen, present/reveal muted video,
   explicitly interact with HTML, and export HTML/PDF. Check logo, notes (private),
   styling, clipping and grouping. ZIP export must not change the current deck's
   links or add history. HTML still plays offline from one file and excludes notes.
4. Try a missing/corrupt source, conflicting destination owned file and a cancelled
   ZIP picker. Previous outputs/source files must remain unchanged. Keep failing
   fixtures/logs, choose fresh destinations for recovery and never use personal
   originals as disposable data.

Physical file-picker/portal/drag acceptance remains the recipient's check. GitHub
1.5.0 publication is authorized; installation and 1.6 work require a new request.

In 1.6, presentation backgrounds are included like logos and object assets, even
when the selected template is Blank. They remain presentation-specific rather
than part of an exported reusable theme/template. Open 1.6 projects with 1.6;
backward compatibility between development 1.x versions is not guaranteed.

1.7 adds BibTeX bibliography assets. Project copies and ZIPs carry the complete
source file, including uncited records, and preserve validated citation settings
and generated-reference identity. HTML/PDF emit only cited reference records and
resolved labels. Open these projects with Lectern 1.7. ZIP archives must first be
extracted; Open now explains choosing the folder containing deck.json.
