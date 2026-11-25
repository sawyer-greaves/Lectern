# Themes, text styles and templates

Use **Defaults → Theme** or **Template** to select, create, edit, import or export
a design, then **Apply**. See the [visual design editor](DESIGN_EDITOR.md). Built-ins are **Lectern Light**, **Lectern Dark**, **Blank** and
**Lectern** (the default template). These slide colors are independent of the native app's appearance.

The presentation menu's **Help → Help & authoring guide…** (F1) contains the
bundled offline [guide](HELP.md). **Save authoring kit…** saves that guide and
both complete starters into a new folder, without overwriting previous kits.
You can edit copies or send all three to an AI. **Help → Open demo presentation**
opens an editable fifteen-slide tour after protecting any unsaved work.

## Import and persistence

Apply remembers imported/selected custom designs in the **personal library**,
so they are available in new presentations after restarting the development app
as well as the eventual packaged app. Packaging is not needed for persistence.
The library is `$XDG_DATA_HOME/lectern/designs.json` (normally
`~/.local/share/lectern/designs.json`). A future sandbox uses its private app-data
location; moving an existing library into it remains packaging acceptance work.

Save also embeds the definitions selected/imported by that project in deck.json.
Projects do not depend on the personal library or the original import files.
Opening another person's project retains its definitions. To remember one from
an older project in your personal library, select it and Apply once. Unselected
library designs are not copied into every project. Cancel discards draft imports.
Undo/Redo changes the project selection/definitions, not the personal library.

Identical IDs/definitions reuse an entry. Differing definitions with the same ID
are refused with a new-ID remedy. A project/library conflict retains the project's
saved appearance and warns; neither definition is silently replaced. Give the
revised imported file a new ID to keep both. Selectors show friendly names, with small numeric suffixes for duplicates.

The library uses bounded validated JSON, an advisory lock and atomic replacement.
Concurrent app writers merge under that lock. Invalid/corrupt/future-version or
linked library files are not overwritten. Read/write/conflict errors prevent
custom settings Apply, retaining the current deck. Correct the issue and retry;
keep the error/file if diagnosis is needed. Built-in selection needs no library
write. Personal-library deletion is separately confirmed and preserves embedded deck
definitions. Native editors update a custom design when its name is unchanged. Renaming or
editing a bundled default creates a custom copy. Reviewed updates use guarded
atomic replacement; other presentations retain their embedded definitions.

## Theme defaults and object overrides

| Part | Owns |
|---|---|
| Theme | Twelve colors; Title, Heading, Body and Caption font/color/size defaults |
| Template | Shared layout, content area, initial new-object sizes and typography |
| Presentation | Content, branding, sections, default font and explicit overrides |

Select a text object and use **Theme text style**. Bound color/font/size follow
the selected theme; manual changes override only the changed properties.
**Reset style overrides** reconnects all three. **Custom** detaches the named
style using its current values. Bold, italic, alignment, spacing and object
geometry stay independent. Choosing a style can require manual box resizing;
the app never silently moves/resizes existing content to fit typography.

A theme style's `font_family: null` inherits the presentation default. A named
family overrides that default while bound. Explicit object font overrides are
retained when switching themes. Fonts must already be installed; themes do not
load font files or download anything. Existing objects have no named text-style
binding until selected explicitly. The bundled sample and demo are authored
with explicit roles/styles so switching Light/Dark demonstrates inheritance.

Color `#rrggbb` is always fixed; `role:ink` / `role:accent` follows palette roles.
Matching hex values never imply inheritance. The foreground picker offers all
twelve named roles and a custom swatch.
Choosing Theme · Ink / Accent / another role stores an explicit binding; Custom
freezes the resolved color. A native swatch choice makes a fixed override.
Text style · inherited identifies a preset's inherited color; choosing a role
sets only its color override, even when that role already supplies the visible
color. Use text style color restores just color inheritance without resetting
font/size overrides. Equation foreground uses the same role/custom choices;
its Background toggle retains the accepted theme behavior. Existing schema-1/2/3 objects retain stored colors/fonts/sizes. Equation
Background follows its saved role and the selected surface_border; its visibility
is separate. Named text styles apply to Text objects, not equations/media.

Same-project clipboard keeps bindings. Cross-project paste freezes resolved
text font/size/color and equation panel colors; shared code/task/border decoration
uses the destination theme. Template selection changes shared components and
future object defaults, while keeping existing content boxes and font overrides.

## Authoring contract

- [Theme starter](../examples/customization/palette.starter.json):
  `format: "lectern-design"`, `version: 2`, `kind: "palette"`. The name palette is
  retained for compatibility; `text_styles` contains exactly title, heading, body,
  caption. Each has font_family (null or validated family), font_size (4–512),
  color_role (one of the twelve supported roles).
- [Template starter](../examples/customization/template.starter.json): same
  format, `version: 1`, `kind: "template"` for the starter; visual editor revisions use
  version 2 with typed component placements. Fixed semantic bindings, fractional
  top-left geometry, 16:9 / 1280×720 reference and bounded defaults remain intact.
- Version-1 color-only palettes remain supported and use Lectern's standard named
  text defaults. Version-1 themes cannot contain text_styles; use version 2.
  Old `lectern-authoring-draft` metadata is not an import contract.
