# Lectern roadmap

Updated 2026-11-25. Current source version: **1.7.0 development**; see NOTES.md for release/install results. The user accepted 1.6 and invoked 1.7 citations.
1.5.0 is published; installed 1.3.0 is preserved. No 1.7 installation or publication is requested.
See [canvas development and checks](CANVAS.md). R02 drag ghosting remains
unreproduced. Later releases remain planning only. SPEC.md is authoritative;
the roadmap itself does not authorize additional work or release publication.

## Accepted development scope: 1.1 — Everyday editing polish

  Make the released editor more comfortable and dependable before changing its
text model. These seven items form a focused release with visible benefits and
mostly independent changes. Start with the drag-rendering investigation; if the
intermittent issue remains unreproduced, record that and avoid speculative fixes.

| ID | Work | Intended result |
| --- | --- | --- |
| R02 | Fix dragging visual tearing / bounding-box ghosting | Moving an object leaves no stale selection edges behind. Preserve smooth movement, geometry, cancellation and exact undo. |
| R19 | Resize the reference-point selector with the inspector | The representative rectangle responds to available panel width, remains centered and keeps all nine points accessible. Changing reference still never moves an object. |
| R20 | Reduce excess space to the right of the main slide | Balance the visible stage/ruler spacing against the left thumbnail-panel side. Check narrow/wide windows and pane resizing without shifting slide coordinates. |
| R11 | Move video and HTML interaction controls away from the figure center | Put Preview/Interact in a consistent, discoverable edge or adjacent control area that does not cover the figure's important content. Preserve selection, explicit activation and presentation/export behavior. |
| R15 | Give Save an optional dropdown containing Save As | Keep ordinary Save as the primary click; expose Save As through its dropdown and remove the duplicate Save As menu entry. Preserve keyboard shortcuts, unsaved-work prompts and portal handling. |
| R08 | Add named theme colors to the color picker | Offer named theme roles alongside custom colors, using existing explicit role/override behavior. Never infer a role from a matching hex value; clarify inherited versus fixed color in the UI. |
| R18 | Add screenshots to the README | Capture the actual finished app using a disposable, representative deck. Show editing and useful features without personal data; use repository images that render on GitHub. |

Suggested order: reproduce/investigate R02, adjust responsive layout R19/R20,
update controls R11/R15, add R08, then take R18 screenshots of the finished UI.
No new document model is planned for 1.1. If a change proves to require a larger
schema/editor redesign, rescope it explicitly rather than extending the release.

Proposed completion checks: installed Flatpak pointer/keyboard editing and
save/Save As/reopen through real pickers; theme inheritance/history; light/dark
layout at multiple panel/window sizes; media preview and isolation; app-only
captures. Preserve notes privacy and the accepted HTML/PDF pipeline. State what
was actually reproduced or tested; user acceptance precedes release completion.

## Accepted development scope: 1.2 — Unified rich text and equations

Treat these nine requests as one coordinated editor milestone. The current
saved model has separate Text and Math objects; unifying them affects source,
styles, selection/caret mapping, clipboard, history and every render target.
Building separate temporary editors first would duplicate that work.

| ID | Work | Intended result |
| --- | --- | --- |
| R13 | Combine equation and text into one improved text object | One user-facing rich text object supports prose, code and mathematics, including the same optional background/panel styling currently available for equations. |
| R01 | Edit equations directly on the slide | Edit equation source in place within the new object, keeping offline KaTeX, deck macros and useful error recovery. |
| R14 | Support multi-line equations in rich text objects | Support authored multi-line mathematics and alignment within the supported KaTeX feature set; preserve intentional line breaks and layout in exports. |
| R10 | Add a math formatting button beside Bold and Code | Provide a discoverable math action in the shared text-formatting controls, with defined selection and caret behavior. |
| R12 | Support multi-line code blocks | Preserve line breaks, whitespace and code styling in editing, thumbnails and HTML/PDF. No code execution is implied. |
| R09 | Add a monospace font picker for code blocks | Choose code typography independently of prose fonts; define inheritance/override scope before implementation and preserve offline export font handling. |
| R21 | Allow nested bullets | Support multiple list levels consistently in source, direct editing, copy/paste and exports. |
| R22 | Allow Tab while editing text on the slide | Insert tabs/indentation as appropriate for prose, code and lists. Define Tab/Shift+Tab behavior and an accessible way to leave the editor without a keyboard trap. |
| R23 | Remove the buttons below a text object | Remove the floating Left/Center/Right, Done and Exit buttons after their alignment and finish/cancel functions have clear native controls/keyboard equivalents. Coordinate the replacement with the math-formatting button. |

