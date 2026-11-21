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
color. Valid changes apply automatically after a short pause (about a quarter
second) or when you leave the field. Apply now commits immediately. Each group
of changes committed together is one undo step. The bordered Text field contains
the object's actual editable source; the formatted Bold/Italic/Code line is a
syntax hint, with delimiter examples in its tooltip.
Invalid geometry/styles show an inline error and leave the Rust model unchanged.
Correct the field to apply it. Clicking away retains the last valid properties.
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
redo. Rename remains a separate project operation. Undo/redo updates the affected
slide and its preview, retaining the workspace and other cached previews. It
also updates the slide list in place when undoing/redoing slide creation.
The preparation cover is reserved for initial loading and New/Open, not editing
or undo/redo. There can still be a short rendering/thumbnail update pause.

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

1. Start a blank presentation and Add text object. In the inspector, change
   font size from 24 to 40 and wait one second without pressing Apply now. The
   slide and thumbnail should grow the text. Click blank paper and reselect it:
   the inspector must still show 40. Change X from 80 to 160 and color to
   #2050a0; check position and color update and persist after reselecting.
2. Click a native inspector field first, then double-click the text box on the
   slide. Press Ctrl+A and type **Test title**, then Enter and a second line.
   Text must appear as you type; arrows should move the caret without changing
   slides. Ctrl+Enter commits; the first line should be bold. Double-click again,
   type another word, then Escape: that draft must be discarded.
3. Undo/redo the text, size and position changes, then delete/undo the object and
   add/undo/redo a blank slide. The preparation splash must not appear, existing
   thumbnails must remain visible, and only the affected content should change.
   Resize the window/dividers and repeat a drag. Confirm previews still update.
4. Save a named project, close, reopen in a fresh process, and compare text,
   geometry, styles, slide count and previews. Undo history should be empty.
5. Enter an invalid color such as red: expect an inline error and no change to
   the slide. Replace it with #2050a0 and confirm the error clears and the valid
   value persists. Cancel an unsaved-changes prompt and confirm the deck remains.
   Report which step failed, what you saw and any terminal warning.

Stop for the user's acceptance; do not start mathematics editing in Milestone 4.

## Opt-in desktop input diagnostic

After separate desktop approval, the existing system X11/XTest libraries can
exercise actual mouse delivery and trusted keyboard input without installing
software or changing the default GTK backend for normal app launches:

```bash
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_KEYBOARD=1 ./target/debug/lectern
```

`dev/test-editor-input.py` restricts its target to a visible window belonging to
the Lectern diagnostic process, stops typing if that window loses focus, and
uses only the known test phrase. Avoid interacting with the test window while
it runs.

On this host, the helper's final attempt stopped before clicking because
the compositor placed the pointer differently from the X11 coordinates requested.
Treat this helper as experimental, not a passing acceptance check. The default
Wayland native diagnostic checks native/DOM focus and synthetic event handlers;
it does not establish physical input behavior on every desktop/backend. The user
acceptance steps above remain necessary for the normal GNOME launch.
