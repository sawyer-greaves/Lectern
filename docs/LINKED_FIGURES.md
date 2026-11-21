# Linked figures — Milestone 5

Milestones 0–5 are accepted. PDF, sizing, macro and pane refinements are ready
for user retesting; stop for approval before Milestone 6 templates/roadmap work. The build image includes Poppler GLib; installing it in a fresh development
image requires the usual manual approval.

## Insert and edit

Choose **Create → Add Object → Figure…**, then select a local PNG, JPEG, SVG or single-page PDF.
Lectern keeps a live link to that file. It does not copy or modify the source.
A new figure starts centered, with its source proportions fitted within 60% of
the slide. Move/resize it using the existing handles or inspector. Canvas resizing preserves figure proportions automatically, including at slide
bounds. Text and equation boxes retain their optional Shift-resize behavior.

The inspector's selection card identifies Figure. Its fields show the source
path, availability and **Relink…**, followed by Arrange and Delete. Figures use
contain fitting: the complete image stays inside the saved box without distortion
or cropping. Changing the source's proportions may leave space inside that box.

A file below the saved project's `assets/` directory uses a relative project
link where possible. Other chosen files use absolute links. Unsaved presentations
use absolute links. Files outside the project remain external live dependencies;
keep them available if you move or share the project. No empty assets directory
is created. The finished Flatpak/portal behavior remains Milestone 8 work.

## Refresh, missing files and relinking

Source overwrites and editor-style atomic replacements refresh automatically.
Gio directory monitors watch the source locations; periodic metadata checks
also recover missing/restored files and missing/replaced parent directories.
Current and other slides' thumbnails refresh with the existing renderer.
Finishing an active text session or pending inspector entry lets queued preview
refreshes proceed. The center may briefly retain its prior image while previews
are regenerated. Refresh changes image pixels, not saved geometry or history.

A missing, unreadable or invalid file shows a placeholder within the same box.
The source path/status remain in the inspector. Choose Relink to select another
supported image. When an existing frame contains padding (for example after a changed source
aspect ratio or independent inspector Width/Height entries), **Fit box to image**
appears. It shrinks the frame to the currently visible image, keeping those
pixels in place. This is one undo step. Relink keeps the selected object ID, position, size and stacking;
it affects only that figure, even when other figures shared the original link.
Restoring a missing source at its original path also recovers automatically.
Incomplete file writes may briefly show a placeholder before the next update.

Insertion and relinking each take one undo step. Undo/redo retains the links;
it does not restore older versions of external files. Whole-object copy/paste
preserves link metadata, geometry and stacking behavior. Pasting into another
project keeps a link to the original source; it does not import the image file.

Saving stores only validated link metadata and object geometry. Reopening a
chosen project follows its linked image paths. Save As keeps relative live links
pointing to the original project files by converting those links to absolute
paths, including history snapshots; it does not silently retarget them into the
new folder. Rename-and-Save moves project-relative links with the project folder.
External links retain their original paths.

## Supported files and limits

PDF figures must contain exactly one page; multipage PDFs show a clear page-count
error without changing the deck. Password-protected or damaged PDFs are refused.
Poppler renders a bounded local preview; the original PDF remains linked for
refresh/relink/save/reopen. A source that becomes multipage shows a placeholder
until restored to one page. PDF figure support is separate from slide export.

PNG/JPEG are decoded with existing GTK image libraries. SVG is rasterized through
the installed SVG image decoder without a filename/base URI; only PNG preview
bytes are served to WebKit. SVG scripts, DOM and external file references do not
enter the stage. Use self-contained SVGs, including embedded images when needed;
SVGs depending on separate referenced images may omit those referenced parts.
The original SVG stays untouched for future export work.

Source files are limited to 32 MiB. Raster/SVG sources support up to 64 megapixels
and 32768 pixels on either axis. PDF page dimensions must be positive, finite
and no more than 32768 points per axis.
Previews fit within 2048 pixels per axis; the session cache is limited to
128 MiB of PNG preview data. Unsupported/corrupt/oversized sources produce
concise errors. Source files and project asset folders cannot be symbolic links.
Image decoding runs off the GTK thread. The native development app is not the
finished Flatpak sandbox; existing filesystem permissions apply.

