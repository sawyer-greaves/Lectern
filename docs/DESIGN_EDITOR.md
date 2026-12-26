# Visual design authoring (1.6)

Open **Defaults → Theme** or **Template**. Select a design and choose **Edit**, or
**New** to start from the selected design (select Blank for an empty template). **Save** returns to the selector;
**Apply** uses/remembers the changes as one document undo step. Cancel either
level to discard drafts. Friendly names are shown, with short numeric suffixes
only for duplicates. **Delete** shares the action row, uses destructive styling,
and is disabled for bundled designs.

Editing a custom theme/template preserves its name. Leave it unchanged to update
that design; rename it to make a separate copy. Editing a bundled design always
makes a custom copy. Other presentations retain their embedded definitions.
The personal library checks the definition you reviewed before replacing it;
a conflicting edit retains the saved version and reports an error. Reopen or
rename your edit to keep both. Ordinary imports still reject conflicting IDs.
JSON export/import and project/ZIP embedding preserve validated definitions.

**Delete** is an immediate, separately confirmed library action. It preserves
open/saved presentations and does not enter document history. Parent Cancel does
not reverse a confirmed deletion. Applying an embedded copy remembers it again.
Undo/Redo affects the presentation; it does not roll back the personal library.

## Editor layout and colors

The preview is on the left and the contrasting inspector is on the right,
matching the main editor without thumbnails. Drag the divider to resize them. The inspector surface continues through its
header, with a neutral raised **Save** on the header's left.
The preview uses the same horizontal ruler/paper spacing as the main stage;
it still fits the complete slide when vertical space is limited.

Theme controls expose twelve named swatches and Title/Heading/Body/Caption font,
size and color-role defaults. **Use presentation default font** stores explicit
inheritance. Preview uses the current template, branding and representative rich
text/code/tasks/math. Fixed object overrides and geometry stay fixed on Apply.

Native color choosers retain GTK's normal width and have only a little more
height so the custom color editor fits without scrolling. There is no extra
header swatch. Cancel preserves the previous value. No display setting or
permission change is involved.

Numeric fields respond to the wheel only while focused. Otherwise the form
scrolls. Click blank body/header space to clear field focus.

## Template components

Choose a component in the library. Choose **Add component** to place it. To remove it, select it and click the red
**Delete component** button or press Delete with the preview focused. Undo restores
it. Adding it again in the same draft also restores its position and styling.

The nine fixed kinds
are Logo, Institution, Department, Roadmap, Section indicator, Slide number,
Divider, Presentation title and Date. Each is optional and appears at most once;
all-off is valid. Presentation title uses the deck's name. **Presentation date**
in the parent branding settings supplies Date as fixed text, not a live clock.
Empty branding/date fields get representative preview text only.

Properties follow the selection: position/dimensions, applicable justification,
vertical alignment, font size, foreground and optional **Background surface**.
Colors can be named roles or fixed hex. Inapplicable fields are hidden. Click a
component to select it, drag to move, or use its lower-right resize handle.
Blank canvas clears selection. Shared components stay derived; template edits
never silently move/resize existing authored slide objects.

The graphical rectangle-and-nine-points **Position reference** control is shared
with the main inspector. It chooses which point X/Y describe and snapping aligns.
Changing it does not move the component. **Snap to objects and slide** defaults
on. Dragging snaps the chosen point to paper edges/center or other component
edges/centers within six screen pixels; hold Alt to bypass. Numeric edits and
resizes stay exact. Selection/snap guides share the stage rendering surface and
replace complete frames to avoid retained native overlay trails.

The removed Layout and new-object defaults form is no longer shown. Existing
validated content/default settings remain in the model. Derived source copies
retain actual typography/geometry and classic roadmap borders/active backgrounds.
Overlaps are allowed: arrange components to suit the slide content. An unavailable
logo remains a reported missing source. Preview aids never appear in exports.

## Data and limits

Theme version 2 uses twelve roles/four text styles. Template version 2 supports
up to nine typed placements: `logo`, `institution`, `department`, `roadmap`,
`section`, `slide_number`, `divider`, `title`, `date`. A placement has geometry,
font size/weight/tracking, foreground, alignment and optional background paint.
Legacy grouped templates are measured through the trusted offline renderer when
copied. Empty placements is valid. All 1.x compatibility remains optional.

Existing limits apply: 64 KiB JSON, 32 themes/templates each per project/library,
known fields/roles, finite on-slide rectangles, 4–512 font sizes, bounded branding
(including a 512-byte date), and defaults fitting content area. No arbitrary
components, code, URLs, expressions, downloaded fonts or new dependencies.

