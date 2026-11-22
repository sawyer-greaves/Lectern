# Templates and roadmap (Milestone 6)

Under **Defaults → Template & branding…**, choose Blank, Academic or a presentation-local imported template. Academic
adds one shared institution name, department, logo and roadmap to every slide.
Blank hides these decorations while retaining the settings and sections. Apply
is one undo step; Cancel discards the draft. Template switching does not move or
resize existing objects. Leave room above and below content for the decorations;
objects can cover them. Branding is not a selectable/copyable slide object.

Choose / relink logo accepts the same bounded local PNG/JPEG/SVG/single-page PDF
sources as figures. Remove logo returns to Lectern's small default mark. A source
that disappears shows “Logo unavailable”; reopen branding settings and choose a
replacement, or restore the source. Changes to a linked logo refresh all slides
and thumbnails. Logo proportions fit a fixed shared header area. Links retain the
same Save As, rename, offline and external-file rules as figures. Blank templates
retain their logo link for switching back. Invalid choices report an error and
retain the previous logo. No files are copied into a project automatically.

**Defaults → Sections…** adds and renames sections. Up/down moves their order;
minus removes a section and clears its slide assignments when applied. Undo
restores both the section and assignments. **Create → Slide section…** assigns
the current slide, including No section. New slides start unassigned. Assignment
does not reorder slides. Reordering slides does not alter section assignments.

Academic roadmaps derive their order and labels from the section list and their
highlight from the current slide's assignment. Earlier sections have a completed
line, the current section has a bold green highlight, and later sections have a
neutral line. Unassigned slides show all sections neutral. Empty section lists
hide the roadmap. Long labels, institution names and departments are visually
ellipsized; saved text is retained. Very large section lists may be cramped;
use concise labels and a practical number of sections for legibility.

The selected palette supplies shared slide colors; presentation settings supply
the default font family. Templates supply shared layout and new-object default
sizes. Slide elements remain independent content. Validated custom definitions
use schema 4 (schema-1/2/3 projects migrate in memory). No rendered HTML or logo
pixels are persisted. Frozen HTML/PDF
export is documented in [export](EXPORT.md), using the same derived decorations.

## Manual acceptance tests

Run the built app with `./target/debug/lectern` using the approved native launch
workflow. Use a disposable presentation; keep any failure output for diagnosis.

1. Add three slides. Choose Academic, enter institution and department, and
   choose a portrait PNG or SVG logo. Apply: every slide and thumbnail should
   show the same branding. Change the logo once: all should update. Undo/redo.
2. Open settings again: saved values should be prefilled. Change them and Cancel:
   nothing should change. Choose Blank, then Academic: objects stay in place,
   and branding returns. Check defaults font remains directly under Defaults,
   and selected-object card, Arrange/Delete and GNOME panes retain their layout.
3. Add Introduction, Methods and Results; assign one to each slide. Check the
   matching roadmap highlight while navigating. Reorder Results before Methods:
   every roadmap should reorder with its assigned section still highlighted.
   Rename a section, then remove it: assigned slides become unassigned. Undo
   restores assignments and order. No section should show no active highlight.
4. Overwrite the linked logo source with another image: branding and thumbnails
   should refresh without moving objects. Move the source aside: expect a logo
   placeholder. Restore it or choose/relink another logo. Try a corrupt image
   and multipage PDF: expect useful errors and retained previous settings.
5. Save and close. Reopen offline in a fresh process: template, logo, names,
   ordered sections, assignments, text, math and figures should remain. Try Save
   As with a logo in assets/: it should still follow the original source.
6. Spot-check in-place Markdown active markers, arrow entry into inline math,
   unique deck macro definitions, font overrides, typed properties/steppers,
   Shift text/equation resize at bounds, proportional figure resize/Fit box,
   object clipboard, stacking, undo/redo, slide order and pane dragging.

Expected success is all six exercises passing. If a check fails, record its step,
observed result and terminal warnings; retain the disposable fixture and sources.
Do not install tools, broaden integrations or begin packaging to diagnose it.

## Custom palettes and templates

See [customization import and authoring](CUSTOMIZATION.md) for native selection,
versioned JSON, explicit theme/style inheritance, new-object defaults, conflict
handling and the six importer acceptance checks. Both starter files are now
importable; their former authoring-draft metadata is no longer accepted.
