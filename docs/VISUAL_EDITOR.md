# Milestone 3 visual editor

Build without network access using the existing rootless development image:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
```

Success means all Rust tests pass and `target/debug/lectern` builds without
warnings. A missing cached dependency or native library needs diagnosis and
manual download/installation approval; do not change sandbox settings to work
around it. Keep error output for review.

After desktop approval, launch:

```bash
./target/debug/lectern
```

Use New for a blank presentation, or edit the three startup samples. Add blank
slide appends and selects a slide; slides have generated names in this milestone.
Add text object inserts a selected text box. Click any object to select it;
click blank paper or press Escape to clear selection. Drag an object to move it,
or drag the square at its lower-right corner to resize it. Geometry stays inside
the slide and uses slide coordinates, independent of window size. Each completed
gesture is one undo step; Escape or pointer cancellation restores its starting
rectangle. Optional snapping/alignment guides are not implemented yet.

The inspector edits X, Y, width, height and, for text, source, font size and hex
color. Click Apply properties to commit the fields together as one undo step.
Invalid geometry/styles produce an error and leave the Rust model unchanged.
Inspector fields are drafts until Apply; selecting another object replaces them.
Delete object removes the selection; Delete/Backspace also works on the canvas.

Double-click text to open its source directly on the paper. Apply (Ctrl+Enter)
commits it as one undo step; Cancel (Escape) discards that draft. While this
editor is open, slide selection and document actions are disabled: finish or
cancel the draft before saving, navigating or closing. Arrows edit the text.
The source supports **bold**, *italic*, `code` and newlines, with a rendered
preview after Apply. Delimiters do not nest; raw HTML, links, lists and headings
are literal. Inline math and equation editing belong to Milestone 4.

Undo uses the header button or Ctrl+Z; Redo uses its button, Ctrl+Shift+Z or
Ctrl+Y. History covers object edits and adding slides, persists across Save,
and resets on New/Open/restart. It retains up to 50 snapshots with a 16 MiB
serialized budget per direction (at least one snapshot). A new edit clears
redo. Rename remains a separate project operation. Undo/redo refreshes all
slide previews using the same renderer and briefly shows the preparation cover.

Save, Save As, named folders, rename-on-save and conflict checking retain the
Milestone 2 behavior. Undoing back to the saved deck clears the unsaved marker.
Saving stores validated Rust data, never DOM, selection or editing controls.

## Native diagnostic

After separate desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

This exercises native Add/Apply, synthetic DOM drag/resize events at the actual
viewport scale, direct source editing, protected navigation, Markdown escaping,
stale-message rejection, undo/redo, atomic save/reopen and fresh-process project
validation. It checks model-to-DOM rectangles and captures only Lectern's window
to `.cache/screenshots/milestone3.png`. Each run creates a uniquely named ignored
fixture in `.cache/milestone3-check-*`; it does not modify an existing project.
Expected: `EDITOR CHECK PASSED` and exit status zero. On failure retain the
terminal output, keep real projects intact, and report the failing check.
Synthetic events do not establish physical mouse/keyboard delivery.

## User acceptance before Milestone 4

1. Add text, select it, drag it, resize it and change inspector properties.
2. Double-click, enter bold/italic/code source, Apply, then test Cancel on a
   second draft. Check arrows stay in text; after Apply, arrows change slides.
3. Undo/redo each change, including deletion and adding a blank slide. Resize
   the window/dividers and repeat a drag. Confirm previews update.
4. Save a named project, close, reopen in a fresh process, and compare text,
   geometry, styles, slide count and previews. Undo history should be empty.
5. Try an invalid width/color and cancel an unsaved-changes prompt. Confirm the
   deck remains available. Report any warnings or discrepancies.

Stop for the user's acceptance; do not start mathematics editing in Milestone 4.
