# Importing color palettes and templates

Under **Defaults → Color palette…** or **Template & branding…**, choose **Import
palette…** / **Import template…**, select a local JSON file, then **Apply**.
The chooser validates into a draft; Apply saves the definition and selection
inside this presentation as one undo step. Cancel discards the entire draft,
including newly imported definitions. Previously imported designs appear in
that presentation's selector. This is not a global design library.

Copy and edit these importable version-1 starters:

- [palette.starter.json](../examples/customization/palette.starter.json)
- [template.starter.json](../examples/customization/template.starter.json)

Two ready-made examples to try:

- [Copper & Ink palette](../examples/customization/copper-ink.palette.json):
  warm paper, navy text and copper accents.
- [Seminar - Top Roadmap template](../examples/customization/seminar-top-roadmap.template.json):
  roadmap beneath the shared header, 7% side margins and larger new-object defaults.

Try them on a new presentation: import each through its matching Defaults dialog
and Apply. Add sections and assign the slide to see the roadmap; add new text or
an equation to see the defaults. Existing objects keep their geometry and fixed
hex colors. These examples also work independently with other palettes/templates.

Imported files are snapshots, not live links. You can move the original after
Apply and Save; offline reopening does not read it. To revise a saved design,
give the revised file a new ID and import it. An identical definition with the
same ID reuses the existing entry; a different definition with that ID is
rejected with instructions to change the ID. Built-in IDs are reserved. Names
may repeat; selectors show both name and ID to distinguish them. Definitions are retained when you
switch away; undoing their initial import removes them. No design deletion or
graphical theme/template editor is provided in this pass.

## Keep three things separate

| Part | Owns | Does not own |
|---|---|---|
| Palette (theme) | Twelve named colors | Geometry, fonts, text, media or logos |
| Template | Shared component layout, content area, new-object defaults and color-role references | Literal colors, actual section lists or branding content |
| Presentation | Font defaults, object content/overrides, branding values, logo links, sections/assignments | Repeated editable copies of derived branding |

Switching templates does not move, resize, restyle or reflow existing slide
objects. Shared header/footer/roadmap update immediately. The new template's
object defaults apply only to subsequently inserted text/equations/media;
duplicate and paste retain the source object's size/style. Presentation font
family and individual font overrides are independent of both selectors.

## Explicit colors and inheritance

Object text/equation `style.color` accepts either a six-digit hex value, such as
`#223a3c`, or `role:ink` (any of the twelve roles). A hex value is always a fixed
override, even when it equals the current palette color. A role is resolved
against the currently selected palette. Existing schema-1/2 projects retain
all their concrete colors; the migration never guesses author intent.

Newly inserted text/equations follow `role:ink` under built-in layouts; imported
templates choose their new objects' role. In the inspector color field, enter
`role:accent` or `role:ink` to opt an existing object into inheritance. Enter
`#rrggbb` or choose a color with the swatch to make a fixed override. The swatch
shows the resolved saved color. Typed changes commit on Enter/focus loss as
before. Invalid paints are refused; the concise legacy invalid-color message
remains. Palette selection never changes font or object geometry.

Equation Background follows a separately saved background role (`surface` for
legacy/built-in defaults), plus the selected palette's `surface_border`. Imported
templates can choose the background role for new equations. The existing toggle
still controls visibility. Cross-presentation object paste freezes resolved text
and equation panel colors as hex overrides so they retain appearance in another
palette; same-presentation paste retains role bindings. Shared code/task styling
and panel borders follow the destination palette, consistent with other shared
slide decoration. Clipboard carries a validated source palette snapshot, not a
source file dependency. Copying slide content does not import template layouts.

## Version 1 contract

Both starters use `format: "lectern-design"`, `version: 1`, and `kind: "palette"`
or `"template"`. These replace the old `lectern-authoring-draft` / `draft_version`
metadata; draft files must be updated before importing. The template equation
default now explicitly includes `color_role`; the starter's logo height was
rounded down to fit its header. Other draft concepts now have enforced semantics.
Keep every field shown in the starters. Unknown or missing fields, unsupported
versions and wrong kinds are rejected. No HTML, CSS, JavaScript, expressions,
remote resources, fonts or file paths are interpreted from imported designs.
Names/descriptions are plain display metadata and never stage markup.

Files must be regular local files (no final symlinks), at most **64 KiB**. IDs use
1–64 lowercase ASCII letters, digits or hyphens; `blank`, `academic` and
`lectern-default` are reserved. Names are nonempty, at most 128 UTF-8 bytes;
descriptions at most 2048 bytes; neither permits control characters. At most
32 palettes and 32 templates are embedded per presentation; IDs are unique
across both lists. A failed read, validation, conflict or Apply leaves the deck
and history unchanged. Correct the file/new ID and retry, or Cancel.

## Palette roles

Every role must occur exactly once, with a six-digit sRGB hex color. No extra
roles, shorthand hex, alpha, named CSS colors, gradients or expressions.

| Roles | Use |
|---|---|
| paper / ink / muted | Slide background, primary and secondary text |
| accent / divider | Highlights, graph curves and shared separators |
| surface / surface_border | Equation panels and their edges |
| code_surface / code_border | Code backgrounds and edges |
| task_border / task_fill / task_mark | Task outline, checked fill and mark |

A slide palette is independent of desktop light/dark appearance. Native panes,
rulers, selection outlines, errors and media preview controls retain their UI
colors. The built-in palette/layout retains its established decoration details;
custom palettes replace those decorative colors through the roles above.

