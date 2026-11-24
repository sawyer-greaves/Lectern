# 1.3 canvas placement and snapping

The user accepted 1.2 and authorized this 1.3 development work. Compatibility
with older presentations is optional. Keep original projects before trying a
development build. The user subsequently requested the 1.3.0 GitHub release
and current Flatpak installation after checks; see NOTES.md for observed results.

## Off-slide objects

Drag objects across the slide edge or enter negative/off-slide X/Y values.
The paper remains the presentation boundary. Editing may use the pasteboard
one slide beyond every edge: for a 1280 × 720 slide, the available region is
x = −1280…2560 and y = −720…1440. The entire object must fit within that region.
Width/Height are independent, at least one unit, and at most twice the slide's
width/height. Nonfinite values and geometry beyond those limits fail atomically;
the warning appears beside the position controls.

**Show all objects** fits this whole pasteboard into the stage. Turn it off to
fit the paper. A numeric edit or native selection of an off-slide object reveals
the pasteboard automatically. This view choice never changes saved geometry.

The **Objects on this slide** dropdown under Edit includes a Select an object
entry for clearing selection and lists every object, including
fully off-slide ones, in stacking order. Choose an object to inspect/edit it.
**Bring onto slide** moves it inside the paper in one undoable edit, preserving
its size unless it is larger than the slide. Oversized objects shrink to fit,
keeping proportions subject to the one-unit minimum dimension. Source links,
content and style are retained. Undo returns the exact original geometry.

Arrow nudges still move one slide unit, including across paper edges. They stop
at pasteboard limits and leave text/field caret movement alone. Clipboard paste
retains off-slide geometry and size, adds a small bounded offset, and constrains
the result to the target pasteboard. A target too small for the object reports
an error. Save/reopen retains the geometry; new saves use schema 8.

## Optional snapping

**Snap to objects and slide** in Canvas starts enabled for a new app
window; uncheck it to disable snapping. The chosen nine-point reference controls which point of the moving
object snaps. Its horizontal and vertical coordinates independently align to:

- the slide's left/center/right and top/middle/bottom guides;
- other objects' edges and centers, including off-slide objects.

A target must be within six screen pixels; the nearest valid target on each
axis wins. Dashed orange lines show the matched guides during dragging.
**Alt-drag** temporarily bypasses snapping. It never runs code or activates
media. Proportional resize, independent Width/Height and the existing figure
aspect-ratio behavior remain available. Resize, typed coordinates and arrow
nudges do not snap, so exact corrections remain possible.

Changing the reference, toggling snapping, selecting objects or changing the
pasteboard view never moves objects, dirties the project or adds history.
Preferences are per-window UI state, retained through document switches, and
are not saved into the presentation. Escape cancels a drag; releasing commits
one validated rectangle and one undo step. No guide positions enter saved data.

## Ruler label correction

The widened viewport gutter keeps complete 0.25/0.75 labels clear of the left panel.
All labels, including 0 and 1, center on their graduation coordinates. Left-ruler
numbers are right-aligned before the ticks, with a gap, and centered vertically
on their marks. Selection and snapping guides skip the numeric label bands.
The native diagnostic checks actual text bounds at normal and
narrower pane widths and in the pasteboard view.

## Output boundary

Thumbnails, audience/next-slide views, standalone HTML and PDF show only the
paper. Objects crossing an edge are clipped, and fully off-slide objects are
invisible. Their source remains in the editable project; HTML retains the
structured rendered content beneath clipping. Private presenter notes retain
their separate existing exclusion. The pasteboard, object picker, selection and snap guides
are editor-only.

## Checks and recovery

From the repository root with the existing approved offline development image:

```sh
bash dev/cargo.sh test --locked
node dev/tests/geometry.test.cjs
node dev/tests/inline-editor.test.cjs
node dev/tests/math.test.cjs
node dev/tests/interactive.test.cjs
bash dev/cargo.sh build --locked
LECTERN_VERIFY_APPEARANCE=light GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_3=1 ./target/debug/lectern
```

Expected: all Rust/JavaScript tests pass, the build is warning-free, and the
native diagnostic prints `1.3 CANVAS CHECK PASSED` with a disposable
`.cache/v13-canvas-*` directory. Native checks exercise the real pointer handlers
with synthetic coordinates: ruler text bounds, reference snapping, guides, release/cancel, Alt
bypass, one-step history, native selection/recovery, save/reopen/fresh-process
validation and HTML/PDF clipping. Exact app-window captures and exported files
stay in that directory. They contain generated test content only.

Do not rebuild while a native diagnostic is running. On failure, keep logs and
test output, fix the reported cause, then rebuild/retry. No downloads, software
installation, expanded desktop access or physical printer tests are needed.

Manual acceptance in the development app:

1. Drag/resize objects partly and fully off each edge. Check Show all objects at
   narrow/wide pane sizes, select off-slide objects from the dropdown, and bring
   them back. Undo/redo should restore exact geometry and source links.
2. Try all nine reference points with Snap on/off, Alt-drag, targets near each
   slide/other-object edge, and several window widths. Check feedback and no jump
   when changing options. Try Shift-resize and proportional media resizing.
3. Edit negative X/Y and large Width/Height, then enter a value beyond pasteboard
   limits. Check the nearby error and correction. Try arrow nudges and cancelling
   drags. Rich-text caret editing and focus-only numeric scrolling should persist.
4. Save/reopen a new test project. Compare editor, thumbnails, presenter and
   HTML/PDF for partial/fully off-slide objects. Media activation stays explicit;
   notes remain private. Physical pointer/focus and appearance checks are user
   acceptance, not established by synthetic events alone.
