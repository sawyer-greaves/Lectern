> Current 1.3 canvas workflow: off-slide placement, recovery and optional snapping
> are described in [the canvas guide](CANVAS.md). Historical milestone notes below
> retain the original on-slide bounds and unsnapped behavior for older diagnostics.

> Current 1.2 workflow: use **Rich text** for prose, code and equations. See
> [rich text controls and acceptance checks](RICH_TEXT.md). The milestone notes
> below retain historical Text/Equation instructions for older diagnostics.

# Visual editor and mathematics

Milestones 0–6, video and previous refinements are accepted on 2026-11-21.
Keyboard/sidebar refinements are accepted; Milestone 7 export is authorized.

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

New starts one blank slide; Add Slide appends/selects another. The up/down
compact buttons centered above the thumbnails move the selected slide one position, retaining its
identity, content and section assignment. They are disabled at the ends. Slide
numbers in the overview and the Academic footer derive from the new order.
The same renderer refreshes cached previews behind a frozen paper image, without
a preparation splash. A large deck can take longer while previews refresh.
Drag a thumbnail above/below another to reorder; the insertion line shows its
new position. The list scrolls near its top/bottom during a drag. Dragging between
presentations or from another app is not supported. The up/down buttons remain
available. Right-click a thumbnail for Duplicate slide and Delete slide. Duplicate
inserts/selects a new slide immediately after it, with independent object IDs,
copied content/styles and retained section/figure links. The Academic footer and
overview numbering reflect actual order. Deleting selects a neighboring slide
when needed; the last remaining slide cannot be deleted. Source files stay intact.
All three actions support undo/redo and save/reopen.

Click objects to select; drag to move or use the lower-right square to resize.
**Hold Shift while dragging the resize handle** to preserve its starting aspect
ratio. Release Shift to resize freely. Both dimensions stop together at slide
bounds; Escape/cancellation restores the starting rectangle. The handle tooltip
also explains the shortcut. This constrains the box geometry; it does not scale
text font size. Inspector Width/Height remain independent.
Geometry remains inside the paper. Invalid placement shows
“Cannot place object out of bounds”. Off-slide placement and recovery are
recorded as future canvas work. Each completed gesture is one undo step;
Escape or pointer cancellation restores its starting rectangle. Optional snapping and object-to-object alignment guides remain future work. Delete object or canvas Delete/Backspace removes
the selection. Add Object offers Text, Equation and Figure.

### Fractional rulers and position

Top and left rulers show fractions of slide width and height, from 0 to 1.
The centered **Reference point** rectangle above X/Y has nine clickable points:
corners, edge midpoints and center. The highlighted point determines which part
of the object's frame the **X** and **Y** fields describe. Tooltips name each
point; keyboard Tab and Space can select it. Center is the initial choice.
Switching the reference changes only the readouts; it does not move/resize the
object, dirty the project or add an undo step. It stays selected across objects
and document switches in the same window; it is not saved as deck content.

X/Y are fractions of slide width/height. With Center selected, 0.5 / 0.5 centers
the object. With Top left, 0 / 0 places its corner at the slide's top left; with
Bottom right, 1 / 1 places its corner at the bottom right. The whole object must
stay on-slide. Center at 0 / 0 is invalid and shows “Cannot place object out of bounds”
immediately above X/Y, below the reference selector.

Enter commits typed values; leaving the field also commits. Steppers move by
0.01 of the relevant slide dimension immediately. Changing reference first
commits pending valid values using the old reference; an invalid draft blocks
the switch until corrected. Fields display five decimal places, while unchanged
coordinates retain full saved precision. Width/Height remain independent sizes
in slide units: size-only changes retain the top-left corner and update the
selected-point readout. Undo/Redo tracks geometry edits, not reference choices.

Select an object to see four solid projection lines for its left/right/top/bottom
edges and two dashed center projections. Vertical guides reach the top ruler;
horizontal guides reach the left ruler. They follow dragging, resizing and pane
size changes. Deselect to hide them; rulers remain. Guides use the saved object
frame, including padding in a figure frame. Fit box to image can remove padding.
Rulers have no fill or border, so the stage background shows through exactly.
Semibold labels and stronger ticks contrast with the app light/dark appearance. Rulers and guides do not intercept clicks, change
geometry or enable snapping.
They stay out of thumbnails and printed slide content; future exports must also
use only the slide content. Choosing a corner or edge midpoint as the position
anchor is documented future work.