Check text on paper, surface and code_surface, and task_mark on task_fill.
Contrast is an authoring responsibility, not an import rejection threshold.
Aim for at least 4.5:1 normal text / 3:1 large text contrast ([W3C guidance](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)).
Retain labels and active roadmap weight so color is not the only distinction.

## Template coordinates and semantics

Version 1 uses only 16:9, reference size 1280×720, `fractional-top-left`.
Rectangles are fractions of the entire slide, with x/y at top left. Finite
width/height must be at least 0.01, and the entire rectangle must fit within
[0,1]. Inspector center X is x + width/2; center Y is y + height/2.
Font sizes are 4–512 reference slide units, independent of the presentation font.

`content_area` is a placement area for future objects, not a clipping region or
constraint on saved content. New text/equations start at its top-left, using their
fractional width/height and saved default font size/role. Media is contain-fitted,
centered inside a box at the area's top-left using max_width/max_height; aspect
ratio is preserved. Every default size must fit inside content_area. New equation
Background starts off, consistent with existing insertion behavior. Enabling it
uses that equation's saved background role. Built-in insertion geometry remains
unchanged. Custom slide dimensions remain future work; fractional geometry also
resolves against existing supported 16:9 deck dimensions.

Header/footer/roadmap each have a visibility flag, fractional rect and font size.
The header has a logo size in slide fractions: positive, at least 0.001 per axis,
no larger than its rectangle's height and half its width. Logo proportions are
contained in that box. Color-role fields must name an existing supported role.
The fixed semantic binding strings in the starter are allowlisted identifiers,
not expressions. Header reads current institution/section/logo; footer reads
department and derived slide index/count; roadmap reads ordered sections and
current assignment. Blank hides decorations while retaining branding/sections.

Long labels are ellipsized and clipped to the component area. No section list
hides the roadmap; an unassigned slide has no highlighted step. Current roadmap
state also uses bold weight. Component rectangles may overlap each other or
objects deliberately; import checks bounds, not visual quality. Test narrow
headers, portrait logos and practical section counts. Objects render above
shared decorations. There is no selectable per-slide header/footer/logo object.

## AI authoring prompts

Palette:

> Read the attached Lectern version-1 palette starter and CUSTOMIZATION.md. Keep
> format/version/kind and all twelve roles. Change only id/name/description and
> six-digit hex colors. Desired appearance: [describe]. Keep fonts and layout
> separate. Return one valid JSON file, a short role explanation and contrast
> comparisons for ink/muted on paper and task_mark on task_fill. No code or URLs.

Template:

> Read the attached Lectern version-1 template starter and CUSTOMIZATION.md.
> Desired layout: [describe header/logo/footer/roadmap and new-object sizes]. Keep
> fixed metadata, 16:9/1280×720 and all semantic bindings. Use fractional top-left
> rects, valid roles and reference-unit font sizes. Fit defaults inside content_area.
> Return one valid importable JSON file and a concise bounds/long-label checklist.
> Preserve presentation fonts, existing geometry and derived branding. No CSS,
> HTML, scripts, expressions, assets, paths or literal colors.

Check syntax with `python3 -m json.tool examples/customization/palette.starter.json`
and the equivalent template command. Syntax alone is not contract validation;
use the native importer to validate fully. Keep originals and backups.

## Manual acceptance before Milestone 8

Close older instances; launch `./target/debug/lectern` with the approved native
workflow. Use disposable projects and copies of both starters.

1. Import each starter through its native Defaults dialog. Cancel first: no
   changes. Import again and Apply: selectors retain it, shared decorations and
   thumbnails update. Switch built-ins/custom designs, undo/redo each Apply.
   Existing objects, selection, fonts and their overrides must stay intact.
2. Change a copied palette to distinct colors and a new ID. Existing hex colors
   stay fixed; new text/equations and an old box explicitly set to role:ink follow
   it. Test role:accent, hex override, swatch override, invalid values and undo.
   Check code/tasks, Background and light/dark native chrome.
3. Change template content area/default sizes/component rects with a new ID.
   Existing objects stay put. New text/equations/media use its defaults and remain
   on-slide; tall/wide media contain-fit. Check shared logo, long names, sections,
   unassigned slides, reordering, duplicate/delete and derived numbering.
4. Import malformed JSON, a future version, extra CSS/URL fields, bad colors,
   unknown roles/bindings, out-of-bounds/default sizes and a >64 KiB file. Expect
   useful errors and no partial changes. Identical reimport reuses the entry;
   conflicting same ID is refused. Cancel the chooser and the settings draft.
5. Copy/paste text/equations within this deck and into a deck with another palette.
   Same-deck roles stay inherited; cross-deck text/panel colors stay visually
   fixed. Check history, stacking, thumbnail drag/menu, arrows/caret, inline math,
   unique deck macro, font overrides, inspector commits/scroll/wheel and resizing.
6. Save, move the original imported JSON files, close and reopen the project in a
   fresh process offline. Designs/selections and new-object defaults survive.
   Test Save As/rename and an old schema-2 project. Export HTML and PDF, move the
   outputs outside the project, and compare colors/components/fonts/math/media
   against the editor. Check no extra PDF page or editor UI. Retain failures.

Expected: all six exercises pass. Report results and explicitly approve moving
to Milestone 8 when ready. Automated success is not that approval. No packaging
work, installation or new integration is part of importer testing.

Approved native template/export diagnostic extension:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_CUSTOMIZATION=1 ./target/debug/lectern
```

Uses disposable `.cache/importer-*` projects, app-only capture and HTML/PDF files;
expects IMPORTER CHECK PASSED, TEMPLATES CHECK PASSED and exit zero. It exercises
native settings callbacks after parsing local starters, not physical chooser
interaction or host network disconnection. Keep fixture paths/logs on failure.