Suggested internal stages: design the structured source/style representation and
compatibility rules; implement the common read-only renderer; add in-place editing
and formatting; then complete code/list/Tab handling and remove the old floating
controls. Split into reviewable changes without shipping two competing new text
models. Scope can be split into smaller releases after the design is reviewed.

The user explicitly waived backward compatibility on 2026-11-23: old presentation
migration is not a 1.2 requirement. This is active development, not intended for
production use. New saves use versioned validation; retain original project files.
The first checkpoint uses one rich-text source with prose, inline/display math,
fenced code and nested lists, plus per-object background and code typography.
Check caret entry, active syntax, undo/cancel, clipboard, restart and common
editor/thumbnail/HTML/PDF rendering. User acceptance is still required.

## Accepted scope: 1.3 — Canvas placement and alignment

| ID | Work | Intended result |
| --- | --- | --- |
| R16 | Allow objects outside the slide | Support negative/partially off-slide coordinates and a way to select/recover fully off-slide objects. Keep dimensions and coordinate ranges bounded. |
| R03 | Optional snapping using other objects and the selected reference point | Align against other objects and useful slide guides using the active reference point; provide visible feedback, on/off control and a temporary bypass. |

Implement and validate off-slide placement/recovery first, then snapping on the
same coordinate system. Changing the reference or enabling snapping must not move
existing objects. Keep inspector values, drag/resize, proportional sizing,
clipboard, persistence and history consistent. Thumbnails and exports show only
the slide area; editor pasteboard/guides remain editor-only. This requires a
reviewed geometry/schema policy, now defined in SPEC section 50 and the
[canvas guide](CANVAS.md). Compatibility with older presentations is optional.

## Accepted development: 1.4 — Ordered whole-object appearances

| ID | Work | Intended result |
| --- | --- | --- |
| R17 | Very basic animation support | Add a small, predictable presentation-animation feature set. |

The user narrowed R17 on 2026-11-23: **only whole objects appearing in a chosen
order on a slide**. No fades, motion, transitions, timed effects or timeline.
Backward compatibility is unnecessary. The next-chat implementation prompt is
[HANDOFF_1_4.md](HANDOFF_1_4.md); its scope is now invoked for native development.
The handoff is now invoked; see [implementation and acceptance](APPEARANCES.md).
Use transient reveal playback in native/HTML, validated saved order and a static
final state for PDF/thumbnails. Preserve notes privacy and explicit media actions.

## Published: 1.5 — Portable projects and assets

| ID | Work | Intended result |
| --- | --- | --- |
| R05 | Unlink an asset into a project-owned copy | Explicitly copy the validated asset into the project and stop following the external original. Preserve the original file, object identity and geometry. |
| R04 | Export a ZIP with packaged assets | Share a portable archive whose required media does not depend on original paths or document-portal grants. |

The user invoked 1.5 on 2026-11-24 and clarified that ZIP contains an editable
Lectern project with its assets. Existing standalone HTML export continues to
include assets through its current button. See [portable project behavior and
checks](PORTABLE_PROJECTS.md) and SPEC 55 for ownership, unsaved projects,
missing sources, shared IDs, Save As/history and archive limits. All 1.x
compatibility is optional. Implementation/refinements were accepted and v1.5.0
published under SPEC 58; installed 1.3.0 remains unchanged. The later development authorizations follow below. No new dependencies, downloads or sandbox permissions.

## Accepted implementation: 1.6 — Visual design authoring

| ID | Work | Intended result |
| --- | --- | --- |
| R07 | GUI theme/palette editor and maker | Author named colors and text defaults using the validated theme model and explicit inheritance. |
| R06 | GUI template editor and maker | Author reusable layouts, default object sizes and derived branding components visually. |

User preferences recorded and invoked 2026-11-24:

- Custom themes and templates need import, export, edit, create and delete controls. Bundled themes and templates should have an edit option, where the user can base their custom theme or template off an included default.
- Prefer a visual template canvas with a library of built-in components: logo,
  department, institution, roadmap, section indicator, slide number and a divider. Every
  component is optional, including an all-off template. Sensible additional
  built-ins can be chosen when work starts, but ask for approval before implementing additional compoenents outside the current spec; no custom component system is needed.