### Positioning refinement acceptance

1. Check the up/down buttons sit beside Slides with compact matching heights.
   Reorder, undo/redo, then save/reopen: slide identity and assignments should stay.
2. Select Text, Equation and Figure in turn. Check six projections match the four
   frame edges and its center. Drag/resize, including proportional figure resize
   and Shift text/equation resize near slide bounds. Guides should track and
   cancel cleanly with Escape. Deselect: guides disappear, rulers remain.
3. Select the center reference point and type X = 0.5 and Y = 0.5; expect the object centered after Enter
   or focus loss. Test slow typing and immediate +/- steps of 0.01. Try center 0:
   expect the concise bounds error and unchanged document; correct to recover.
4. Change Width alone: its top-left stays fixed, height stays unchanged and the
   center readout updates. Change font/color only: no position drift. Undo/redo,
   navigate and save/reopen; positions and sizes should agree throughout.
5. Drag pane dividers and resize the window. Rulers and guides should stay aligned
   with the paper in light/dark modes. Thumbnails must show neither rulers nor
   selected-object guides. Spot-check accepted inline editing, macros, figures
   and shared template branding/roadmap.

Run `./target/debug/lectern` using the existing approved native launch workflow.
Expected success is all five exercises passing. Retain a failing disposable
project and terminal output for diagnosis. Do not begin Milestone 7 while testing.

## Object clipboard

Select an object and use Ctrl+X to cut, Ctrl+C to copy or Ctrl+V to paste.
The presentation menu also has Cut Object, Copy Object and Paste Object.
Cut removes the object only after the clipboard accepts it. Undo restores its
original position and reveal membership. Paste works on the current slide, another slide or
another open Lectern project. Copies retain content, dimensions and styling, get
fresh IDs, and move slightly so they are visible. Each paste is one undo step.
All current types are supported, including equation, diagram and linked-figure
metadata; equation macro definitions travel with text/equations, and conflicting
destination definitions reject the paste without changes; linked files are not imported or read by the clipboard. Cross-project
relative figure links become absolute references to their source project files.
Text inheriting a different source default font retains its appearance through
an explicit override in the destination. Oversized objects are rejected.

While editing canvas text or a native text field, Ctrl+X, Ctrl+C and Ctrl+V work on text.
Finish editing and select the object to copy the entire box. The private object
format is limited to 1 MiB and validated before changing the deck. Other apps
receive a plain-text fallback. Clipboard ownership across application exit is
subject to the desktop clipboard manager.

## Inspector organization and object order

The inspector has three main headings: **Defaults**, **Create**, and **Edit**.
Defaults holds Default font and will house future theme/template settings.
Create holds new slide/object actions. Edit holds all selected-object properties,
including position, size, text, colors, font overrides, arranging and deletion.

A bold, left-aligned selection card under Edit identifies the selected object
type. **Arrange** sits below the object properties, directly above the red
Delete object button.

Under Edit, **Arrange** offers Backward/Forward (one object) and To Back/To Front
(all the way). Buttons disable at the appropriate end. The selected object stays
selected; geometry and content stay unchanged. Each change is one undo step,
updates the thumbnail and survives save/reopen. New/pasted objects start in front.
Template decorations are separate from the editable object stack; no layer list
is needed. A completely covered object can be exposed by sending the covering
object backward.

## Inspector properties

Typed X, Y, width, height, font size and hex color commit on **Enter or focus loss**.
Numeric +/- steppers commit immediately, including repeated font-size steps.
There is no timer and no Apply button: pausing while typing 310 cannot commit 31.
The multiline Text field commits on focus loss; Enter inserts a newline there.
The B, I and Code buttons above the text field apply Markdown formatting to the
selection or insert markers at the caret. Ctrl+B/Ctrl+I also work.

The swatch beside the color code previews valid colors and opens a native basic
color picker. Choosing a color commits it. Codes use #RRGGBB. Invalid codes show
only “Invalid color code”; the last valid model color remains unchanged. Other
invalid properties likewise retain the validated deck and show an inline error.

## Direct text editing and Markdown