## Checks and manual acceptance

Build and test offline in the existing rootless container:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
```

Expected: passing tests and a warning-free build. Retain failure output and
fixtures; diagnose before rerunning. Do not fetch dependencies, install software
or change sandbox settings to work around failures.

After separate desktop approval, close older instances and launch:

```bash
./target/debug/lectern
```

1. Insert one PNG, JPEG, self-contained SVG and single-page PDF through Figure. Move/resize each,
   change stacking, and check full images fit within their boxes. Try proportional canvas resize and independent inspector Width/Height, then
   Fit box to image if you intentionally changed its frame proportions. Copy/paste a figure across slides.
2. Keep a figure selected and overwrite its source using your normal image tool.
   Also try saving by replacing the file. Expect pixels and every affected
   thumbnail to update without changed position, size, selection or undo history.
   Try a replacement with a different aspect ratio: its box must stay fixed.
3. Move a source file aside. Expect a placeholder, retained geometry and source
   path, and a usable editor. Restore it and expect recovery. Move it again and
   Relink to another PNG/JPEG/SVG. Undo/redo the relink; the exact box should stay.
4. Try linking a corrupt file named `.png`; expect a concise error and unchanged
   deck. Try corrupting an existing linked test source, then restore a valid image.
   Only its preview should fail and recover. Use disposable files for this test.
5. Save, close and reopen the project. Check images, geometry and stacking.
   Disconnect networking and reopen again: local image links must still render.
   Copy/paste into another project and verify it still follows the original file.
6. If you keep sources inside a project's `assets/` folder, link one there, then
   Save As to a different folder. It should still follow the original file.
   Undo an unrelated object edit and check the link still works. Rename-and-Save
   the original project and check its relative links still work after reopening.
7. Recheck inline math arrow entry from both ends, editing and Shift-selection.
   Equation Background should use the same theme color with no new color picker.
   Spot-check accepted Markdown, font, numeric-property and slide-order behavior.

## Native diagnostic

After separate desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern
```

Expected: FIGURES CHECK PASSED and exit zero. Uses a unique ignored
`.cache/milestone5-check-*` fixture, generated sources, real Gio watch events,
shared native linking/relinking operations and diagnostic clipboard data. It
replaces only its generated files, captures only Lectern to
`.cache/screenshots/milestone5.png`, and preserves its fixture for diagnosis.
The console prints the saved project path for a fresh-process check:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES_REOPEN=1 LECTERN_VERIFY_PROJECT=/absolute/path/from/diagnostic ./target/debug/lectern
```

These native-control/DOM checks supplement physical file-dialog, mouse and
keyboard testing. They do not disconnect host networking or establish the
finished Flatpak/portal behavior.


## Refinement retest before Milestone 6

1. Insert a portrait figure and drag its resize handle horizontally and vertically
   without Shift. The box should stay tight to the image, including at slide
   bounds. Move it to a slide edge. Resize existing padded figures again or use
   Fit box to image; Undo must restore the prior frame exactly.
2. Insert a one-page PDF, resize it, change its source and save/reopen offline.
   Select a multipage PDF: expect a single-page error with the page count and
   no new object. The generated tests/fixtures PDFs can be used as disposable
   examples; use a copy when testing source modification.
3. Define a unique command, e.g. `\myNumberSet = \mathbb{R}`, Apply, reopen the
   dialog and check it is prefilled. Save/reopen that deck and repeat. Create a
   new deck: its custom macro list should be empty. `\R` is a standard KaTeX
   command, so it can still render without a custom definition. Ordinary pasted
   text must not bring unrelated macros; pasted math brings only its required
   definitions and aliases.
4. Check light and dark modes with Lectern focused and unfocused. Both sidebars
   should use GNOME sidebar grays and continue through their own top headers.
   Drag both dividers; controls and native close/menu buttons should remain
   usable. New/Open must preserve the layout and renderer.