## Testing before acceptance

Use disposable decks and local sources. Check:

1. Edit custom themes/templates with an unchanged name: one picker entry updates.
   Rename another edit or start from a bundled default: a new entry appears.
   Test Cancel at both levels, exact Undo/Redo, restart, Save/reopen and stale
   conflicting definitions without losing saved data.
2. Resize the right inspector in light/dark and smaller/larger windows. Scroll
   over unfocused numeric fields, focus one and wheel, then click blank space.
   Color choosers should stay compact, with the full custom editor visible
   without scrolling and no added header swatch. Cancel a color choice.
3. Copy Lectern and Adwaita: compare branding alignment/fonts/roadmap. Select,
   drag and resize components repeatedly; inspect for trails. Try snapping to
   paper and other components, different references, on/off and Alt bypass.
4. Add/remove all nine components, including derived title and a fixed date.
   All-off stays valid; applying preserves authored objects. Test surfaces,
   colors and alignment, project/ZIP portability and HTML/PDF exports, with no
   private notes or preview handles in output.

The approved diagnostic uses generated/muted fixtures and fresh isolated .cache
libraries, never the user's personal library:

```bash
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 \
  LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_6=1 ./target/debug/lectern
```

Repeat dark. Expect `1.6 DESIGN CHECK PASSED` and exit zero. It exercises native
callbacks, copy fidelity, history, persistence and
exports. Physical wheel/blank-click input is opt-in with LECTERN_VERIFY_INPUT=1;
the default checks controller setup and focus-clearing callbacks. Actual
hardware/recipient/manual picker acceptance remains separate;
see NOTES.md for observed results. No install/publication is part of this pass.

Template & branding also provides a **presentation-specific background image**.
Choose/relink a local PNG, JPEG, SVG or single-page PDF, or Remove background.
It fills every slide (including Blank), cropping to fit, beneath objects and
components. Apply is undoable. It belongs to the presentation; reusable theme
and template files do not contain it. Linked images use existing asset rules;
use project copies or a portable ZIP to carry originals. HTML/PDF embed them.

Click a template component to focus the preview, then use unmodified arrow keys
to move it one slide unit per press. Nudging bypasses snapping and stops at the
slide edge. Arrow keys in text/numeric fields keep their normal editing behavior.

## Local Undo and Redo (1.7)

Both editors have Undo/Redo header icons and Ctrl+Z/Ctrl+Shift+Z (also Ctrl+Y).
History stays inside the open draft, independent of document/library history.
Typing in one field coalesces briefly; one complete drag is one step. Undo/Redo
restores controls and the live preview. A new edit clears Redo. Component
selection, reference point, snapping preference and pane width remain viewport
choices. Cancel discards the draft and its history; Save still returns to the
parent selector and Apply remains one document change. Snapping guides are solid,
retaining their existing contrasting colors and widths.
Field-focus changes flush pending edits before a new field or drag begins, so
quick actions remain separate Undo steps.

## Bundled starting designs (1.7 refinements)

New empty decks use **Lectern**, with the app-icon logo, institution, fixed Date,
bottom roadmap, department, Presentation title and slide number. It omits the
separate section indicator. **Lectern · Top roadmap** puts the roadmap above the
header and retains Date/Title. **Blank** and **Adwaita Clean Layout** remain
available. Custom presentation logos override the default icon. Dates remain
fixed presentation text entered through Template & branding. Editing a bundled
design makes a custom copy. Midnight Plum and Warm Sand add two complete palettes.

The generated app-only check uses `LECTERN_VERIFY_RENDER=1
LECTERN_VERIFY_BUNDLES=1 LECTERN_VERIFY_APPEARANCE=light` with the existing native
launch setup; repeat with `dark`. Expect `BUNDLES CHECK PASSED`, exit0 and no
preview warnings. It writes disposable projects/captures under `.cache`, checks
all15 demo slides and thumbnails, then exports HTML/PDF/ZIP and inspects native
error styling. Build offline first with `bash dev/cargo.sh build --locked`.
Keep a failed log, fix/rebuild, and rerun; installation is not a recovery step.

Theme/template popup choices group bundled designs above custom definitions with
one divider when custom choices exist. Saved project versions still win matching
IDs; an edited saved variation is treated as custom. The divider does not add a
choice or affect which design Apply/Edit/Export/Delete targets.

For the focused final1.7 navigation/chooser check, add
`LECTERN_VERIFY_1_7_POLISH=1` to that generated native command. It checks thumbnail
visibility/focus at two sizes, canvas arrows, popup separators, grouped IDs,
Apply/Undo and bundled Delete protection using disposable custom designs.