Double-click text to edit in place. The text keeps the exact family, size, weight,
color and spacing chosen for that box. Markdown markers appear only around the
formatted span containing the caret (or selection); other spans render normally
on the same line. There is no separate source/preview pane. Arrowing or clicking
out of a span hides its markers while retaining its formatting.

Typing edits Markdown source and updates validated Rust state. Ctrl+A includes
hidden markers; copy/paste uses plain Markdown. Click outside the text box within
Lectern or Done to finish; switching to another app keeps the session open.
Ctrl+Enter is optional. Escape/Cancel restores the pre-session text. A completed
session is one document undo step; Ctrl+Z/Ctrl+Y inside the active editor handles
local typing history. Document actions/navigation wait for the session to finish.
The editor preserves input composition until it ends, then updates the source.

### Fonts

The font button is directly under **Defaults**, without an extra frame or helper
text. Its tooltip explains font inheritance. It changes
all text boxes using the default. For a selected text box, uncheck Use default
font and choose a family to override it; recheck to inherit again. The picker
selects families, while font size and Markdown styles remain separate controls.
Changing the default preserves explicit box overrides and keeps the selected
object in the inspector. These settings survive
save/reopen and support undo/redo. Fonts must be installed on the current machine;
unavailable families fall back to sans-serif. New saves use schema 2 for this
metadata, and existing schema-1 projects open without being rewritten on load.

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
raw HTML stays literal. Inline math uses `$...$`; see Mathematics below.
Existing source is interpreted using this syntax without changing saved strings.

## History and projects

Undo: Ctrl+Z/header button. Redo: Ctrl+Shift+Z, Ctrl+Y/header button. History covers
object edits, slide creation and reordering; it survives Save and resets on
New/Open/restart. It retains up to 50 snapshots and a 16 MiB serialized budget
per direction (at least one snapshot). New edits clear redo. Rename is separate.
Undo/redo retains the workspace and caches; initial loading and New/Open can
still show Preparing slides. Brief rendering/preview pauses remain possible.

Named project folders, rename-on-save and conflict checking remain. First Save
and Save As now ask before overwriting a readable project with the same name;
Cancel is the default, and overwriting replaces presentation data while keeping
other folder contents. An external edit after confirmation blocks the save.
Unrelated folders and symlinks are refused; Rename still does not merge folders. Saving stores validated Rust data, never the live editor
or rendered HTML. Undoing back to the saved data clears the unsaved marker.

## Native diagnostic

After separate desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Expected: EDITOR CHECK PASSED and exit zero. The test uses native controls and
synthetic DOM events for deferred properties, reordering/numbering, live text,
formatting, history, geometry, internal resources and fresh-process validation.
It temporarily replaces the system clipboard with a known test object.
It creates a unique ignored `.cache/milestone3-check-*` fixture and captures only
Lectern to `.cache/screenshots/milestone3.png`. Retain failures; do not alter real
projects. Synthetic events do not establish physical input delivery.

## Original Milestone 3 acceptance exercises (passed)

1. Save a disposable project, then use Save As with the same name and parent.
   Confirm Cancel keeps it unchanged; repeat and Overwrite, then reopen and check
   the new text. Keep any extra test file in that folder and confirm it survives.
2. Enter `before **bold** after` and edit directly on the canvas. Move the caret
   into/out of bold: only that span should reveal its markers. Ctrl+B should let
   you type between markers; Ctrl+A then replacement must leave no stray markers.
   Test arrows, click placement, Enter, Backspace, paste, undo and Escape.
3. Make 15–24 slides. Check the overview has equal-size papers and scrolls to the
   last slide, rather than shrinking them. Resize the divider and repeat.
4. In normal GNOME dark mode, inspect sidebars against the darker center and their
   transition into the header. Also check light mode when convenient; the app's
   diagnostic can force its own mode without changing system settings.
5. Select a word in the inspector and use B, I and Code. The buttons should apply
   syntax, and the canvas should render it after leaving the multiline field.
6. Choose a presentation font, override one text box, then change the presentation
   font again. Inheriting boxes should change and the override should stay. Edit
   inline to check exact typography, undo/redo, then save/restart/reopen.

These exercises were accepted by the user. When reporting a future regression,
include the numbered step, observed behavior and any terminal warnings.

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
acceptance above supplies the physical-input evidence for the normal GNOME launch.

## Many-slide and appearance diagnostic

