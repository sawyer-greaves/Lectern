# Milestone 3 visual editor

Build/test in the existing offline rootless development image:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
```

Expected: passing Rust tests and a warning-free `target/debug/lectern` build.
Preserve error output if a command fails. Missing libraries/dependencies require
separate installation/download approval; do not weaken sandbox settings.
After separate desktop approval, close older app instances and launch:

```bash
./target/debug/lectern
```

## Slides and geometry

New starts one blank slide; Add blank slide appends/selects another. The up/down
buttons above the overview move the selected slide one position, retaining its
identity, content and section assignment. They are disabled at the ends. Slide
numbers in the overview and the Academic footer derive from the new order.
The same renderer refreshes cached previews behind a frozen paper image, without
a preparation splash. A large deck can take longer while previews refresh.
Slide drag-and-drop is not implemented; use these buttons.

Click objects to select; drag to move or use the lower-right square to resize.
Geometry remains inside the paper. Each completed gesture is one undo step;
Escape or pointer cancellation restores its starting rectangle. Optional guides
and snapping remain future work. Delete object or canvas Delete/Backspace removes
the selection. Add text object inserts a new text box.

## Inspector properties

X, Y, width, height, font size and hex color commit on **Enter or focus loss**.
There is no timer and no Apply button: pausing while typing 310 cannot commit 31.
The multiline Text field commits on focus loss; Enter inserts a newline there.
Ctrl+B/Ctrl+I toggle bold/italic delimiters around its selection or at the caret.

The swatch beside the color code previews valid colors and opens a native basic
color picker. Choosing a color commits it. Codes use #RRGGBB. Invalid codes show
only “Invalid color code”; the last valid model color remains unchanged. Other
invalid properties likewise retain the validated deck and show an inline error.

## Direct text editing and Markdown

Double-click text to edit on the paper. The source and a formatted live preview
appear together. Typing updates Rust's validated text immediately without
replacing the active editor. Click outside or Done to finish; Ctrl+Enter is an
optional shortcut, not required. Escape/Cancel restores the text from before
that editing session. One completed session is one document undo step. Document
actions and slide navigation wait until the session finishes; arrows edit text.

Ctrl+B and Ctrl+I toggle formatting in both text editors. Supported source:

```text
**Bold** and *italic*, or ***both***, plus `code`.
- A bullet
* Another bullet
- [ ] An unchecked task
- [x] A completed task
```

Lists are flat. Task boxes are rendered markers: change [ ]/[x] in the source
to toggle them. Nested lists, numbered lists, headings and links are future work;
raw HTML stays literal. Inline/display math editing belongs to Milestone 4.
Existing source is interpreted using this syntax without changing saved strings.

## History and projects

Undo: Ctrl+Z/header button. Redo: Ctrl+Shift+Z, Ctrl+Y/header button. History covers
object edits, slide creation and reordering; it survives Save and resets on
New/Open/restart. It retains up to 50 snapshots and a 16 MiB serialized budget
per direction (at least one snapshot). New edits clear redo. Rename is separate.
Undo/redo retains the workspace and caches; initial loading and New/Open can
still show Preparing slides. Brief rendering/preview pauses remain possible.

Named project folders, Save As, rename-on-save and conflict checking retain
Milestone 2 behavior. Saving stores validated Rust data, never the live editor
or rendered HTML. Undoing back to the saved data clears the unsaved marker.

## Native diagnostic

After separate desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Expected: EDITOR CHECK PASSED and exit zero. The test uses native controls and
synthetic DOM events for deferred properties, reordering/numbering, live text,
formatting, history, geometry, internal resources and fresh-process validation.
It creates a unique ignored `.cache/milestone3-check-*` fixture and captures only
Lectern to `.cache/screenshots/milestone3.png`. Retain failures; do not alter real
projects. Synthetic events do not establish physical input delivery.

## User tests before Milestone 4

1. Select a sample slide and move it up/down. Check selected identity, overview
   order and footer number; undo/redo, then save/reopen to confirm the order.
2. In Width, type 31 and pause two seconds: the slide must stay unchanged. Finish
   310 and press Enter; it should apply once. Repeat with focus loss instead of
   Enter. Confirm Apply Now is absent.
3. Enter red in Color and leave it: expect only Invalid color code, with no
   color change. Correct the hex code, then use the swatch/picker to choose a
   different color. Check the code, swatch, canvas and reopened project agree.
4. Double-click text, select a word and use Ctrl+B/Ctrl+I. Type more text and
   check the preview updates while the caret remains usable. Click outside
   without Ctrl+Enter, then undo/redo the whole session. Escape should cancel a
   second session. Repeat shortcuts in the inspector, then leave that field.
5. Enter the bullets and task examples above. Check dots and checked/unchecked
   boxes, then save/restart/reopen and compare content, order and geometry.

Report the numbered step, observed behavior and any terminal warnings. Stop for
user acceptance before Milestone 4.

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
