# Visual design authoring (1.6)

Open **Defaults → Theme** or **Template**. Select a design and use **Edit** to
base a custom revision on it, or **New** for a fresh theme or blank template.
Built-in definitions stay available. Give the draft a name, edit, then **Save**
to return to the selector. **Apply** uses the revision in this presentation
and remembers it in your personal library. Applying is one document undo step.
Canceling either editor or the parent discards draft work and draft imports.

Selectors show friendly names, with small numeric suffixes for duplicate names.
Each edit gets a fresh internal ID. Existing decks retain their embedded version;
a library edit never silently changes another presentation. This also permits
keeping several variations of a bundled theme/layout. Select a previous revision
to edit it again. JSON import and **Export** use the same validated design format.
Exporting bundled designs produces an editable custom definition. No external
source file is modified. Project Save and portable ZIP include embedded designs.

**Delete from library** is an immediate, separately confirmed library action. It
preserves designs embedded in open/saved presentations and does not enter their
undo history. Cancel in the parent does not reverse a confirmed library deletion.
Applying an embedded design again remembers it again. Bundled designs cannot be
deleted. A concurrently changed library definition is retained with an error;
reopen the selector before retrying. Unselected deleted personal entries disappear
from the choices; an embedded entry remains usable in its presentation.

## Theme editor

Edit the twelve named color swatches, with fixed six-digit hex values. Each
Title, Heading, Body and Caption style has a font, size and named color role.
**Use presentation default font** stores explicit font inheritance; disabling it
chooses a family. Fonts must already be available locally. The representative
slide uses the current template, branding and theme defaults, with sample rich
text, code, tasks and mathematics. All named swatches remain in the left panel. Fixed
object overrides stay fixed when you apply the theme; geometry stays unchanged.

## Template editor

The canvas uses the current presentation theme. Choose an item in **Component
library** and toggle **Include this component**. The seven optional components
are Logo, Institution, Department, Roadmap, Section indicator, Slide number and
Divider. Each can appear once. Leaving every component out is valid. There is
no custom component or scripting system.

Click/drag a component to select and move it. Drag its lower-right handle to
resize it. X/Y/Width/Height provide precise fractional coordinates (0 to 1).
Select a component to see its applicable position, dimensions, justification,
vertical alignment, font size and color controls. Foreground and optional
**Background surface** colors accept explicit named roles or fixed hex. Logo font
controls are hidden; clicking blank canvas space clears component selection.
The logo preserves its image aspect;
roadmap, branding, section and slide numbers remain derived from the deck.
The logo comes from the presentation's applied branding settings; a missing source is shown
as unavailable. Sample institution/department/sections fill otherwise empty
preview fields without changing the real presentation.

The dashed outline identifies the content area. Edit its bounds and initial
text/equation dimensions, font sizes/roles and media maximum dimensions in the
collapsed **Layout and new-object defaults** section. These defaults apply to
newly created objects. Applying
a template never moves or resizes existing authored objects. Keep decorations
clear of your content; overlapping components are allowed. Invalid colors,
names, bounds and defaults disable Save and explain the problem.

Numeric fields respond to the mouse wheel only while focused. Otherwise scrolling
passes through to the form. Click blank space to clear numeric focus.

## JSON and limits

Theme version 2 remains the twelve-color/four-text-style contract. Visual
layout version 2 adds `placements`, an array of up to seven typed components:
`logo`, `institution`, `department`, `roadmap`, `section`, `slide_number`, `divider`.
Each has `kind`, `rect`, `font_size`, `color_role` (named role or fixed hex),
`align`, `vertical_align`, optional `background` (explicit role paint or fixed
hex), and retained `font_weight`/`letter_spacing`. Empty placements is valid.
`academic_edge` retains the Academic source decoration while components are in use.
The existing fixed layout bindings, reference size and new-object defaults are
retained. The editor converts a version-1 layout to independent placements when
making a copy. JSON export is importable without the personal library. No 1.x
migration guarantee is made.

All existing limits still apply: 64 KiB design JSON, 32 themes and 32 templates
per project/library, bounded local regular files, known fields/roles, finite
on-slide rectangles, 4–512 font sizes and defaults fitting the content area.
No HTML/CSS/JS, arbitrary bindings, font files, downloads or execution are added.
Copies of grouped templates use the actual rendered geometry and retain typography,
alignment and classic roadmap borders/active backgrounds. Draft handles and
content outlines are never exported.

## Testing before acceptance

Use disposable decks and existing local assets. Expected results:

1. Create a theme, change swatches/fonts/inheritance, Save/Apply. Reopen it,
   edit a new revision, Cancel each level, then Apply. Check text overrides,
   exact Undo/Redo, thumbnails and Save/reopen. Repeat from a bundled default.
2. Create a template and include all seven components. Drag/resize each at
   different window sizes; verify pointer alignment and numeric placement.
   Change font/roles/content area/new-object sizes. Compare preview with the
   applied deck, including your real logo, long branding and section names.
3. Remove every component and Apply: all decorations disappear, existing
   objects remain in place. Add new text/equation/media: only new objects use
   template defaults. Undo/Redo restores exact layout choices.
4. Export/import each custom JSON, restart and select it in New. Delete a
   library entry: saved/open projects still display it; a new project no longer
   offers it. Apply the embedded copy to remember it again. Built-ins remain.
5. Save/reopen a portable project and export HTML/PDF. Compare fonts, colors,
   component placement and derived slide numbers/roadmap. Private notes and
   draft handles must be absent. Repeat in native light/dark appearance.

The opt-in native diagnostic uses only `.cache` fixtures and the existing
isolated diagnostic library:

```bash
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 \
  LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_6=1 ./target/debug/lectern
```

Repeat with `dark`. Expect `1.6 DESIGN CHECK PASSED` and exit zero. It drives
native callbacks and restricted app-only wheel/click input, checking source-copy
geometry and roadmap styling, contextual surfaces, colors, Cancel, history,
remembering, reopen and HTML/PDF output; real chooser/pointer/manual acceptance
remains separate. See NOTES.md for observed results. No install or publication
is part of 1.6 development acceptance.