- Files: regular local JSON, no final symlinks, at most 64 KiB. ID: 1–64 lowercase
  ASCII letters/digits/hyphens. Reserved: blank, academic, lectern-default,
  lectern-dark. Name: nonempty ≤128 UTF-8 bytes; description ≤2048; no controls.
- Exactly twelve hex roles: paper, ink, muted, accent, divider, surface,
  surface_border, code_surface, code_border, task_border, task_fill, task_mark.
  Extra/missing fields, bad versions/roles/fonts/bounds/bindings are rejected.
- At most 32 themes/palettes and 32 templates per project/library, 4 MiB per
  personal library. A presentation's existing overall 8 MiB deck limit applies.
- No imported HTML, CSS, JS, expressions, URLs, asset/font paths or remote
  resources execute. Native chrome/guides/errors retain their UI colors.
- Rectangles must be finite on-slide fractions, minimum .01 size; all object
  defaults must fit content_area. Logo axes are ≥.001 and fit header height and
  half its width. Media uses contain/preserve_aspect. Font sizes: 4–512 slide units.
  Bounds do not guarantee legibility: test contrast, long labels and overlap.

The [bundled guide](HELP.md) contains complete user instructions and AI prompts.
Try [Copper & Ink](../examples/customization/copper-ink.palette.json) and
[Seminar - Top Roadmap](../examples/customization/seminar-top-roadmap.template.json)
as version-1 compatibility examples. The template's roadmap is beneath its header.

## Follow-up manual acceptance

Close older instances, then launch `./target/debug/lectern` with the approved native
workflow. Use disposable projects and retained media sources.

1. Import and Apply a theme and template. Cancel another import. Quit without
   saving that scratch project, restart, and create New: applied designs should
   still be offered, canceled ones absent. Save/reopen a project with designs;
   move the original JSON files: appearance/defaults remain. Open a previously
   saved custom project and Apply its design to remember it in the new library.
2. Switch Lectern Light/Dark on a new text/equation deck and demo. Check readable
   text, code/task boxes, backgrounds, branding, roadmap and thumbnails. Existing
   fixed overrides remain fixed. Undo/Redo, Save As/rename and offline reopen.
3. Import a version-2 theme with visibly different Title/Heading/Body/Caption
   fonts, sizes and roles. Select each style on text: only typography changes.
   Manually override one property, switch themes, and verify it stays overridden
   while the other two follow. Reset overrides, then detach with Custom. Test
   presentation default-font changes, named fonts, fonts unavailable on export,
   inline Markdown/math editing, clipboard within/across projects and history.
4. Open Help through the menu and F1. Read/scroll the guide. Save the authoring
   kit twice in a disposable parent: separate folders contain the exact guide
   and importable starters. Cancel the chooser. Test an unwritable destination;
   expect a useful error and preserved previous files.
5. Open the demo while another presentation has unsaved changes: Cancel retains
   it; Discard or Save permits the demo. Explore all fifteen slides; edit styles,
   tasks and unique macros, drag/resize figures, preview GIF and muted videos,
   reorder slides/sections and undo. Save/restart/reopen; demo sources must remain
   available without the source repository. Help can open a fresh original demo.
6. Export a styled deck and demo as HTML/PDF, move outputs and inspect offline.
   Compare fonts/colors/math/media, component bounds and page count with stage.
   Retest accepted focus-scroll/wheel, caret/arrows, clipboard, thumbnail menus,
   resizing, linked-source replacement/relink and undo/redo as needed.

Expected: all six pass. Report the step, error and retained fixture if not.
Base importer is accepted; these follow-ups await testing. Packaging remains on
hold pending explicit instruction after their completion. No installation or
permission expansion is an automatic troubleshooting step.

Approved diagnostic extension (uses app-only captures, test clipboard and muted
media through existing native editor/template/export paths; no new integration):

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HELP=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HELP=1 LECTERN_VERIFY_HELP_REOPEN=1 ./target/debug/lectern
```

Expect HELP CHECK PASSED and exit zero. It uses `.cache/verification-design-library`
and `.cache/help-check-*`, never the real personal library. It checks synthetic
native callbacks, not physical chooser input, sound or network disconnection.


### Additional built-in designs

The selector also includes Adwaita Light, Adwaita Dark, University Red Light,
University Red Dark, Midnight Plum, Warm Sand, Adwaita Clean Layout and
Lectern · Top roadmap. Lectern is the default template, with Date and Presentation
Title, a bottom roadmap and no separate section indicator; Blank remains available.
Logos default to the app icon when no presentation logo is chosen. The JSON definitions live in `assets/designs/`; the
University Red palette names/IDs and descriptions were generalized from the
user's Utah Crimson files. Color, typography and geometry values are preserved.
Selecting these designs embeds their validated definitions in the presentation,
just like an import, so offline reopening and exports do not depend on the
installed catalog. Existing project/personal definitions win matching IDs;
their definitions are preserved instead of silently replaced by the bundled catalog.


## 1.2 rich text typography and background

New rich text uses the existing named text style/prose-font behavior. Its separate
**Code font** picker offers monospace families and applies to inline and fenced
code in that object. It does not change prose or KaTeX fonts. **Background** adds
the theme surface and border around the unified object, including its equations.
These properties persist, copy and undo with the object. See [rich text](RICH_TEXT.md).
