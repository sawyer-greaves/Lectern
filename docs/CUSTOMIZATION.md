# Palette and template authoring kit

These are **design starters for a future importer**, not files the current app
can import. Lectern currently supports its built-in palette and Blank/Academic
layouts. Do not put these JSON files in deck.json or change theme_id/template.id
to their IDs: the current validator deliberately rejects unsupported IDs.

Copy these files into your own design folder and edit the copies:

- [palette.starter.json](../examples/customization/palette.starter.json)
- [template.starter.json](../examples/customization/template.starter.json)

They use ordinary JSON with a deliberately marked authoring-draft format. The
contract below is a proposal to make designs precise enough for an AI or human
to implement later. It is not a shipped import schema, plugin API, CSS file or
PowerPoint theme format. Future implementation may need a migration.

## Keep three things separate

| Part | Owns | Does not own |
|---|---|---|
| Palette (theme) | Named colors and contrast relationships | Position, dimensions, fonts, text or logos |
| Template | Positions, default sizes and shared component layout; color-role references | Literal palette colors or independent copies of slide content |
| Presentation content | Text/LaTeX, chosen media, current branding values, sections and assignments, object overrides | Repeated copies of shared headers, logo or roadmap |

Presentation font family remains the existing deck default with per-object
overrides. The template starter specifies proposed font **sizes** alongside
object sizes; the palette has no typography settings. A future importer must
explicitly map these defaults without replacing saved object overrides. Current
text/equation colors are saved as concrete values, not palette-role bindings; the
future importer needs an explicit migration/default policy. It must not assume
that a matching hex value means the author intended a theme-bound color.

## Palette starter

Change id/name/description and colors. IDs should be lowercase letters, digits
and hyphens. Keep the format, draft_version, kind and color role names unchanged.
Use six-digit sRGB hex colors, such as #234e60; no gradients, CSS expressions,
URLs, font paths or code. All twelve roles must exist:

| Roles | Purpose |
|---|---|
| paper / ink / muted | Slide paper, primary and secondary text |
| accent / divider | Highlights, graphs, shared marks and separators |
| surface / surface_border | Equation and other inset panels |
| code_surface / code_border | Code chips/background edges |
| task_border / task_fill / task_mark | Empty box outline, checked fill and checkmark |

Check ink and muted against paper, task_mark against task_fill, and text against
both surface and code_surface. Aim for at least 4.5:1 text contrast (3:1 for large
text) as an authoring quality target ([W3C contrast guidance](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)); check marks and boundaries must remain clear.
A dark slide palette is separate from the desktop app's light/dark appearance.
Changing slide colors must not recolor the native sidebars or editing guides.
Never encode meaning using color alone: retain active roadmap emphasis/labels.

## Template starter

All rect values use fractions of the whole slide: x/y is the **top-left corner**,
then width/height. A rect must satisfy x >= 0, y >= 0, width > 0, height > 0,
x + width <= 1 and y + height <= 1. This differs from the current inspector's
center position: center X = x + width/2, center Y = y + height/2.

Example: x=0.05, y=0.20, width=0.90, height=0.65 leaves a 5% horizontal margin.
On the reference 1280×720 slide it means (64,144,1152,468) slide units. Font sizes
are slide units at that reference size, not fractional coordinates or screen pixels
at the current zoom. Keep 16:9 / 1280×720 for now; custom slide sizes are future work.

- content_area reserves usable space, independent of actual saved object boxes.
- shared_components defines derived header/footer/roadmap rectangles and sizes.
- *_binding values are fixed semantic names, not executable expressions. They
  read current deck branding, ordered sections or derived current slide numbers.
  Keep them unchanged; do not bake in institution names, section lists or counts.
- *_color_role values refer to palette.colors keys. A template must remain usable
  with a different compatible palette; do not put hex colors in it.
- new_object_defaults describes proposed initial sizes for objects created later.
  A future importer must specify placement within content_area, proportional media
  fitting and handling of oversized defaults. It must not reposition/resize existing
  objects just because the template changes.
- Shared branding remains one derived component, not a logo/text object copied
  onto every slide. Roadmap labels/order/current state come from the presentation.
- Logo bytes/media links belong to the deck, never the palette. Keep logos local,
  self-contained and compatible with current static-figure formats.

The example approximates Academic's layout; it is not a byte-for-byte serialization
of its current CSS. Future implementation must handle long institution names,
empty/unassigned sections, many sections, portrait logos, Blank layout, bounds,
font overrides and export parity. It must reject unsupported fields rather than
execute arbitrary JSON strings, HTML, CSS, JavaScript or remote resources.

## Copy-paste prompts for an AI

### Design a palette

> I am designing a Lectern color palette. Read the attached palette starter and
> this authoring guide. Keep the draft metadata and all color role names. Change
> only id/name/description and the six-digit hex colors. My desired appearance is:
> [describe colors, mood, university branding, light/dark paper, accessibility].
> Keep colors separate from layout and typography. Return one complete valid JSON
> file, a short explanation of the role choices and a contrast comparison for
> ink/muted on paper and task_mark on task_fill. Do not claim it can be imported
> by the current app. Do not add scripts, URLs or assets.

### Design a template

> I am designing a Lectern layout, not a color palette. Read the template starter,
> a compatible palette and this guide. My desired layout is: [describe header,
> logo size/placement, footer, roadmap and default object sizes]. Keep 16:9 and the
> reference 1280×720. Use fractional top-left rects and reference-unit font sizes.
> Keep the semantic bindings and refer to named palette roles instead of literal
> colors. Preserve theme/template/content separation, derived branding/numbering,
> on-slide bounds, existing object overrides and equivalent editor/HTML/PDF output.
> Return one complete draft JSON file, a diagram or plain-language layout sketch,
> the content safe area and a checklist of bounds/overlap/long-label cases. Do not
> invent an import command or change deck.json; importer implementation is deferred.

### Hand the design to a coding AI later

> These files are authoring drafts, not current Lectern import files. Read AGENTS.md,
> SPEC.md and docs/CUSTOMIZATION.md first. Propose and obtain the needed scope
> authorization before implementing an importer. Explain validation, versioning,
> persistence, undo/redo, resource/font handling, built-in compatibility, and how
> template defaults avoid altering saved object geometry. Keep Rust authoritative
> and rendered HTML derived. Reuse the shared renderer for editor and both exports.
> Do not install packages, broaden permissions, run imported code or start packaging
> as an implicit part of this work.

## Validate a design without installing anything

From the repo, check starter JSON syntax with the standard Python library:

```bash
python3 -m json.tool examples/customization/palette.starter.json
python3 -m json.tool examples/customization/template.starter.json
```

Expected: parsed/formatted JSON and exit zero. This checks JSON syntax only; it
does not validate or import a Lectern design. Also check all rect bounds, positive
sizes, palette-role references, no literal colors in the template, no geometry
in the palette, and no scripts/URLs. Retain your originals and AI request alongside
iterations; use version control or backups before editing.