- The template editor/preview reflects the currently selected theme.
- The theme editor/preview should show a representative slide from the current template with each type of text/color.
- No backward compatibility is required for any 1.x version. Finalize library
  deletion versus embedded deck definitions without changing originals silently.

Build the theme editor first: it can reuse the named-color picker and is a
smaller authoring surface. Follow with layout/branding previews for templates.
Retain JSON import/export and portable embedded definitions. Themes, templates
and presentation content remain separate; applying a template must not silently
move/resize existing objects. Shared logos, numbering and roadmaps stay derived.

## Current development: 1.7 — BibTeX citations

| ID | Work | Intended result |
| --- | --- | --- |
| R24 | Import/link a BibTeX file and easily insert citations | Select a local `.bib` file, find an entry and insert its citation into the presentation without manually retyping bibliographic information. |

The user invoked this final roadmap feature and confirmed automatic linked-source
refresh, a numbered default, and named styles such as APA/IEEE. The implementation
uses local BibTeX assets, project copies, cached validated metadata, Create →
Citations entry search/preview, prose \\cite commands, IEEE/APA-style formatting
and an optional derived References slide with cited entries only. See SPEC63 and
[citations behavior and checks](CITATIONS.md). Preserve offline rendering,
portability, notes privacy and all source files; no new parser dependency,
online lookup, installation or publication is authorized.

## Planning boundaries

Every requested item has an ID and a proposed home above; numbering preserves the
combined wishlist order, not priority. The first list is recorded in SPEC.md
section 45; the additional requests and sequencing decision are in section 46.
Section 47 adds BibTeX citations and moves animations before asset portability.
The [1.1 implementation handoff](HANDOFF_1_1.md) is retained as historical scope;
SPEC section 63 authorizes current 1.7 work; section 59 records 1.6 and section 58 the completed 1.5 publication.
Earlier unrelated future ideas are retained in SPEC.md and are not silently added
to these releases. No dates, effort estimates, new dependencies, installations or
desktop integrations are promised. Review and authorize each implementation scope
when work resumes; documentation of a roadmap is not implementation approval.


1.6 testing refinements are authorized in SPEC 60. Presentation title and fixed Date are now approved and implemented under SPEC 61.

Latest 1.6 checks cover a resizable right inspector, live preview trails/snapping,
unchanged-name custom updates and shared native color chooser usability (SPEC61).
Presentation-specific backgrounds and focused-component arrow movement are also
approved for 1.6 (SPEC62). No additional component types or 1.7 work are included.

1.7 is invoked under SPEC63: automatic linked-source refresh or project copies,
IEEE/APA-style citations in prose, Create → Citations and an optional derived
References slide. See [citations behavior and checks](CITATIONS.md). Also include
local design-editor Undo/Redo, solid snap guides and explained ZIP rejection.
Validate/document/normal commit/push, then user testing; no release/install.

## Current development: 1.8 — PowerPoint export

1.7 is accepted and published. The user invoked appearance-first `.pptx` export
with embedded video and preserved grouped reveal steps (SPEC68). Ordinary content
may be rasterized; interactive HTML uses its static companion. Implement and
validate with existing offline libraries, document, normal commit/push, then stop
for testing. No 1.8 install/publication or further feature is authorized. See
[PowerPoint export](POWERPOINT.md).

1.8 PowerPoint is accepted. Final video placement and GitHub1.8.0 publication are
authorized in SPEC69; no agent installation or further feature work.

## Follow-ups after 1.8.1 (2026-12-26)

Milestones 1 (PDF quality and startup performance) and 4 (presenter notes)
shipped in 1.8.1. Milestone 3 (Cut and template component deletion) and R26
are included in 1.8.2. The remaining milestones are 2 (object movement and
thumbnails), 5 (WebP support) and 6 (editable
template text placeholders).

- **R25 — Preserve the project path after presenting.** The header shows the
  correct path when a project opens. After leaving presentation mode it can
  show a path under `/flatpak/`. Investigate whether only the displayed path
  changes. Verify that the header and Save still point to the original project
  after returning to the editor. The cause is unconfirmed.
- **R26 — Startup chooser.** Included in 1.8.2. Returning
  users can choose from ten recent projects, Open or New. Direct file opens
  bypass the chooser. The editable first-launch demo remains available.
  See SPEC 75.