After separate desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_MANY=1 LECTERN_VERIFY_APPEARANCE=dark ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_MANY=1 LECTERN_VERIFY_APPEARANCE=light ./target/debug/lectern
```

Each run uses 24 generated test slides, checks thumbnail dimensions and scrolling,
and captures only Lectern to `.cache/screenshots/milestone3-many-dark.png` or
`milestone3-many-light.png`. Overrides apply only to that diagnostic app process;
no host settings change. Expected: MANY SLIDES CHECK PASSED and exit zero.
Pure source/token tests run with `node --test dev/tests/inline-editor.test.cjs`.


## Final polish acceptance exercises (passed)

1. Select a text box without entering text edit mode. Ctrl+C, then Ctrl+V twice:
   two independent boxes should appear with offsets. Undo/redo each paste, paste
   onto a different slide, then save/reopen and verify content and formatting.
   Repeat with an existing equation and diagram. Figure insertion is Milestone 5;
   existing linked-figure projects can already copy their object metadata.
2. Double-click a text box and copy/paste a word. Do the same in the inspector's
   text field: these should paste text, not create objects.
3. Select a text box and click font-size +/- several times quickly. Every step
   should update the canvas and thumbnail without leaving the field. Type 310
   slowly into Width: it should wait until Enter or leaving the field.
4. Keep a text box selected and choose another Default font. The inspector should
   keep that same box selected. Inheriting boxes should change; boxes with a font
   override should retain their chosen family. Undo/redo, then save/reopen.

Add Object offers Text, Equation and Figure. See [linked figures](LINKED_FIGURES.md)
for insertion, automatic refresh, placeholders and relinking.
Rounded code/task styling is documented below. Optional visual alignment
snapping remains future work.


## Optional closeout spot check

Overlap two text boxes. Select the front one and try Backward and To Front:
its stacking should change without movement or lost selection. With three or more
objects, Forward/Backward move one slot while To Front/To Back move to the end.
Undo/redo and save/reopen should preserve that order. Check Defaults/Create/Edit
separate presentation defaults, creation actions and selected-object editing.
The automated closeout check covers all four buttons, disabled limits, model/DOM
order, preserved selection, undo/redo and persistent object order.


## Mathematics (Milestone 4)

Use **Create → Add Object → Equation** for a display equation. Its selection card
reads Equation. Enter LaTeX **without dollar delimiters** in Equation · LaTeX
source, then leave the field to commit (Enter adds a newline). Caption commits on
Enter/focus loss. Background, font size, color and geometry use the same
controls/commit rules as text. KaTeX uses its own bundled mathematical fonts;
presentation text font overrides apply to text boxes.

In text use `A vector $\vect{x} \in \R^n$ has n entries.` Inline math renders
in both the stage and thumbnails. While editing in place, move the caret into
the equation to expose its source; move outside to typeset it. Markdown markers
still appear only for the active span. Code spans keep dollars literal. Use
`\$` for a literal dollar and balanced single-dollar spans on one line for math.
Unclosed delimiters and `$$...$$` stay literal; use Equation for display math.

Under **Defaults → Math macros…**, enter one definition per line:

```text
\R = \mathbb{R}
\vect = \mathbf{#1}
```

Apply macros updates every slide and thumbnail in one undo step. Blank lines
are ignored; macro names use a backslash followed by letters. Duplicate names
and missing `=` show a concise error without changing the presentation. Remove
a line to remove that definition. Cancel discards the dialog draft. Definitions
are presentation-wide, and travel with copied text/equations; conflicts reject
the entire object paste. Per-expression LaTeX definitions do not change other
objects or saved macros.

Invalid LaTeX displays a local red `Equation: …` message plus a brief stage
notice. Selection, correction, other objects, navigation and save remain usable.
The original source survives save/reopen and undo/redo. Fix the source or macro
to clear its error. KaTeX supports a subset of LaTeX, with bounded macro expansion
and trusted HTML/URL commands disabled. All scripts, styles and math fonts load
from embedded resources; no network renderer is used.

### Milestone 4 manual acceptance tests

After the separately approved desktop launch (close older app instances first):

```bash
./target/debug/lectern
```

1. Create a blank slide, define the two macros above, insert Equation and enter
   `\vect{x} \in \R^n`. Leave the source field: expect a bold vector and
   blackboard R. Try a caption, panel, size and color; Undo/Redo should restore
   each change. The selection card and Arrange/Delete ordering should remain.
2. Add Text with `**Space** $\R^n$ and $\vect{x}$; ` followed by a code span
   containing `$literal$`. Double-click and move into/out of each math span:
   source should appear only while active, other math should stay typeset. Type,
   copy/paste text, finish, undo/redo, and cancel a second editing session.
3. Change `\R` to `\mathbb{C}` in Math macros. Check equations, inline math
   and thumbnails across slides update. Undo/redo the single macro change. Try
   a missing `=` and duplicate name; correct it or Cancel without losing work.
4. Enter `\frac{` or `\unknown` into an equation and leave the field. Expect
   a useful local error; select/create/edit another object and switch slides.
   Save/reopen with the error, then correct it to `\frac{1}{2}`. Also try a
   recursive `\loop = \loop` macro: errors should be bounded and recoverable.
5. Copy/paste the custom-macro equation onto another slide and into another
   Lectern project. Expect preserved source/style and imported macros. A
   conflicting destination macro must reject the whole paste. Undo/redo a paste.
6. Save the valid macro deck, close Lectern, disconnect networking, reopen the
   saved project folder in a fresh Lectern process. Both dedicated and inline
   math and thumbnails must render. Reconnect afterward. This is the explicit
   offline acceptance test; native diagnostics do not disconnect the host.
7. Spot-check accepted text font inheritance/overrides, active Markdown spans,
   typed numeric Enter/focus-loss commits and immediate +/- steps, slide order,
   stacking and Shift-resize at the bounds.

The expanded native editor diagnostic also exercises math controls, local error
recovery, inline active spans, macro changes, clipboard/history and save/reopen.
It writes ignored `.cache/milestone4-check-*` and `milestone4-invalid-*` fixtures
and an app-only `.cache/screenshots/milestone4.png`; it replaces the clipboard
with diagnostic objects. These synthetic input checks supplement manual testing.
Headless JavaScript checks:

```bash
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
```

Expected: passing tests. Retain any failure output and fixture for diagnosis;
do not install tools or change sandbox settings to work around failures.


### Accepted math follow-up

The equation panel toggle is now called Background; its color follows the theme.
Left/Right arrows enter inline math from either side and reveal its dollar
markers and LaTeX source. Other inactive expressions remain typeset. Spot-check
arrow entry, typing, Shift-selection and undo while editing a text box.


### Deck-specific macros and GNOME panes

Custom definitions are saved in each deck and prefilled when its Math macros
dialog opens. KaTeX provides standard commands such as `\R` even with no custom
definitions; use a unique name such as `\myNumberSet` to test custom scope.
Object clipboard transfer includes only required math definitions/aliases,
not the source deck's unrelated macros.

Both sidebars now use Libadwaita sidebar colors in active/backdrop light and dark
styles. Each pane has its own header, so the sidebar surfaces extend to the top
window edge. New/Open live in the left header, Undo/Redo/title in the center,
and Save/menu/window controls at the right. Dividers remain draggable.
Figure canvas resizing keeps image proportions automatically; numeric inspector
Width/Height remain independent. Fit box to image repairs a padded frame.

The sidebar header shows Lectern in bold. Each draggable divider has one visible
border, matching the continuous sidebar/header surface.


## Templates and roadmap (Milestone 6)

Defaults now also offers Template & branding and Sections. Create offers Slide
section for the current slide. See [templates and roadmap](TEMPLATES.md) for
shared branding, section editing and the six manual acceptance exercises.


## Alignment and slide-management acceptance

Select Text or Equation and use **Edit → Alignment → Left / Center / Right**.
Text aligns within its box. Equations and captions align together inside their
existing background/padding; math size and geometry stay unchanged. New/legacy
equations default to centered. While editing text in place, use Left/Center/Right
beside Done/Cancel; the alignment is saved with the text session, and Escape
restores both text and alignment. Document Undo after finishing restores the
whole session. Alignment applies to the entire object, including all paragraphs.

1. Check rulers in light/dark app appearance: backgrounds should blend with the
   stage surround and labels/ticks remain readable. Change appearance while open.
2. Make six slides with distinct content and section assignments. Drag the first
   to the end, then back above the second. Check insertion feedback, selection,
   footers/roadmap, undo/redo, and scrolling near the list edges with a long deck.
   Cancel a drag and ensure nothing changes. Drop from another app: no reorder.
3. Right-click an unselected thumbnail, duplicate it and verify the duplicate's
   content/figures/math/fonts/section match, with updated numbering. Edit the
   duplicate: the original should retain its content. Delete either slide, undo/
   redo, save/reopen. Delete a noncurrent slide: current content should remain
   selected. With one slide left, Delete slide should be disabled.
4. Try all three alignments on a multiline text box through the inspector and
   during in-place editing. Finish, undo/redo, then edit and Cancel. Active Markdown
   markers, inline math arrow entry and font overrides should work as before.
5. Align a dedicated equation and caption Left/Center/Right, including Background,
   invalid LaTeX/correction, clipboard and undo/redo. Save/reopen both text and
   math choices offline. Check templates, rulers, resizing and bounds still work.

Run `./target/debug/lectern` using the approved native launch workflow. All five
exercises should pass. Retain fixtures and terminal output if one fails; do not
install tools or start Milestone 7 while diagnosing.

The approved native editor diagnostic can run its assertion groups independently:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_SLIDES=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_MATH=1 ./target/debug/lectern
```

These exercise native slide menu/drop callbacks and appearance, the visual editor,
and math/alignment respectively. Expect SLIDE CHECK PASSED, EDITOR CHECK PASSED,
and MATH CHECK PASSED for the corresponding groups and exit zero. They use
app-only captures and generated fixtures, and may replace clipboard contents.
Synthetic callbacks supplement physical drag/menu/input testing. Retain failures
and fixture paths; do not install tools or broaden desktop integration to recover.


## Video objects

Add Object now also offers Video / animated GIF. See [linked video objects](VIDEO.md)
for supported formats, explicit preview, playback settings and manual acceptance.


## Keyboard and sidebar refinements

With an object selected and focus outside an edit field, plain arrow keys move
it one slide unit, stopping at slide bounds. Each changed keypress supports
undo/redo. With nothing selected, arrows navigate slides. Page Up/Down continue
slide navigation. In-place text/math caret movement and native field arrow keys
keep their editing behavior. During video preview, editing remains disabled.

Thumbnail rows show the slide number and picture, without a separate title below.
Saved slide title metadata and slide content remain intact. Defaults starts the
right panel; the redundant Inspector heading is removed. Numeric wheel increments
are enabled only while a field has focus (click it or focus it with Tab); otherwise
wheel events continue to scroll the panel. +/- buttons still update immediately.

1. Select each object type and press all four arrows. Check one-unit movement,
   unchanged slide, bounds, selection, undo/redo and save/reopen. Deselect: arrows
   switch slides; Page Up/Down work with or without a selection.
2. Edit text/inline math and native inspector fields: arrows should move the caret
   or adjust the focused numeric field. Preview a video: arrows must not move it.
3. Scroll the inspector across inactive numeric fields: values and object geometry
   must stay unchanged. Click a numeric field, then wheel over it: it should adjust
   and commit immediately. Click elsewhere and repeat: the panel should scroll.
   Check both a mouse wheel and smooth trackpad if available, plus +/- and typing.
4. Check thumbnail captions and Inspector heading are absent. Slide numbers,
   thumbnail dragging/menus, Defaults/Create/Edit and Arrange/Delete remain usable.

Launch `./target/debug/lectern` with the existing approved native workflow. Expected:
all four exercises pass. Retain terminal output and a failing disposable project
if needed. Do not install tools or broaden integration to recover.

The approved editor diagnostic has a focused check for these refinements:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_INPUT=1 ./target/debug/lectern
```

Expected: INPUT CHECK PASSED, EDITOR CHECK PASSED and exit zero. It checks native
and canvas arrows, history, deselected navigation, numeric focus/controller phases
and sidebar chrome, with an app-only capture. Physical wheel/trackpad scrolling
still needs the manual exercise above.

Inspector Escape/blank-area focus release accompanies Milestone 7. See
[export and focus acceptance](EXPORT.md) for behavior and manual tests.


## Accepted export and final editor polish

Milestone 7 passed all seven manual checks. The new focus-scroll fix and visual
polish await testing. Escape or a blank inspector click leaves field focus without
scrolling to its top, commits typed values and retains object selection. Scrolling
across inactive numeric fields should still scroll the panel without changing values.

Existing backtick code uses a softer background, thin border, rounded corners and
modest padding. Rounded task boxes are drawn consistently rather than relying on
platform checkbox glyph shapes. They remain noninteractive: change [ ] / [x] in
Markdown to edit their state. In-place editing shows those markers on the active
line and styled boxes on inactive lines. This styling does not add fenced-code
syntax or interactive task toggles. The source, history and saved format stay intact.
The shared CSS/markup applies to the canvas, thumbnails, offline HTML and PDF.

Manual acceptance (close older instances, run ./target/debug/lectern):

1. Select text and scroll down to font/color/Arrange. Click a field, type a valid
   value and press Escape. Expect its commit, no field focus, retained selection
   and unchanged scroll. Repeat with a blank inspector gap/label click. Check
   inactive wheel scrolling, +/- steppers, Undo/Redo and correcting invalid drafts.
2. Add text with `a < b`, a wrapped code span, - [ ] Pending and - [x] Complete
   on separate lines. Check rounded chips and distinct empty/checked boxes,
   alignment with surrounding text, resizing and appearance in light/dark chrome.
3. Edit the text in place. Move between task lines/code and plain text: active
   markers/caret mapping should work; other lines stay styled. Type/edit prefixes,
   copy/paste text, undo/redo, finish and cancel; save/reopen without source drift.
4. Check thumbnails and export HTML/PDF. The rounded styling and math/branding
   should agree, with no checkboxes becoming browser inputs or changing when clicked.

The approved native diagnostics include:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_INPUT=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_POLISH=1 ./target/debug/lectern
```

Expected: INPUT/POLISH CHECK PASSED and EDITOR CHECK PASSED, exit zero. They use
synthetic callbacks, app-only captures and disposable exports. Physical wheel,
keyboard and PDF/browser viewing remain manual acceptance steps.

## Palette/template import

Defaults includes Color palette and Template & branding. Import version-1 JSON,
select a design and Apply as one undo step; Cancel discards the complete draft.
The color field accepts fixed #rrggbb overrides or explicit role:ink/role:accent
bindings. New objects inherit roles; old colors stay concrete. Templates change
shared layout and future object defaults while preserving existing geometry and
fonts. See [customization](CUSTOMIZATION.md) for the contract, conflict policy
and six manual importer acceptance exercises. Milestone 8 awaits user approval.

## Personal designs, theme text styles and Help

Defaults → Theme includes Lectern Light/Dark and remembered imports. Text objects
offer Theme text style: Custom/Title/Heading/Body/Caption. Named styles supply
color/font/size, with explicit per-property overrides and Reset style overrides;
geometry is unchanged. Help in the presentation menu (F1) supplies the offline
guide, saveable authoring kit and editable demo. See [customization](CUSTOMIZATION.md)
for persistence semantics and the six follow-up acceptance exercises.

## Presenter notes and presentation mode

The presentation menu offers Presenter notes (Ctrl+Shift+N), and the header
Present button/F5 opens display setup. Shift+F5 defaults to the current slide.
Notes update as you type in a resizable panel below the slide. They are never
canvas objects or export content. Escape ends the entire presentation from
either view, including during media playback. See [presenter mode](PRESENTER.md)
for screen selection, timing, privacy, cleanup and eight acceptance exercises.


## Source details and final UI checks

Linked figures, videos and HTML show **Linked**, **Loading…** or **Source
unavailable**. **Source details** reveals the file path(s) and full diagnostics
without expanding the main inspector. HTML lists both HTML and Preview sources.
Select/copy paths there; Relink and Fit remain in the main panel. No file manager
opens. Loop/Muted controls retain explanatory tooltips; longer usage guidance is
in Help. Equation source is simply labelled **LaTeX**. The header Presenter notes
button uses normal button styling. Central header and stage surround use the same
GNOME view color; sidebar surfaces remain GNOME sidebar colors.

Before packaging, manually check:

1. Select each reference point on the centered mini rectangle. The object stays
   still and clean until X/Y are edited. Try top-left 0/0 and bottom-right 1/1,
   invalid center 0, pending-field switch/correction, keyboard selection, sizes,
   gestures, Undo/Redo and New/Open. All object types should use the same rule.
2. Read the LaTeX label; open notes with the clearly styled header button.
3. Inspect the central header/surround in light/dark and active/inactive windows.
   Their blank backgrounds should match exactly. Check dividers and scroll/focus.
4. Link/move/restore/relink a figure/video/HTML pair: concise status in the panel,
   full path/error only in Source details; no lost controls or unwanted selection.
5. Open About and check the selected podium icon. Installed icon/desktop/portal
   behavior remains part of future packaging acceptance.

Native generated-data/app-only check (no file manager or hardware access):

```bash
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FINAL_POLISH=1 ./target/debug/lectern
```

Expected: FINAL POLISH CHECK PASSED, exit zero. It checks nine-point no-op/history,
position/bounds/correction, retained reference on document switch, source details,
source error recovery and actual pixel equality for the two central backgrounds
in light and dark captures. Failure: retain .cache/final-polish*.log and report
the failed step; use existing offline build tools without permission changes.

Inspector grouping: Defaults has default font, Theme and Template & branding.
Create has Add Slide, Add Object, Math macros and Sections. Edit begins
with Assign Section, followed by the object selection card and its fields.

## Version 1.1 development polish

The nine-point reference diagram expands with the inspector, with its outline
and buttons aligned at any panel width. Points remain keyboard focusable;
reference choice remains window-only state. Paper fitting reserves room for the
left ruler, balancing clear space on both sides without changing coordinates.
Save now has an adjacent Save As arrow. Foreground colors offer named theme
roles, fixed custom colors and explicit text-style color inheritance.
Media actions appear at the upper edge only on hover or keyboard focus, including
audience/HTML presentations; PDF hides them. Drag ghosting remains unreproduced
and unresolved, without a speculative rendering change.
See [1.1 acceptance](ACCEPTANCE_1_1.md) for checks, native commands and recovery.


## Version 1.2 rich-text checkpoint

Create → Add Object → Rich text is the single text/math creation path. The native
formatting toolbar above the inspector replaces the floating buttons below the
object. It includes Math (inline/display), alignment, Finish and Cancel.
[The rich-text guide](RICH_TEXT.md) covers syntax, independent code font,
background, keyboard exit and targeted acceptance checks. Save now uses a raised
split-button surface while retaining its Save As dropdown and shortcuts.


## Version 1.3 canvas checkpoint

The bounded pasteboard extends one slide beyond each edge. Canvas controls offer
reference-aware drag snapping, enabled by default; Alt bypasses snapping.
The Edit object dropdown selects off-slide objects; adjust X/Y to reposition them. These replace earlier all-on-slide placement restrictions. Inspector X/Y
remain fractional coordinates of the chosen reference; size edits remain
independent. Output is clipped to the paper. See [checks and recovery](CANVAS.md).


The 1.3 ruler follow-up centers the 0/1 endpoint labels on their ticks and moves
left-ruler numbers clear of the graduation lines. Text bounds are checked in
the native app at normal/narrow widths and with the pasteboard visible.


## Version 1.4: reveal steps and fonts

Edit → Assign reveal order uses the Sections-style ↑/↓/− row controls. Choose an
object to add a step, or add objects to an existing step to reveal them together.
Video objects offer Reveal or Reveal and play in the object's frame. Playback
stops on the next advance; backward/jump entry never starts it. HTML still needs
explicit Interact. Apply is one history step; Cancel discards the whole draft.
Assign reveal order is disabled without objects; Assign section is disabled
without sections. Hover either for an explanation. Stacking stays independent.

Forward reveals a complete step, then changes slides. Backward reverses steps,
then enters the previous slide complete. First/current/Home/End start at 0.
The private console reports steps and keeps notes private. Its next preview,
thumbnails and PDF remain final-state stills; PDF has one page per slide. Native
Escape ends the entire session. See [reveal behavior and checks](APPEARANCES.md).

Defaults groups Text font and Monospace font. Under Edit, both object pickers are
together under one Use default fonts toggle. On inherits text defaults (including
named theme text styles) and the presentation's monospace default; off enables
independent text/code overrides. Font changes are undoable and persist. Copying
between presentations preserves the source's appearance. No fonts are installed.
Theme, Template, Math macros and Sections buttons have no ellipses. The selected
object-type indicator is flat. The two pasteboard/recovery buttons and automatic
zoom-out are removed; use the object dropdown and X/Y for off-slide objects.
