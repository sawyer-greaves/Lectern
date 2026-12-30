# Academic Presentation App — AI Agent Handoff

**Version:** 1.0 | **Platform:** Ubuntu / GNOME | **Status:** Milestones 0–7 and presenter mode accepted; small UI follow-ups accepted; interactive HTML accepted; final UI polish accepted; Milestone 8 accepted; v1.0 released

> **AI agent:** Read this specification before acting. The user is an academic and a first-time app developer. Start with **Milestone 0 only**. Explain changes and request approval before installing software, writing code, or modifying the system. Stop after each milestone for user testing and approval.

## 1. Operating rules

Explain concepts in plain English. Always provide exact terminal commands, what they do, what success looks like, and how to recover from failure. List files you intend to change before doing so. Prefer small, reviewable changes. Never claim a test passed without observed evidence. Keep `SPEC.md` authoritative, `NOTES.md` updated with dated verified results, and `AGENTS.md` with agent operating rules.

Do not use `sudo`, install packages, run downloaded scripts, delete files, push code, publish releases, change system settings, or perform broad refactoring without explicit permission. Never enable blanket agent approvals.

## 2. Vision and confirmed requirements

Build a polished, offline-capable, native-feeling GNOME desktop presentation editor for researchers, scientists, and academics. Users compose slides visually rather than writing presentation code.

- **Platform:** Ubuntu/Linux, GTK4 + Libadwaita, eventually Flatpak.
- **Workspace:** Left slide list, central 16:9 stage, right inspector, native header bar.
- **Canvas:** Freeform drag/resize with optional alignment guides and snapping.
- **Text:** Direct canvas editing and inspector editing; limited Markdown-like syntax with visual preview.
- **Math:** Inline `$...$` and dedicated display equations; locally bundled offline KaTeX; presentation-wide custom macros; useful error messages. KaTeX is not a full LaTeX engine.
- **Figures:** Live-linked PNG, JPEG, SVG. Refresh when source changes without changing geometry. Missing files show a placeholder and relink action.
- **Save:** Named project folder created by the app inside a user-chosen location, with versioned structured JSON deck and optional assets, relative paths where practical, validation on load, atomic saves where possible. Rename + Save also renames the project folder; create support folders only when used.
- **Themes:** One polished default visual theme initially.
- **Templates:** Blank and Academic; academic template supports a chosen university logo and institution/department name, consistently applied across slides.
- **Roadmap:** Named ordered sections (Introduction, Methods, Results, Discussion, etc.). A roadmap component displays past, highlighted current, and future sections, updating when sections or slide assignments change.
- **Presenting:** Native private notes/next-slide console and audience slideshow, plus offline exports.
- **Export:** Equally important self-contained offline HTML and high-fidelity PDF; exported assets are frozen snapshots. 16:9 pages.
- **Future:** Graphical template/theme creation and customization, `.thmx` theme import (colors/fonts), potentially `.potx` templates, PPTX export prioritizing visual fidelity over editability, video and interactive HTML figures, citations, custom slide dimensions.
- **Explicit v1 exclusions:** Embedded Python runtime, cloud accounts, collaboration, Windows/macOS ports, full theme editor, PowerPoint import/export, interactive plots, citation management.

## 3. Template and roadmap design

Separate **theme** (colors and named text defaults), **template** (layouts and reusable branding components), and **slide content**. Do not duplicate shared logos and headers into independent objects per slide. Changing a template logo once must update every applicable slide. Start with limited branding settings; a graphical editor for custom templates is future scope.

Store section order and slide-to-section assignments in the deck. The roadmap is a derived element whose highlighted section depends on the current slide; templates can determine where it appears. It must render in both HTML and PDF.

## 4. Document model

Illustrative structure:

```text
my-presentation/
├── deck.json
├── assets/
│   ├── university-logo.svg
│   └── figures/chart.svg
└── exports/
    ├── presentation.html
    └── presentation.pdf
```

Use schema versioning, stable IDs, slide dimensions, slides, element types, coordinates, styles, text/math, sections, theme/template references, and linked asset metadata. Save structured data **independent of rendered HTML**. Rust is the authoritative state. Canvas changes become explicit validated operations (such as moving an element ID to x/y), supporting future undo/redo. Asset paths do not determine element geometry.

HTML exports must navigate slides offline without the project folder, CDN, or network. PDF exports must preserve backgrounds, page dimensions, positioning, fonts, and equations. Test print pagination rather than assuming WebKit defaults. Both export formats should use the same frozen deck/asset snapshot.

## 5. Proposed stack — validate on Ubuntu

| Layer | Proposed technology |
|---|---|
| App logic, model, watching | Rust |
| Native UI | GTK4 + Libadwaita |
| UI resources | Blueprint + GResources |
| Build | Cargo; Meson/Ninja where useful |
| Slide canvas | WebKitGTK 6.0 + HTML/CSS/JS |
| Math | Locally bundled KaTeX |
| Data | Serde/JSON |
| Packaging | Flatpak with GNOME runtime/SDK |

Rust owns authoritative deck state; WebKit renders and sends validated edit requests. Keep rendering, persistence, assets, and export modular. Verify compatible native libraries, Rust crates, and SDK versions against the actual Ubuntu release. Milestone 0 can use a minimal Rust GTK/Libadwaita window without WebKit, Blueprint, or complex build integration.

## 6. Security

**Agent:** The user does not want unrestricted AI filesystem access. Prefer a restricted development container or equivalent with only the project folder mounted; do not mount personal directories, SSH keys, browser profiles, or the host Docker socket. Avoid privileged mode. Verify actual mounts and permissions. Containers are not automatically hardened sandboxes; GUI and Flatpak testing may need separately approved, narrowly scoped host integration. Workspace boundaries and `AGENTS.md` are not security enforcement. Require manual approvals and use local Git checkpoints. Do not auto-push.

**Finished app:** Prefer Flatpak portals and explicit file selection rather than blanket home access. Test access to linked external figures and file monitoring inside the installed Flatpak, including after restart/replacement. Treat SVG and future executable HTML as untrusted. Restrict WebKit local file, network, and native bridge access; do not execute arbitrary imported scripts during export.

## 7. Milestones and acceptance tests

### 0 — Ubuntu environment, isolation, Hello Adwaita
Inspect Ubuntu version, installed tools, SDKs, and dependencies using safe read-only commands. Propose and verify agent isolation. After approval create repo and `SPEC.md`, `NOTES.md`, `AGENTS.md`, then a minimal Rust GTK4/Libadwaita window. **Pass:** Documented commands build and launch a native Adwaita window; light/dark system preference affects app chrome; isolation is verified and recorded.

### 1 — Workspace and offline rendering
Slide list, WebKit stage, inspector placeholder, locally bundled KaTeX. **Pass:** A 16:9 sample slide with an integral renders offline; panels resize.

### 2 — Deck model and persistence
Versioned JSON, slides/elements, section metadata, template references, save/load and validation. **Pass:** Three slides survive save, restart, and reopen with positions intact.

### 3 — Visual editor
Selection, drag/resize, inspector, Markdown-like preview, direct text editing, basic undo/redo. **Pass:** Create, edit, move, resize, undo, save, reopen without discrepancies.

### 4 — Mathematics
Inline and dedicated math, deck-wide macros, errors. **Pass:** Custom macro equation saves/reopens and renders offline.

### 5 — Linked static figures
PNG/JPEG/SVG linking, file monitoring, missing-file placeholders and relinking. **Pass:** Overwrite source and see refresh without movement; remove and relink.

### 6 — Templates and roadmap
Blank/Academic templates, shared logo/institution settings, section-aware roadmap. **Pass:** Change logo once to update applicable slides; reorder sections to update roadmap.

### 7 — HTML and PDF export
Standalone HTML, PDF, frozen assets. **Pass:** Export multi-slide deck, move outputs outside project, disconnect network, verify both.

### 8 — Flatpak packaging
Build/install and test actual sandbox, portals, links, save/load, export. **Pass:** App launches and workflows work without unrestricted filesystem permissions.

**Later, not v1:** Full graphical theme/template editor, PowerPoint theme/template imports, PPTX export, interactive figures/video, citations, custom slide dimensions.

## 8. Ubuntu and development guidance

Do not assume an Ubuntu version. Diagnose first, then recommend exact compatible tools/packages: VS Code, Git, Rust/Cargo, GTK4/Libadwaita/WebKitGTK development libraries, Meson/Ninja, Blueprint, Flatpak Builder, GNOME SDK/runtime as needed. Explain each tool and avoid installing unnecessary packages. Distinguish isolation of the coding agent from Flatpak isolation of the finished application.

After each milestone, report files changed, commands run, actual test results, unresolved issues, and next proposal. Update `NOTES.md`. A milestone is done only when acceptance tests pass, the application still builds, relevant automated tests pass, docs match reality, and the user approves.

## 9. Immediate instructions to the AI agent

**Milestone 0 only. Do not start coding yet.**

1. Ask for or safely determine the Ubuntu release and available tools.
2. Propose a practical isolated development setup and explain its limits.
3. Explain the minimal build approach in plain English.
4. Supply exact diagnostic and proposed installation commands with expected output and recovery guidance **for approval**.
5. List proposed file changes and wait for explicit approval.
6. Once approved, build the smallest Adwaita window and help the user test it.
7. Record verified results in `NOTES.md`, stop, and await approval for Milestone 1.

## 10. Milestone 0 workflow update — 2026-11-20

After approving the initial file plan and rootless Podman setup, the user
reported that organization restrictions prevent a separate Codex CLI login
and requested continuing development from the existing desktop chat.

Continue Milestone 0 using this authenticated chat for project edits and the
verified rootless Podman development image for dependency fetching and builds.
A separate agent login is not a prerequisite. Keep software installation,
dependency downloads, and desktop integration subject to manual approval.
Default builds run without networking; host home directories, credentials,
desktop sockets, and engine sockets remain outside the build container.

This confines build processes, not the desktop chat itself: the chat retains
its previously documented broader read access and restricted project writes.
Do not describe it as project-only agent isolation. Stronger restrictions on
the chat's reads require a separately configured permission profile or approved
execution environment; do not change organization authentication policies.
Document this distinction in the Milestone 0 acceptance report.

## 11. Current milestone approval — 2026-11-20

The user accepted Milestone 0 and authorized Milestone 1, retaining manual
approval for software installation and desktop integration. The initial
Milestone 0-only handoff instructions above have been completed. Continue the
desktop-chat/container-build workflow from section 10. Stop after Milestone 1
for user testing and approval before Milestone 2.

## 12. Milestone 2 and Git authorization — 2026-11-20

The user accepted Milestone 1 and authorized Milestone 2 (deck model and project
save/load), retaining manual approval for software installation and desktop
integration. They also explicitly requested committing and pushing the current
progress to the configured GitHub repository and making commits at appropriate
checkpoints. Use focused commits and normal, non-forced pushes for this work;
do not publish releases. Stop after Milestone 2 for user testing and approval
before Milestone 3.


## 13. Milestone 2 file-organization feedback — 2026-11-20

The user reported that internal-title-only renaming and generic loose project
files make projects difficult to identify and organize. After discussing a
standard ZIP working format, they explicitly selected named project folders for
editing, with ZIP sharing to add later. Retain readable JSON and ordinary asset
files; do not add archive software/dependencies in this milestone.

First Save and Save As create one new named folder inside a chosen parent.
Rename stages a matching title/folder name, applied on Save after showing the
actual paths. Refuse collisions rather than overwrite other folders. Do not
create empty assets or exports directories; retain existing project contents.
Keep schema-1 project compatibility. Check repeated New/Open without recreating
the WebKit renderer, and investigate the reported D-Bus shutdown warnings without
silencing warnings or changing sandbox/system settings. Milestone 2 acceptance
is still pending; do not start Milestone 3.

## 14. Milestone 3 authorization — 2026-11-21

The user confirmed that Milestones 0, 1 and 2 are implemented and accepted,
and explicitly requested Milestone 3. This supersedes earlier milestone stop
instructions. Implement the visual editor and stop for user testing and
approval before Milestone 4. Existing container/Git authorization continues;
software installation and desktop integration still require manual approval.

## 15. Milestone 3 acceptance feedback — 2026-11-21

The user confirmed that the side panel, undo/redo state and thumbnails generally
work. They reported that property changes reverted after selection changes,
real double-click text editing did not accept typing, raw syntax/help/content
looked like stray unformatted text, and undo/redo showed a preparation splash.
All are Milestone 3 fixes, not deferred scope. Valid inspector changes should
apply automatically, text controls/help must be visually distinct, real canvas
text input must receive keyboard focus, and history should retain the workspace
and cached previews. Keep Milestone 3 acceptance pending. Provide specific
manual tests and expected results after each implementation checkpoint.

## 16. Milestone 3 refinement feedback — 2026-11-21

The user reported all five previous acceptance exercises passed, including real
canvas typing, inspector persistence, history and save/reopen. Before moving on,
they requested concise color errors; slide reordering with derived numbering;
property commits on Enter/focus loss instead of a timer; a basic text color
picker/swatch; removal of Apply Now; live canvas text without mandatory
Ctrl+Enter; Ctrl+B/Ctrl+I; and Markdown bullets/task boxes. These remain Milestone
3 refinements, with another user retest before Milestone 4. Use Move Up/Down
buttons initially. Flat lists and source-controlled checked/unchecked markers
are sufficient initially; drag reordering and richer Markdown can follow later.
Do not change the project schema or add dependencies for these refinements.

## 17. Project/editor refinement feedback — 2026-11-21

The user confirmed all five preceding refinement tests pass. They requested
confirmation before overwriting a same-named project; true in-place Markdown
editing with actual text typography; scrollable equal-size thumbnails for large
decks; lighter dark-mode sidebars with a unified header transition; actionable
formatting controls; and a presentation font with per-box overrides. They chose
“Show markers for the active span only” when asked about inline editing.

Continue within Milestone 3 and stop for acceptance before Milestone 4. Use a
Cancel-default overwrite prompt for existing readable Lectern projects, replacing
only deck data and preserving other files with revision conflict checking.
Keep unrelated folders/symlinks protected. Add validated font metadata and schema-1
read compatibility with schema-2 saves; this replaces section 16's no-schema-change
constraint for the newly requested font feature. Changing the presentation font
updates inheriting boxes and preserves explicit overrides. Use existing GTK and
bundled code without new downloaded dependencies. Fonts are selected from those
installed, with portable embedding left for export work.


## 18. Final Milestone 3 polish and canvas backlog — 2026-11-21

The user confirmed the preceding changes look good and requested whole-object
copy/paste, immediate font-size stepper updates, selection retention when changing
the default font, and clearer default-font grouping. These belong to Milestone 3.
Copy/paste covers every current model content type, preserves appearance and link
metadata, assigns fresh object identity, and is one validated undo step. Native
and inline text editing retain their own text clipboard behavior. Numeric typing
still commits on Enter/focus loss; stepper buttons commit immediately. Label the
presentation-wide control “Default font”, with an explanation of inheritance.

Future work explicitly requested by the user:
- Milestones 4/5: evolve Add text object into an Add Object chooser as equation
  and linked-image insertion become available. Keep the current explicit button
  until those insertions exist; do not add nonfunctional image/other buttons.
- Theme/style refinement: modernize code and task-box styling consistently across
  stage, editor and export, retaining a dedicated code font independent of text
  family choice. This is not a Milestone 3 acceptance blocker.
- Canvas interaction follow-up: optional snapping with visible alignment guides
  to slide horizontal/vertical centers and other objects' edges/centers. Provide
  an on/off control and temporary modifier bypass; use a zoom-aware tolerance and
  preserve one undo step per completed drag/resize. Do not move existing objects
  merely by enabling snapping. Snapping is deferred, not implemented in this pass.

Milestone 3 still requires user testing and approval before Milestone 4 begins.


## 19. Milestone 3 acceptance and inspector closeout — 2026-11-21

The user confirmed all four final-polish tests passed: whole-object clipboard,
text clipboard context, immediate steppers/deferred numeric typing, and default
font selection retention. They accepted Milestone 3 with two closing refinements:
inspector organization and lightweight object stacking controls. Their final
organization choice is three headings: Defaults, Create and Edit. Default font
lives under Defaults, where future theme/template settings can also live. New
slides and objects live under Create. All selected-object controls (position,
size, text, color, font overrides, arranging and deletion) live under Edit.

Add four compact Arrange actions: Backward/Forward by one object, To Back/To
Front across the slide. Preserve selected identity/content/geometry, disable
unavailable directions, support undo/redo and save/reopen. Store stacking through
the existing element array, back to front; no layer browser or schema change.
Shared template decorations remain separate from slide objects.

Milestone 3 is complete after this validated closeout. The user will open a new
chat to begin Milestone 4. Do not start mathematics work in this chat. The future
work recorded in section 18 remains deferred, including optional snapping.


### Inspector simplification — 2026-11-21

At the user's request, place the font chooser directly beneath Defaults. Remove
its redundant Default font frame and visible inheritance helper; retain an
explanatory tooltip. Defaults/Create/Edit and Arrange otherwise stay as accepted.


### Off-slide placement feedback — 2026-11-21

The user requested off-slide object positioning if straightforward, otherwise
accepted retaining bounds with a concise error. Keep the current validated
on-slide geometry for this closeout and use “Cannot place object out of bounds”.
Add off-slide positioning to the future canvas interaction work alongside
snapping: support negative coordinates and objects crossing slide edges,
consistent dragging/inspector/persistence/clipboard behavior, an editing pasteboard
or equivalent way to select/recover off-slide objects, and slide-only clipping
for thumbnails/exports. Decide finite coordinate/size limits and compatibility
before relaxing the saved-model validation. This is not Milestone 4 math scope
and does not reopen Milestone 3 acceptance.


### Constrained resizing — 2026-11-21

The user requested optional aspect-ratio preservation. Implement Shift while
canvas-resizing to preserve the ratio from gesture start, anchored at top left.
Constrain both dimensions together at slide bounds and the minimum object size;
release Shift for free resizing. Explain the shortcut on the resize handle.
This applies to all object types, changes geometry only (not text font size),
and retains one undo step/cancellation. Inspector Width/Height remain independent;
a persistent lock affecting numeric edits may follow later. No schema change.


## 20. Milestone 4 authorization and mathematics — 2026-11-21

The user accepted Milestones 0–3 and authorized Milestone 4 in this desktop chat,
superseding earlier instructions to wait. Continue focused commits and normal
pushes to the existing origin. Stop for user testing and approval before
Milestone 5. Software installation, dependency downloads and desktop integration
still require manual approval; use the existing offline rootless build image.

Implement single-dollar inline math in text and dedicated display equations,
presentation-wide macros, and concise recoverable errors using bundled KaTeX.
Add Object offers Text and Equation; no nonfunctional image entry. Defaults keeps
its font directly beneath the heading and adds Math macros. Equation properties
include source, optional caption, panel, size and color. Arrange stays below all
object properties, directly above Delete. Preserve accepted Markdown editing,
fonts, property commits, selections, thumbnails, stacking, clipboard and history,
including Shift-resize proportions at slide bounds.

Persist LaTeX source and macro definitions in the existing schema 2 fields, never
rendered HTML. Rust validates edits, bounds and metadata atomically. KaTeX syntax
errors remain editable/savable source and show local feedback without blocking
slide readiness or other objects. Macros are backslash-letter names, one
`\name = definition` per line in the editor; parameter definitions use `#1`,
etc. An Apply macros operation is one undo step and refreshes every preview.
Renderer macro scopes are isolated per expression, with trust disabled and bounded
expansion. Inline math skips code spans, accepts escaped dollars and stays on one
line; use a dedicated equation for display math. `$$...$$` stays literal.

Acceptance: define a macro, use it in an equation, save, restart/reopen and render
offline; invalid syntax must give useful feedback while correction and other
editing remain available. Manual tests are in docs/VISUAL_EDITOR.md. Off-slide
positioning/recovery, snapping, code/task styling, linked figures, templates and
export remain outside this milestone.


## 21. Milestone 4 acceptance and Milestone 5 authorization — 2026-11-21

The user reported all Milestone 4 manual tests passed, including offline
save/reopen with custom macros, and approved Milestone 4. They authorized
Milestone 5 linked PNG/JPEG/SVG figures under the existing workflow and approval
requirements. Stop for testing and approval before Milestone 6. Continue normal
focused checkpoints/pushes; installation, downloads and desktop integration
still require manual approval.

Two small mathematics refinements accompany this work: Left/Right arrow keys
must enter inline math from either direction, exposing its LaTeX and dollar
markers as click entry already does. Rename Equation panel to Background. The
user withdrew the proposed background color control; retain the theme color.

Milestone 5 inserts local linked PNG/JPEG/SVG files through Add Object → Figure,
keeps saved geometry on file replacement/refresh, and offers a missing-file
placeholder plus Relink. Preserve selection, thumbnails, clipboard, history,
save/reopen, and existing mathematics/editor behavior. Native code owns bounded
image loading and monitoring; never execute project SVG markup as stage HTML.
No external image link or refreshed pixel data determines saved object geometry.


### Linked-figure storage and preview behavior

Use existing schema-2 Figure/LinkedAsset fields. New sources below the current
project assets/ folder may use relative links; other sources stay absolute.
Opening a chosen project follows those local image links. Save As converts
relative links to absolute references to their original files, including undo
and redo snapshots, rather than copying files or silently retargeting links.
Rename-and-Save retains relative links as the project folder moves.

Native bounded image decoding produces session-only PNG previews (including
SVG rasterization without a base URI). WebKit receives only internally routed
preview bytes, with no arbitrary file/network endpoint or SVG script execution.
Gio directory watches plus metadata reconciliation handle source overwrite,
atomic replacement, deletion and restoration. Refresh updates all affected
thumbnails while preserving saved geometry, selected identity and history.
Relink changes only the selected figure's link and retains its box/stacking.

Files are capped at 32 MiB, 64 megapixels and 32768 pixels per axis; previews
fit within 2048 pixels per axis and a 128 MiB session PNG cache. Preview fidelity
and self-contained SVG constraints are documented in docs/LINKED_FIGURES.md;
vector-quality/frozen export assets remain Milestone 7 work. Test native file
dialogs, overwrite/remove/relink, history, thumbnails and offline fresh reopen
before Milestone 5 acceptance. Flatpak/portal access remains Milestone 8.


## 22. Milestone 5 acceptance and requested refinements — 2026-11-21

The user reported all manual tests passed, including refresh, relinking and
offline save/reopen, and requested refinements before Milestone 6. Milestone 6
remains unauthorized. Continue the existing build/Git workflow; installation,
downloads and desktop integration require manual approval.

Add linked PDF figures. The user selected single-page PDFs only; reject a
multipage PDF with a useful message instead of silently choosing a page. Keep
image geometry, monitoring, relink, history, clipboard and save/reopen behavior.
Use a local PDF renderer; PDF figure support does not begin PDF slide export.

Custom macros must belong to the current deck and appear prefilled when its
macro dialog reopens. Test unique command names: KaTeX already supplies some
commands such as \R without any custom definition. Object paste may bring
required macro dependencies, but must not import unrelated deck definitions.

Use Libadwaita's actual sidebar colors in light/dark modes.
Each pane's toolbar/header should continue its own surface to the window top,
following GNOME split-header patterns, while retaining draggable pane widths.
Preserve Defaults/Create/Edit, selection card, Arrange/Delete placement and
existing editor interactions.

Investigate figure boxes wider than the actual portrait content, including
first insertion and padding after free resizing, relinking or source changes.
Keep source updates from moving objects and retain the on-slide bounds policy.
Provide a direct way to recover a tight visible-image box where needed.


### Final pane polish

At the user's request, pane dividers show one thin border rather than a double
line, and Lectern uses a bold heading in the left header. Figure canvas resizing
keeps image proportions without Shift; existing padded frames expose Fit box to
image, preserving visible content position and supporting exact undo. Inspector
Width/Height remain independent. These are authorized refinements before
Milestone 6, not permission to begin it.


## 23. Milestone 6 authorization — 2026-11-21

The user accepted all subsequent refinements and manual tests, including PDF
figures, sizing, deck macros, offline reopen and GNOME appearance, and explicitly
authorized Milestone 6. This supersedes prior stop instructions. Implement
Blank/Academic templates, shared logo/institution/department settings, ordered
sections and slide assignments with a derived section-aware roadmap. Preserve
accepted editing and bounds behavior. Keep themes, templates and slide content
separate; persist structured Rust state only. Existing offline rootless-container
and focused commit/normal push authorization continues. Installation, dependency
downloads and desktop integration still require manual approval. Stop for user
testing and approval before Milestone 7; no export or packaging work here.


## 24. Milestone 6 acceptance and positioning refinements — 2026-11-21

The user reported all Milestone 6 manual tests passed and approved Milestone 6.
Before Milestone 7, implement compact slide reorder buttons beside the Slides
heading; top/left rulers in fractions of slide width/height from 0 to 1; and
selected-object guides projecting left/right/center up to the top ruler and
top/bottom/center across to the left ruler. Guides track drag/resize and appear
only for selection, never in thumbnails or exported slide content. These are
positioning aids, without snapping or off-slide placement.

The user chose center-based fractional X/Y for now: (0.5, 0.5) centers an object.
Keep Width/Height independent in existing slide units, existing bounds errors,
typed Enter/focus-loss commits and immediate steppers. Convert only at the UI
boundary; retain authoritative stored geometry, schema and exact untouched
coordinates. Changing width/height alone retains the top-left position. Future:
choose any corner, edge midpoint or center as the position anchor. Existing
accepted templates, mathematics, figures, history and editor behaviors remain.
Stop for user testing after these refinements. Milestone 7 is not authorized.


## 25. Slide organization and alignment refinements — 2026-11-21

The user accepted the rulers/positioning refinements and requested ruler colors
close to the editor background with contrasting text in both appearances.
Follow-up: remove the ruler fill and border entirely so the native stage
background shows through exactly; strengthen labels and tick marks.
Add thumbnail drag reordering with insertion feedback, and a right-click menu
for Duplicate slide and Delete slide. Duplicate content, styles, links and
section assignment with fresh slide/object identities; derive numbering from
actual order. Keep at least one slide; no external linked source file is deleted.
These operations and reorders support atomic validation, undo/redo and save/load.
Add Left/Center/Right alignment for text and dedicated equations, including
in-place text editing. Existing equations default to center and text retains
its existing alignment. Persist source/style only; keep template branding and
roadmap derived. Existing accepted editing, bounds and isolation behavior stays.
Milestone 7 remains unauthorized; the user has another feature to request after
this work. Stop for testing and that next request after these refinements.


## 26. Refinement acceptance and video discussion — 2026-11-21

The user reported all five slide organization/alignment manual tests passed,
approved the refinements and confirmed the borderless rulers look better.
They want to discuss a final feature before Milestone 7: a video object with
MP4 and GIF import at minimum, allowing additional sensible formats. This opens
video scope for discussion despite earlier future-work exclusions; it does not
yet finalize implementation details or authorize Milestone 7. Decide import/link
storage, editor playback and settings, animated GIF behavior, poster selection,
and future HTML/PDF representation before implementing. Preserve offline use,
authoritative structured Rust state and existing approval/isolation requirements.


## 27. Video object implementation authorization — 2026-11-21

The user explicitly requested implementing video import without further design
discussion, including MP4 and animated GIF, plus sensible additional formats.
This supersedes section 26's discussion-only boundary and earlier video deferral.
Implement linked local MP4/M4V, GIF and WebM through Add Object → Video, consistent
with current figure source/relink/save-as semantics. Preserve geometry on source
refresh, proportional canvas sizing, object history/clipboard/stacking, slide
operations and offline save/reopen. Rust owns source links, geometry and playback
settings; no rendered HTML, decoded frames or running playback state is saved.

Editing/thumbnails use a bounded first-frame poster. Explicit Preview opens local
playback with Close/Escape; stop it before returning to editing/navigation. MP4/
WebM support native playback controls, mute and loop settings; GIF uses its source
animation timing/repetition. No trimming, conversion UI or built-in slideshow in
this pass. Keep video bytes on an ID/revision-only local route with range support;
no arbitrary file/network endpoint, camera/microphone or imported scripts.

Video files are capped at 512 MiB and 64 megapixels/32768 pixels per axis; GIF
input is capped at 32 MiB, 16 megapixels/8192 pixels per axis and a 128 megapixel
summed-frame budget/2048 frames. Decode/inspection waits are bounded. Codec errors
must be useful. Future HTML export must freeze playable assets for offline use;
PDF will require still posters, with detailed export behavior left to Milestone 7.
Milestone 7 remains unauthorized. Installation/downloads and new desktop media
checks still require manual approval under the existing workflow.

The user subsequently approved the exact container-only Media.Containerfile build
and muted native video diagnostic with generated media, app-only captures and
test clipboard replacement. This does not authorize sound-output/camera/microphone
testing or broader desktop integrations. The verified video image is the current
offline development default. Playback fetches the validated internal route into
a temporary blob URL because WebKit media does not support custom app schemes.


## 28. Video acceptance and keyboard/sidebar refinements — 2026-11-21

The user reported all six video manual tests passed and approved the feature.
Before Milestone 7, implement plain arrow keys nudging a selected object rather
than changing slides, one slide unit per keypress, stopping at slide bounds.
Keep arrow caret/field editing intact; Page Up/Down still navigate slides.
Remove visible captions below thumbnails (retain slide numbers and saved metadata)
and the redundant Inspector heading. Numeric wheel increments require field focus;
unfocused wheel events should scroll the panel. Preserve Enter/focus-loss commits,
immediate numeric steppers, selection, history and all accepted behavior.
Milestone 7 remains unauthorized; stop for manual testing/approval after these fixes.


## 29. Milestone 7 authorization — 2026-11-21

The user passed all four keyboard/sidebar manual checks and approved the refinements.
They explicitly authorized Milestone 7 HTML/PDF export, superseding earlier stops.
Also allow Escape or clicking a blank inspector area to leave the editing field,
using its existing focus-loss commit behavior without deselecting the object.
Preserve all accepted editor/media/template behavior and desktop-chat/rootless-
container workflow. Use one frozen validated deck/asset/font snapshot for both
standalone offline HTML and 16:9 PDF. HTML supports navigation and frozen playable
video/GIF; PDF uses still posters. Include offline KaTeX/macros, branding/roadmap,
fonts and vector-quality static figures; no editor chrome or persisted HTML.
Export must not mutate project/history/live links. Surface missing sources,
invalid math, unavailable/non-embeddable fonts and output conflicts usefully.
Installation/downloads/new desktop integrations still need manual approval.
Continue focused commits and normal pushes. Stop for testing/approval before
Milestone 8; packaging and later features are outside this work.


## 30. Milestone 7 accepted; polish and packaging review — 2026-11-21

The user passed all seven export manual checks and approved Milestone 7.
Before Milestone 8, fix inspector Escape/blank-area focus release scrolling to
its top, and modernize existing Markdown code and task-checkbox visuals, including
live editing, thumbnails and exports. Preserve source/caret mapping, noninteractive
task semantics, focus-loss commits, selection and all accepted behavior.
Create simple, editable theme/template starter files and detailed AI authoring
instructions. The user chose guidance/starter files only: proposed formats must
be clearly marked as not currently importable, with no schema/importer changes.
Keep theme tokens, shared template layout/branding and slide content separate.
Evaluate packaging for personal use on current Debian/Ubuntu, Fedora and Arch
systems. Flatpak is a recommendation pending discussion; do not start Milestone 8
or install/integrate packaging tools. Existing offline rootless build and normal
commit/push authorization continues; native diagnostic approvals remain in force.

The user clarified customization vocabulary: theme means color palette; template
owns positioning and default sizes, as Academic does today. Starter palettes must
contain colors only; layout/default-size rules belong in template starters. This
clarifies the future authoring contract without changing current deck font fields.


## 30. Palette/template importer authorization — 2026-11-21

The user explicitly authorized implementing native JSON palette/template import,
superseding earlier “importer later” boundaries. A theme means a color palette;
templates own layout, derived shared components and defaults for subsequently
created objects. Presentation fonts and object overrides remain independent.
Existing geometry must never change merely because a template changes.

Finalize a strict versioned data-only contract from the authoring drafts, embed
validated definitions in projects, retain schema-1/2 compatibility and preserve
legacy concrete color overrides without guessing bindings from matching hex
values. Use explicit palette roles for new inherited colors. Integrate selection,
history, clipboard, thumbnails and shared editor/HTML/PDF rendering. No imported
HTML/CSS/scripts/expressions/remote resources or graphical design editor.

Latest polish has automated/native verification; the user has not explicitly
reported all four polish manual checks passed. Finish importer verification,
offline build, documentation, focused commits and normal pushes, then STOP for
manual testing and explicit approval before Milestone 8. No packaging, packaging
tools, dependency downloads or new desktop integrations are implicitly authorized.
The current private Flatpak recommendation remains discussion only.


## 32. Importer accepted; personal designs, text styles and Help — 2026-11-21

The user successfully imported both examples and explicitly approved the base
importer. Before packaging, add persistent personal design availability across
restarts/new presentations, Lectern Dark alongside Lectern Light, menu Help with
a saveable offline authoring kit, and an editable feature/demo presentation.
Packaging alone would not fix the original project-local catalog behavior.
Retain self-contained saved project definitions independent of the app library.
Cancel does not install drafts; library/project conflicts must not overwrite
either silently. Undo remains document history, not library uninstall.

The user additionally authorized themes to supply named color/font/size defaults
for common text kinds, selectable per Text object. This supersedes the earlier
color-only theme definition. Support Title/Heading/Body/Caption, explicit inherited
properties with per-property overrides, reset and detachment, while retaining
presentation font inheritance and fixed legacy typography. No guessing based on
matching values, no silent object movement/resizing. Maintain version-1 palette
compatibility; version-2 themes add text_styles, schema-4 projects persist object
style bindings/overrides and migrate schemas 1–3 in memory. Templates still own
shared layout and initial new-object geometry/defaults.

Keep existing offline container/Git/native diagnostic authorization. No new
dependencies/installations/integrations or packaging are implicit. Use only
generated/bundled muted media for diagnostics and app-only captures. Complete
these follow-ups and stop for user testing; do not begin Milestone 8 in this work.


## 33. Feature 1 — Presenter notes and in-app presentation — 2026-11-21

The user said all previous changes work very well and approved them. Before
packaging, they requested two larger features and two small additions, beginning
with Feature 1 only: a simple native presenter mode and per-slide notes. The
other feature/additions have not been specified. Do not start packaging here.

Persist bounded plain notes with slides, including history and save/reopen, but
never include notes in exported HTML/PDF or the audience/next-preview documents.
PDF output otherwise stays exactly on the accepted pipeline. Show the slides
fullscreen on a chosen separate display and put the private console on a separate
chosen screen. Automatically prefer an external audience display, with selection
and one-screen rehearsal. Show notes, next-slide preview and a stopwatch that
starts on Start or the first forward slide change. Pause/resume/reset are
session-only. The user specifically requires Escape to exit the whole mode
from either view, including during media playback; retain a visible End control.

Use the existing validated offline renderer/media snapshot, preserve editing
state on return and keep Rust authoritative. Handle bounds/end-of-deck, missing
sources, display changes and media cleanup. Do not change system display settings
or add dependencies/integrations. Existing native diagnostics and app-only
captures may exercise generated data and muted media; actual second-screen
placement/hotplug and physical input remain manual acceptance. Update Help/demo,
project format and acceptance documentation, commit/push focused validated work,
and stop for Feature 1 testing before proceeding to the next requested feature.

## 34. App icon decision — 2026-11-21

The user selected the speaker-facing podium with a centered microphone as the
current Lectern app icon: `assets/icons/candidates/podium-contrasting-edge.svg`.
This final refinement has a darker shaded support and a contrasting front edge.
Keep `assets/icons/candidates/podium-blue-papers-shaded.svg` as an alternative for a
possible 1.0 decision. Both are editable scalable SVGs. The icon is a design
decision only: installation, application identity, a matching symbolic icon and
packaging integration remain to be handled when packaging is authorized.

## 35. Presenter UI and repository introduction — 2026-11-21

The user approved presenter mode and requested four small follow-ups before the
next large feature: bottom-status-bar access to notes (the existing modal editor
is explicitly acceptable), discoverable GUI Present control with first/current
choices, About in the three-line menu, and a short GitHub README. The About dialog
must succinctly describe the purpose, disclose 100% AI-generated application code
and documentation with human direction/testing, and link to the existing GitHub
repository. Distinguish bundled third-party libraries from Lectern's generated
code. Opening the dialog must work offline; only the user activating the link
opens the repository. Preserve notes history/privacy and presentation semantics.
No new large feature, packaging, installations or desktop integrations here.


## 36. Interactive HTML figures — 2026-11-21

The user accepted the small UI/About/README follow-ups and authorized the second
large pre-packaging feature: self-contained exported HTML figures, with Plotly/
mpld3 JavaScript zoom/pan/tooltips rather than Python-backed execution. General
HTML figures are appropriate within an isolated offline boundary. This supersedes
historical interactive-figure exclusions, not data-only theme/template rules.

Use linked bounded HTML plus a linked authored static companion (PNG/JPEG/SVG/
single-page PDF), ordinary object editing/history/clipboard/persistence and source
refresh/relink. Do not execute imported source during linking/reopening/thumbnails,
PDF or initial export rendering. Interact explicitly in a separate bridge-free
native viewer, and sandboxed iframe for frozen HTML/audience presentation. Keep
private notes out; next preview stays static. Preserve whole-presentation Escape,
cleanup, shared rendering and existing vector PDF/export behavior. No Python,
local server, remote resources, downloads-on-import, package installations or
packaging tools. Schema/version compatibility and useful atomic failure required.

User separately approved the exact bounded versioned JavaScript test inputs in
dev/fixtures/interactive-libraries.json, cached only and executed only in isolated
compatibility previews. Record hashes/results; no installation/integration implied.
See docs/INTERACTIVE_HTML.md for contract and physical/manual acceptance. Finish
checks, offline build, docs and focused commit/push, then stop for user testing.


## 37. Final inspector and chrome polish — 2026-11-21

The user approved interactive HTML. Before packaging, add a centered graphical
rectangle above X/Y with selectable corners, edge midpoints and center. Reference
changes only alter readouts, never object geometry/history; X/Y edits position the
chosen reference using existing fractional coordinates. Preserve precision,
Enter/focus-loss commits, immediate steppers, bounds/error and independent sizes.
Retain the selector through document switches within the window; it is UI state,
not presentation content. Default to center for accepted behavior compatibility.

Use normal button styling for presenter notes; match the central title/header
background exactly to the canvas surround in light and dark mode. Use simple
LaTeX wording. Simplify linked figure/video/HTML inspector status and expose paths/
detailed errors on demand in a native Source details popover. Keep relink, Fit,
playback settings and clear error recovery. No new file-manager integration.
The user's chosen icon is assets/icons/candidates/podium-contrasting-edge.svg;
preserve it unchanged, retain the shaded blue-papers alternative and use the
selected resource in About. Desktop installation remains packaging work.

Review basic missing features and give suggestions separately; unspecified
features are not authorized here. Finish checks/build/docs/focused commits and
pushes, then stop for user testing before packaging/Milestone 8.

The user additionally requested Math macros and Sections in Create, and Slide
section in Edit. Keep these slide/deck controls independent of object selection.

The user requested out-of-bounds warnings immediately by the position controls,
so the bounds warning appears between the reference selector and X/Y. Other
validation messages retain their existing placement beside appearance fields.


## 39. Built-in designs and packaging authorization — 2026-11-21

The user accepted final polish and authorized starting private Flatpak packaging
according to packaging/flatpak/README.md. Add the supplied Adwaita Light/Dark,
Adwaita Clean Layout and renamed University Red Light/Dark as bundled options.
Keep existing defaults. Embed selected definitions; saved project definitions
win identity collisions. New downloads/installations/integrations retain their
manual approval requirements. Complete installed acceptance before Milestone 8
acceptance; no public release/Flathub publication is authorized.


## 40. Local Flatpak installation approved — 2026-11-22

The user explicitly approved user-account installation of the completed local
candidate and muted app-only sandbox checks using its reviewed display, shared
IPC, DRI and PulseAudio permissions. No new downloads or blanket home/host grants;
no sound-output/camera/microphone tests. Keep the native development app available.
Record installed results separately and retain user acceptance as the completion
gate; no public distribution is authorized.


## 41. GitHub release handoff — 2026-11-22

The user requested a GitHub release containing the finished Flatpak, or exact
upload instructions if access is unavailable. Prepare v1.0.0-rc.1 with matching
source/dependency inputs, notices, checksums and install/acceptance instructions.
A draft/prerelease accurately preserves outstanding manual picker acceptance;
do not call Milestone 8 accepted or publish a final v1.0 before that acceptance.
Use existing authorization only; no separate CLI login or Flathub publication.


## 42. Manual picker correction — 2026-11-22

The user's RC manual test found Rename and Save could not display a sandbox-only
/run/flatpak/doc starting folder in the host picker. The project remained saved
under its original name. Translate project-based Open/Save As/rename picker hints
to the selected document's host origin; if unavailable, omit the hint. Hints
never grant access. Validate the chosen parent and saved revision as before.
The corrected build is 1.0.0-rc.2; repeat the failing manual flow before any final
release/acceptance claim. Other manual checks remain unconfirmed.


## 43. Installed acceptance and v1.0 release — 2026-11-22

The user reported all real-picker rc.2 checks passed, including rename/cancel/
retry, Save As, restart persistence, presenter mode and HTML/PDF export. They
requested finishing v1.0 with New only in the menu, Open in both menu and toolbar,
one blank startup slide, Add Slide / Assign Section labels, icon Undo/Redo and
Presenter notes beside Present. Keep diagnostic sample decks opt-in. Intermittent
drag-outline ghosting is explicitly deferred. GitHub release publishing is
authorized; no Flathub, new downloads or broader sandbox access.


## 44. v1.0 release and icon follow-up — 2026-11-22

Milestone 8 installed/manual acceptance and final bundle checks passed. v1.0.0
was published with matching source/notices/checksums under the user's release
request. The user supplied an updated selected icon immediately afterward.
Preserve their exact SVG and include it in an icon-only 1.0.1 follow-up; preserve
the existing release/tag. All runtime behavior and sandbox permissions stay as
accepted. Intermittent drag-outline ghosting remains deferred by the user.

Final icon-only 1.0.1 was built offline, installed, startup/icon/hash checked and
published as Latest with exact matching source/notices/checksums. Milestone 8
and the requested v1.0 release handoff are complete.


## 45. Future-version wishlist — 2026-11-22

The user's vision has evolved after v1.0.1. Record the following for the next
planning session only; this is **not authorization to implement them now**.
No release number, implementation order or detailed design is assigned.

- **On-slide equation editing:** allow equations to be edited directly on the
  slide rather than requiring the inspector's LaTeX field.
- **Drag rendering fix:** investigate and fix intermittent visual tearing /
  bounding-box edge ghosting while moving objects.
- **Optional snapping:** snap relative to other objects using the selected
  position reference point.
- **ZIP export with packaged assets:** provide a portable archive containing
  the needed assets. Decide the exact archive contents/workflow when planned.
- **Unlink / project-owned assets:** offer an option to stop linking to the
  external source and create a self-contained Lectern copy of the asset in
  the project folder.
- **GUI template editor/maker:** create and edit reusable layouts visually.
- **GUI theme/palette editor/maker:** create and edit themes/palettes visually.
- **Named theme colors in the color picker:** let users choose one of the
  theme's named colors alongside custom colors. Finalize role-binding and
  override behavior during design, consistent with explicit palette bindings.

Keep themes, templates and slide content separate. Future design work should
clarify ZIP packaging and project-owned asset semantics before implementation;
the accepted v1.0.1 application and published artifacts remain unchanged.


## 46. Expanded wishlist and proposed release roadmap — 2026-11-22

The user requested fifteen more future-work items and asked which requests make
sense for the next version. This authorizes **documentation and prioritization
only**, not implementation. The consolidated [roadmap](docs/ROADMAP.md) maps all
23 requests (section 45 plus this list) to stable IDs and proposed releases.
Version labels are recommendations without dates or release commitments.

Additional requests:

- R09: a monospace font picker for code blocks.
- R10: a math formatting button next to Bold and Code.
- R11: move video Preview and HTML Interact away from the center of the figure.
- R12: multi-line code blocks.
- R13: combine equations and text into one improved rich text object, with the
  same optional background as equations.
- R14: multi-line equations in the unified rich text object.
- R15: keep primary Save with an optional Save As dropdown; remove Save As from
  the three-line menu.
- R16: allow objects outside the slide.
- R17: very basic animation support.
- R18: screenshots in the README.
- R19: make the reference-point selector rectangle resize with the inspector.
- R20: reduce extra right-hand padding around the main slide for spacing
  consistent with the left ruler/thumbnail-panel side.
- R21: nested bullets.
- R22: Tab/indentation while editing text on the slide.
- R23: remove the Left/Center/Right, Done and Exit buttons below a text object,
  retaining their functionality through appropriate replacement controls.

Recommended next release: **1.1 — everyday editing polish**. Address drag
ghosting (R02), responsive reference selector and slide spacing (R19/R20), media
action placement (R11), Save dropdown (R15), named theme colors (R08), and README
screenshots (R18). These improve the existing editor without requiring the
unified text model. Investigate the intermittent drag bug before selecting a fix.

Proposed later order: **1.2** unified rich text/math, multi-line equations/code,
code-font picker, math action, nested bullets, Tab and replacement of the floating
text buttons (R01/R09/R10/R12/R13/R14/R21/R22/R23); **1.3** off-slide geometry
followed by reference-aware snapping (R16/R03). The later sequence was revised
in section 47: **1.4** basic animation (R17), **1.5** project-owned assets/ZIP
(R05/R04), **1.6** GUI theme/template editors (R07/R06), **1.7** BibTeX citations
(R24).

The roadmap describes dependencies, compatibility questions and proposed checks.
Rich text needs reviewed migration of legacy Text/Math source, captions, styling
and geometry; off-slide placement needs bounded coordinates and recovery; ZIP
contents and animation scope remain design decisions. Section 45's original
no-assigned-release status is superseded by this proposed sequencing, while its
no-implementation boundary remains. v1.0.1 and published artifacts are unchanged.


## 47. BibTeX, animation priority and 1.1 handoff — 2026-11-22

The user added **R24: import/link a BibTeX file and easily insert citations**,
as the final currently requested feature. Record this as planned 1.7 work, after
visual design authoring; local/offline bibliography selection and citation
insertion are the core intent. Citation style, live-link/import semantics,
refresh and bibliography generation remain design decisions. No citation
implementation, remote lookup or parser dependency download is authorized now.

The user explicitly moved basic animation between canvas work and portable
projects. Current proposed sequence: **1.1** everyday editing polish; **1.2**
unified rich text/math; **1.3** off-slide placement/snapping; **1.4** basic
animation; **1.5** project-owned assets/ZIP; **1.6** GUI theme/template editors;
**1.7** BibTeX citations. docs/ROADMAP.md now covers all 24 requests exactly once.

The user requested a handoff prompt for a new chat to begin implementing 1.1.
[docs/HANDOFF_1_1.md](docs/HANDOFF_1_1.md) supplies that prompt, limited to the
seven 1.1 requests R02/R19/R20/R11/R15/R08/R18. This chat changes documentation
only; the new chat should implement that scope when the user invokes the handoff.
Future versions remain planning only. Preserve accepted behavior, user assets,
normal Git checkpoints and existing isolation/approval limits. The handoff stops
for user testing before replacing the accepted installed app or publishing 1.1.

## 48. Version 1.1 implementation authorized — 2026-11-22

The user invoked docs/HANDOFF_1_1.md and authorized implementing only the seven
1.1 requests: R02/R19/R20/R11/R15/R08/R18, from current main with existing changes
preserved. Existing offline container, native diagnostic/app-only capture and
normal Git checkpoint/push authorization continues. No new dependencies,
installations, sandbox permissions, release publication or 1.2+ implementation.
Stop for user testing before replacing accepted installed 1.0.1 or releasing 1.1.

During implementation the user clarified R11: media actions appear on hover in
the editor, native audience presentation and exported HTML presentations. Keep
actions discoverable through keyboard focus as well. Their placement may be
center or top; use the upper edge consistently. Exported PDF must show no media
actions. Hover/focus alone must never start playback or execute imported HTML.

On 2026-11-23 the user updated the same selected podium SVG again and requested
continuing. Preserve its exact new bytes for 1.1 development, SHA256
65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
This supersedes the handoff's historical icon hash for the working checkout;
accepted installed/published 1.0.1 and alternative icon assets remain unchanged.

## 49. 1.1 accepted and 1.2 authorized — 2026-11-23

The user reported everything looks good, requested Save use the same visible
button surface as inspector buttons, and explicitly authorized starting 1.2.
No Flatpak installation is needed. Continue native/offline development and normal
Git checkpoints/pushes; no new dependencies/integrations or release publication.
The nine 1.2 roadmap requests are authorized. Backward compatibility with older
presentations is explicitly optional: this remains active development, not a
production-use format. Do not spend effort on legacy migrations at the expense
of the new rich text model/editor. Keep original files safe and schema validation
explicit. Preserve the current user icon bytes and independent nontext features.


## 50. 1.2 accepted and 1.3 authorized — 2026-11-23

The user reported everything works really well and authorized 1.3 (R16/R03).
Backward compatibility remains optional; no migration requirement. Keep existing
native/offline/Git permissions and no Flatpak installation/release. Implement
bounded off-slide geometry first, then optional reference-aware drag snapping.
The editor pasteboard extends one slide beyond each paper edge, with objects
up to twice the slide dimensions and finite bounded coordinates. Provide a
Show all objects view, native object selector and Bring onto slide recovery.
Snapping starts off, aligns the selected reference to slide/other-object
edges/centers, shows guides, and Alt-drag bypasses it. Typed coordinates and
one-unit nudges stay precise. UI choices do not dirty the deck or move objects.
Thumbnails/presenter/HTML/PDF clip to paper; no pasteboard or guides in output.
Schema 8 records the expanded geometry policy. Preserve 1.2 editing, private
notes, media isolation and exact current icon. Later roadmap work stays deferred.


During 1.3 the user additionally reported ruler endpoint labels (0/1) missing
their graduation alignment and left-ruler ticks overlapping numbers. Center
endpoint labels on their tick coordinates and separate vertical labels from
graduations; verify actual rendered text bounds at different pane widths.


## 51. Current-version release/install and 1.4 handoff — 2026-11-23

After finishing 1.3, the user explicitly requested pushing to GitHub, creating a
release, installing the current Flatpak, and preparing a handoff prompt for 1.4.
This supersedes the earlier no-install/no-release boundary for the current
version. Prepare 1.3.0 with matching source, checksums and notices; build offline,
verify and install the exact bundle for the user account with existing unchanged
sandbox permissions, run muted app-only checks, and publish through existing
GitHub access. No new downloads, separate login, Flathub publication, broader
filesystem/network/desktop grants or hardware audio/camera/microphone tests.
Keep the development app, project data, existing tags/artifacts and user SVG.

For 1.4, the ONLY requested animation is objects appearing in a chosen order on
a given slide. No fades, motion, transitions, timed effects or general timeline.
Backward compatibility is not required. This turn prepares docs/HANDOFF_1_4.md;
implementation starts when the user invokes it in the next chat. Keep playback
state transient, validated order in the model, shared native/HTML navigation,
static PDF final state, private notes and explicit media interaction. The handoff
should define a minimal ordered-reveal workflow and stop for testing; no later
roadmap features or automatic next release/install authorization is implied.


Observed completion: v1.3.0 published Latest at source
26659ddfae791015b015cb9c8d564a58f6730b2c, with six hash-verified assets and exact
matching source/dependency archive. Installed Flatpak is 1.3.0, commit
5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d; permissions
unchanged. All 104 Rust/20 JS cases, native canvas/rich-text and installed
startup/rich-text/canvas/export checks passed as recorded in NOTES. Physical
picker/hardware checks were not repeated. The 1.4 handoff is prepared; no 1.4
code has begun. Keep prior releases/tags and the development app.


## 52. 1.4 handoff invoked, ruler clearance and default snapping — 2026-11-23

The user invoked docs/HANDOFF_1_4.md: implement only ordered whole-object
appearances, plus fix clipped left-ruler labels and enable snapping by default.
Continue current main, preserve all assets/changes and installed/published 1.3.0.
Existing offline/native diagnostic and normal commit/push permissions apply.
Stop for user testing after validated development work. No 1.4 install, release,
tag, downloads, dependencies, integration expansion or 1.5 implementation.
Compatibility/migration is not required; Open must preserve original files.

Schema 9 adds slide.appearances: unique ordered references to that slide's real
objects, bounded by its object count and existing document budgets. Rust validates
atomic ordering/history/delete/duplicate operations. Paste starts always visible;
stacking remains independent. A cancellable native order list supports Add,
Remove, Earlier/Later; Apply is one undo step. Editor/thumbnails/next preview/PDF
show final state, with existing clipping and static companions/posters.

Playback is transient. Start-current/first and explicit Home/End jumps (including
the same slide) reset to step 0. Next reveals one object, then advances to the
next slide at 0. Previous reverses reveals, then enters the previous slide fully
revealed. The final step of the final slide is bounded. Native/HTML agree;
private console reports steps without leaking notes. First forward reveal starts
the stopwatch; paused navigation stays paused. Hidden controls are inaccessible;
reveals never activate media/HTML. Existing isolated explicit interaction and
native whole-session Escape persist. PDF has one final-state page per slide.

Reserve a wider stage gutter for full numerical left-ruler labels without moving
their tick alignment or allowing projection overlap. Verify actual text bounds
at multiple window/panel widths and light/dark appearance. Snapping now starts
on per-window, retaining its control, reference-aware rules and Alt bypass.
Preference/reference changes never move objects, dirty data or add history.
See docs/APPEARANCES.md and NOTES.md for checks and observed evidence.


## 53. 1.4 testing refinements — 2026-11-24

The user requested before finishing: reduce the OUTER ruler gaps (roughly 1/6
previous left and 1/4 right), rename to Assign reveal order, disable Assign section
without sections and Assign reveal order without slide objects with explanatory
hover tooltips, mirror Sections' ↑/↓/− controls, reveal multiple objects together,
and support video reveal-and-play. Clarified that grouped-step UI is our choice
and video playback must ONLY be tied to its reveal, not a separate play-only step.
User additionally requested a flat selected-object type indicator; concise Theme,
Template, Math macros, Sections labels; grouped Edit text/code font pickers with
one Use default fonts toggle; a Defaults monospace picker; and removal of Show
all objects, Bring onto slide, and auto zoom-out on off-slide movement/selection.

Implement nonempty numbered steps of chosen objects, with step reordering/removal
and adding/removing individual objects. Each authored object belongs to at most
one step. Reveal/play flags are validated video-only. Forward reveals a group
and optionally plays its videos IN THEIR OBJECT FRAMES, honoring mute/loop. Any
next/back/jump/exit stops playback; backward and jumps show posters without
starting media. A blocked browser play request shows manual Play recovery.
No timed advance, motion, transitions, standalone play-only actions or automatic
HTML activation. Existing native/HTML parity, privacy, explicit HTML isolation,
static final-state PDF/thumbnail/next preview, and undo/persistence rules persist.

Schema 10 stores grouped reveal references, optional code-font overrides and a
presentation default_code_font. Both object font pickers inherit via one native
toggle, or allow independent custom families. Theme text-style inheritance is
retained; default/font edits are undoable and clipboard preserves source fonts.
No new font installation. Compact horizontal fitting reserves enough label space
plus about six pixels of outer blank margin; height-constrained 16:9 fitting may
retain additional space. Keep complete slide and uncut/tick-aligned labels.
Off-slide geometry stays bounded/editable through object selection and X/Y, with
no overview/recovery button or automatic zoom changes.

Current implementation/testing/normal commit/push authorization continues. Stop
for user testing; installed/published 1.3.0, icon bytes, tags/releases and sandbox
remain untouched. No install, publication, download, integration or later roadmap.
Compatibility is optional; original files must remain safe on failed Open.


Further 2026-11-24 testing feedback: right ruler gap accepted; left text-to-panel
gap should shrink to about 2/3 of the preceding refinement. Reserve 42px left,
6px right, yielding roughly 4–5px outside the longest numeric labels. Keep crop
and tick alignment consistent. The user also reported rapid Ready/Loading status
flicker during Add Slide. Hold one Creating slide… status until its selected slide
and previews settle, then show Ready; expose failures promptly. This adds only
status coordination, not a delay, timed presentation effect or new integration.


## 54. Final 1.4 testing refinements — 2026-11-24

Use equal screen-space line widths for the selected-object bounding box and its
ruler edge/center projections, independent of paper-fit zoom. Follow the current
GNOME accent in light/dark appearance and when its value changes; keep snaps
visually distinguishable even when the accent matches their color (thicker dashed
lines). Editor guide styling remains transient and absent from frozen outputs.

When every slide object is assigned, omit empty add-object choosers and explain
that all objects are assigned. Removing an object/step restores the appropriate
choosers; assigned object names and video reveal choices remain visible.

Use symbolic play/pause icons for presenter timer controls, retaining descriptive
hover/accessibility labels for Start/Pause/Resume. Reserve enough label width for
hours without truncation. Verify the existing monotonic stopwatch across the
one-hour boundary and multiple hours using simulated elapsed times, including
subseconds, pause/resume, navigation and reset, plus a native one-hour display.
Do not wait an hour or alter the system clock. Existing implementation, offline
checks and normal commit/push authorization continue; stop for testing without
installation, publication, new integrations or beginning 1.5.


## 55. 1.5 authorization: owned assets and editable ZIP — 2026-11-24

User accepted 1.4 and requested 1.5 (R05/R04). Clarified: ZIP contains an EDITABLE
Lectern project and assets. HTML always includes its assets using the existing
Export HTML action. Compatibility is optional for ALL 1.x releases; do not add
migration work, and retain original files on unsupported/invalid Open.

Schema 11 adds asset source kind `owned`, a relative file directly inside
assets/owned/. Existing `project` and `external` sources remain live links.
Explicit Make project copy on selected media copies its validated source(s),
including both HTML and preview, keeping original files, asset/object IDs,
geometry, style, reveal order, shared references and branding unchanged. Make
project copies of all assets also includes the logo. Shared IDs update together,
as stated in confirmation. Unsaved documents must Save before this operation;
Cancel makes no copies. Prepare all inputs before writing files or applying one
atomic undoable source update. Undo restores links; Redo restores owned references.
Retain unreferenced copied files for history; no source deletion or garbage
collection. Surface missing/corrupt/oversized files with no partial document edit.
A failed disk operation may leave unreferenced copies, never a partially changed
deck or overwritten asset. Source details distinguish live links and project copies.

Save As copies owned files needed by the current document AND undo/redo history.
Relative live links still externalize toward their original location. Rename
moves the whole project as before. Existing-destination files are never overwritten
by asset collection: equal bytes can be reused, different data causes an error.
Same-project object copies reuse owned assets; cross-project clipboard remains
link-based (to the source project's file), shown as Linked with Make project copy
available. Clipboard never silently copies/embeds media.

Export project ZIP freezes referenced sources (including video, HTML/preview and
logo) into an independent schema-11 deck, with embedded designs, editable text,
notes and reveal groups. Prune unused asset metadata, rewrite every packaged source
to generated owned paths and retain current deck/geometry/history unchanged.
Includes private notes, stated in picker/README; archive output uses owner-only
permissions. Fonts remain named families, not bundled installed font files. HTML
sources must already be self-contained under existing offline rules; do not crawl
folders or execute HTML to collect dependencies. ZIP32 STORE needs no new crate
or executable; use normal external extraction then Open the extracted folder.
Archive import/direct ZIP editing is outside this scope. No blanket filesystem
access or retained portal grants are required by the extracted media paths.

Use existing source validation/limits (32 MiB figures/HTML/GIF, 512 MiB MP4/WebM)
with a 256 MiB aggregate copy/package source budget, bounded 8 MiB deck and existing
object limits. ZIP cannot replace project data, the owned store/history files, or
any current source. Freeze errors preserve prior output; final replacement uses
existing revision-aware atomic export I/O. HTML remains a single self-contained
file using its current control, media isolation, fonts, privacy and reveal rules;
PDF remains static. No new dependency, installation, publication, sandbox expansion
or later-roadmap implementation. Native checks remain generated, app-only, muted
and offline. Update guides/notes, validate/commit/push main, then stop for testing.


## 56. 1.5 testing refinements — 2026-11-24

The user requested these refinements after testing 1.5:
- ZIP has deck.json, README.txt and assets/ directly at archive root. Suggest
  <presentation title>.zip; extracting into a same-named folder produces
  Presentation Name/deck.json, without the confusing Lectern project wrapper.
  Open the extracted folder/deck.json; direct ZIP editing/import remains outside
  scope. Preserve data/asset limits, private notes disclosure and atomic output.
- Put slide reorder arrows in a fixed footer below the thumbnail scroll area,
  retaining sensitivity, keyboard/menu/drag alternatives, selection and undo.
- Add an HTML-only Reveal and interact choice alongside ordinary Reveal. Schema12
  adds interact:boolean (defaultfalse) per RevealObject, valid only for HTML.
  Video-only play remains separate. Forward reveal opens the existing opaque,
  offline iframe INSIDE that object's frame. Plain Reveal shows its companion.
  Close interaction, child Escape protocol, navigation/re-entry/jumps/exit dispose
  the frame; backward/jump entry and static companions never execute HTML. Native
  Escape still ends the complete session even with iframe focus. Grouped HTML
  activation can coexist with video play. Keep existing sandbox/CSP/source checks,
  no downloads/host bridge/storage/camera/mic/popups or auto/timed advancement.
- Snap dashes choose orange or blue whichever is further from the current GNOME
  accent RGB. Keep 3px dashed strokes distinct from 2px solid selection/projection
  strokes, with a 5px white outline for dark/busy backgrounds and existing label
  masks. Palette changes update chrome only, no object movement/history.
- Open the editable offline demo once on a new app profile. Persist a
  version-independent first-launch marker privately under Lectern's data folder.
  Existing Lectern data is evidence of prior use; those profiles stay blank.
  Explicit file opening wins, recording use without preparing a demo. New stays
  blank and Help can still reopen a fresh demo. No OS/desktop integration change.
  Preparation errors retain existing data and are reported. An old installation
  with no persistent Lectern data is indistinguishable from a genuinely new one;
  its first launch under this tracking scheme may show the demo once. No prior
  personal-data/history scanning is introduced to infer that missing state.

Retain the current 1.5 implementation/check/documentation/normal commit/push scope,
no install/publication/tag or 1.6 code. Native checks remain generated, isolated
profile roots under .cache, app-only and muted; never reset the user's profile.
All 1.x backward compatibility remains optional; no migration requirement.

## 57. Recorded 1.6 preferences ONLY — 2026-11-24

Do NOT begin 1.6 until a new request. The user wants custom themes AND templates
to support import, export, create and delete (not import alone). Built-in designs
remain distinct from custom designs; resolve how deletion affects the library
versus embedded deck definitions during 1.6 design. Backward compatibility is
unnecessary, consistent with the user's waiver for all 1.x versions.

Prefer a visual template editor: place/arrange built-in components from a library
on a representative template slide. Requested components: logo, department,
institution, roadmap, section indicator and slide number. Every component must be
optional; an all-off layout is valid. Reasonable additional built-in components
may include presentation title, footer text/date and dividers, to be finalized
when implementation is invoked. No custom/user-defined component mechanism is
needed. Template previews/editor should reflect the currently selected theme.
Keep themes, templates and authored slide content separate; future template
editing must not silently move existing authored objects. These are recorded
preferences, not implementation/dependency/download/integration authorization.


## 58. 1.5 GitHub release authorization — 2026-11-24

After requesting the 1.5 refinements, the user said: "Please continue. Make this
a release on github once finished". Finish validated 1.5 and publish GitHub
v1.5.0 with the matching Flatpak, prepared build source, notices/build identities
and checksums. Normal commits/pushes and creating this new release/tag are now
explicitly authorized; no force-push or alteration of previous releases/tags.
This overrides the prior 1.5 stop-before-publication gate. It does NOT request
installation, replacement of installed1.3.0, Flathub publication, new downloads,
new host integrations, signing-key setup, sandbox changes or 1.6 implementation.

Use existing pinned offline SDK/runtime/crates/Poppler inputs and the unchanged
finish-args. Export into a NEW unregistered local Flatpak repository rather than
retargeting the installed app's existing local origin. Verify native 1.5 behavior,
first-launch profiles under .cache, package/runtime ABI/data, identities, resources,
permissions and source/license/checksum matching. Uninstalled runtime checks are
appropriate; do not claim installed1.5 or real portal/hardware acceptance. Draft
upload/digest review then public release publication are within this request.
Preserve installed commit5e8e8edb…c1c9d89d and selected SVG65aebd94…c6a74.
Record results and any remaining recipient/manual checks in release docs/NOTES.


## 59. 1.6 invoked — visual design authoring — 2026-11-24

The user accepted 1.5 and explicitly requested starting 1.6 using their updated
ROADMAP preferences. This supersedes the planning-only gates in section 57 and
older notes; only R07/R06 is authorized. No 1.x compatibility requirement.

Provide native create, edit, import, export and delete controls for themes and
layouts. Editing creates a fresh custom revision, including when based on a
bundled default. Originals and other decks retain their independent definitions.
Draft Save returns to the selector; only parent Apply embeds/remembers drafts as
one document undo step. Cancel discards draft edits/imports. Personal-library
Delete is separately confirmed and immediate; it does not remove embedded deck
copies or participate in document history. Applying an embedded design remembers
it again. Library deletion checks the reviewed definition under the existing
writer lock; stale revisions cannot remove a concurrent writer's replacement.
Built-in designs cannot be deleted. JSON export retains the validated definition.

Themes expose all twelve named colors and Title/Heading/Body/Caption font, size
and color-role defaults, including explicit presentation-font inheritance. Use
existing native swatch/family controls and a representative live slide from the
current template with text/code/tasks/math and a complete named-color legend.
Template editing uses the current theme, real derived branding and exactly seven
fixed components: logo, institution, department, roadmap, section indicator,
slide number and divider. No additional component kinds without user approval.
Every component is independently optional; zero components is valid. Allow
selection, dragging, corner resizing, precise fractional geometry, font size and
named color role. Show/edit content area and future text/equation/media sizes and
roles. Existing authored objects are never moved/resized by template application.
Shared components remain derived from presentation branding/sections/slide order.

Visual templates use design version 2 with bounded, typed placements. At most one
of each fixed component; validated on-slide fractional rectangles, existing font
and color constraints and defaults fitting the content area. Existing bundled
and imported v1 layouts remain valid sources for custom copies; no migration
promise. No arbitrary components, code, HTML/CSS, URL/path bindings or downloads.
Same model/rendering serves editor, thumbnails, presentation and HTML/PDF export;
selection handles/content-area outlines are preview aids only. Keep portable
embedded definitions and existing isolated/muted/offline media/export rules.

Implement, check, document and normal commit/push main; then stop for user testing.
No 1.6 publication/tag/install, installed-app replacement, new dependency/download,
host integration, sandbox change or 1.7 work is authorized. Preserve all previous
releases and user assets, installed 1.3.0 and the user's roadmap wording/preferences.


## 60. 1.6 user testing refinements

The user requested refinements before release. Change the editor action to Save;
retain staged editor/parent Apply semantics. Show friendly names without internal
IDs, using small ordinal suffixes only to distinguish duplicate names. Remove
only the redundant color legend under the theme preview; retain all named swatches
and typography controls in the left panel.

Reuse the existing inspector's focus-only numeric wheel behavior in both design
editors. Unfocused wheel events scroll the panel; focused numeric fields retain
normal wheel editing. Blank-space clicks clear field focus. Verify real restricted
app-only wheel/click input as well as numeric controller state.

Template copies must preserve rendered source geometry, typography, justification
and classic roadmap styling, including borders and active backgrounds. Read the
trusted offline renderer's component measurements after bundled fonts settle for
legacy grouped templates; validate those measurements before storing a custom
revision. Retain derived branding, independent content and embedded definitions.
Preserve Academic's existing edge decoration as source styling (not a new library
component). Alignment, weight/tracking and fixed source colors are retained where
needed; role bindings stay explicit. Already placed custom templates copy directly.

The component properties panel follows selection. Show precise positioning,
width/height, applicable justification/vertical alignment, font size and foreground
color, plus an optional background surface and its color. Colors support explicit
roles or fixed hex. Hide inapplicable properties (e.g. logo font) and hide component
properties without a selection. Keep content area/new-object defaults in a separate
collapsed section. Preserve optional/all-off layouts, exact history, portability,
HTML/PDF and authored object geometry. No new component kinds are approved here.
Presentation title and Date are suggestions only, pending user approval.

Implement, test, document and normal commit/push, then stop for testing. This is
not a 1.6 release/tag/installation request. Preserve installed 1.3.0, published
1.5.0/earlier releases, assets, offline/native/muted and unchanged sandbox limits.
No additional dependencies/downloads, integrations, or later roadmap work.

## 61. Further 1.6 testing refinements and approved components

The user requested a destructive Delete action in the New/Edit/Export row, disabled
for bundled designs; main-view horizontal preview padding; unchanged-name custom
edits updating the existing design; removing Layout and new-object defaults from
the template editor; and larger color pickers with the chosen color visible.
Apply the edit rule consistently to custom themes/templates. Preserve their name
on opening Edit. An unchanged name retains ID and replaces only the reviewed
project/library definition; a changed name or bundled source creates a custom
copy. Use explicit expected-before changes under the library lock: reject stale
replacements, keep imports conflict-refusing, retain atomic writes and per-deck
embedded independence. Cancel discards updates, document Undo restores the deck
rather than the personal library. Remove the defaults UI, retaining stored defaults
for current/future object behavior. No existing objects move or gain history from
preview preferences. Preview padding reuses the existing stage geometry.

Follow-up user testing added dragging trails, inspector color/resizing, snapping,
and Title/Date. The user confirmed "Data" meant fixed Date. A further steering
message explicitly puts the inspector on the RIGHT, preview on the LEFT, mirroring
the main editing window without thumbnails. Use its sidebar color and GtkPaned
resize behavior. Keep preview guides and component geometry in one rendering
surface with complete frame replacement to avoid native/WebKit overlay trails;
verify bounds/node stability and inspect captures without claiming universal GPU
or physical-hardware acceptance. Component snapping defaults on, has a control,
uses the same paper/object edge/center targets, six-screen-pixel tolerance and
chosen nine-point reference behavior as the main editor; Alt-drag bypasses it.
Changing these preferences/reference does not change geometry or document history.

Approve exactly two additional fixed component kinds: Presentation title derives
from deck.title; Date derives from a bounded, user-entered presentation date in
branding settings. It is fixed text, not a clock or automatic date. Both are
optional, theme-aware, portable and derived in native/HTML/PDF. Expand the fixed
library to nine kinds, still at most one of each and all-off valid. No further
component kinds approved. All 1.x compatibility remains optional.

Color picker changes cover every use of the shared native control. Retain
GTK's normal chooser width and add modest monitor-bounded height so the custom
editor fits without scrolling. The user explicitly rejected the large popup and
extra header swatch; remove that swatch. Preserve selection/Cancel. Only process-
local native choosers are affected; no display settings or other applications.

Implement/test/document/normal commit/push, then stop for testing. No release,
tag, install, dependency/download, sandbox/integration expansion or 1.7 work.
Preserve installed 1.3.0, published 1.5.0/earlier releases and exact source assets.


Latest 1.6 steering also requires the same shared graphical rectangle/nine-point
reference control as the main inspector (not a dropdown), and pane surfaces that
extend through separate headers to the popup top edge. Save belongs at the left
of the right inspector header, uses the main Save's raised neutral styling, and
must not use suggested-action blue. These requests supersede intermediate popup
layout/color choices above; retain all other approved changes and testing gates.

## 62. Presentation backgrounds and template keyboard movement

The user approved presentation-specific background images (not reusable theme or
layout data). Put Choose/relink and Remove background in Template & branding,
alongside shared logo/date. Use validated local static PNG/JPEG/SVG/single-page
PDF assets, covering every slide and cropping to fit behind components/content.
Blank templates also show the background. Reuse linked/owned source behavior,
portable ZIP inclusion and frozen HTML/PDF images, without changing source files.
Apply/Remove are undoable; Cancel discards changes. Preserve images still used by
objects or the logo. Missing sources use existing source diagnostics; export must
fail rather than silently omit an unavailable selected background.

A focused template component accepts the main editor's unmodified arrow keys:
one slide unit per press, no snapping or size change. Keep template components
within the slide, retain input-field arrow behavior and modifier shortcuts, and
update properties/live preview. Save/Apply retains the existing draft/history
boundaries. All prior 1.6 validation/commit/push/testing limits remain; no install,
publication, new dependencies/downloads/integrations, sandbox or later work.

## 63. 1.6 accepted; 1.7 citations and final editor refinements

On2026-11-24 user accepted 1.6 testing and invoked1.7/R24. Explain ZIP rejection
with extraction/folder instructions. Add bounded editor-local Undo/Redo with
header icons and Ctrl+Z/Ctrl+Shift+Z; isolate it from document/library history,
group one drag, restore fields and preview, retain preference state and Cancel.
Make snap guides solid in both canvases, retaining contrasting colors/thickness.

Create → Citations manages one local BibTeX bibliography, linked or project-owned.
User confirmed automatic refresh for linked file changes and numbered default,
then requested named styles (APA/IEEE). Offer IEEE numbered by first use and APA
author–year with reference preview. Support \\cite{key1,key2} in prose outside
math/code. Preserve raw authored citation source and resolve consistently in
native views, thumbnails, presenter and frozen HTML/PDF. Missing keys are visible
in the editor and stop export with useful details. Parse bounded local data only;
never execute BibTeX/TeX, load network resources or add a parser dependency.

Keep a validated bibliography snapshot in the project for durable editing;
watch the selected source using existing asset mechanisms. Invalid/missing linked
sources retain last validated citations with an explicit source error and relink,
while export/ZIP require readable validated sources. Refresh changes rendering,
not authored objects/geometry or document history. Save captures current valid
bibliography metadata. Copies carry original bytes in assets/owned, detach from
the original, survive Save As/history and portable ZIP; originals remain intact.

Optionally generate one derived References slide, initially last, listing only
cited entries in the selected style. Preserve a stable slide ID; update references
as citations, source or style change. Generated content remains derived; ordinary
slide operations, cancellation and settings Apply/Undo stay validated/atomic.
Use the current theme/template and fit reference text into the slide; report
unfit reference lists rather than silently clipping output. No private notes or
uncited bibliography records in HTML/PDF. All 1.x compatibility remains optional.

Validate/document/normal commit/push main, then stop for testing. No1.7 release,
tag/install, dependency/download, integration/sandbox expansion or later work.

## 64. Accepted 1.7 refinements: bundled designs and current tutorial

On 2026-11-25 the user accepted 1.7 testing and requested renaming Academic to
Lectern, making it the default for empty decks, and using the exact app icon as
the default logo in templates and demo. Retain Blank. Lectern removes the separate
section indicator and includes derived Presentation Title and fixed Date. Keep
its bottom roadmap. Add a bundled Lectern · Top roadmap layout with Date/Title.
Use existing optional component kinds and keep existing authored geometry intact.
The internal academic ID remains an implementation identifier, not a UI name.
Default artwork uses its exact bundled app URI natively and embedded bytes in
exports, without a user-file link;
explicit custom logos still override it. Preserve original artwork/source assets.

Refresh the editable demo and README for current capabilities: visual design
management and local draft history, reference-aware snapping/Alt bypass, grouped
reveals, media/HTML interaction, source ownership/ZIP, citation link/copy/automatic
refresh and common IEEE/APA formatting with a cited-only References slide. Demo
examples stay self-contained, local, muted and safe to edit; bibliography is
fictional. Protect existing generated/demo source modifications using the existing
content-addressed directory and no-overwrite behavior. Add two discretionary
bundled themes, Midnight Plum and Warm Sand, with all semantic color/text roles.

Show invalid bibliography selection/source errors in native error red; clear
error styling on successful replacement/removal. Retain status text and Cancel.
Validate, document, normal commit/push, then stop for testing. No release/tag,
installation, new dependencies/downloads/integrations or sandbox expansion.

## 65. Final 1.7 navigation and chooser refinements

On 2026-11-25 the user accepted the refreshed designs/demo and requested that
arrow-key slide changes keep the selected thumbnail visible. Cover native
capture-key navigation and canvas previous/next requests. Scroll just enough to
reveal the row, including after allocation, without transferring focus or changing
objects, document data/history or text-entry/object-nudge keyboard behavior.

Theme/template drop-downs group built-ins first and customs afterward, separated
by one popup divider when custom entries exist. The divider is not a model item,
keyboard stop or design. Preserve design IDs, saved-definition collision policy,
custom selection, imported/edited/new/deleted catalog refresh and bundled Delete
protection. Changing presentation-only ordering must not rewrite saved definitions.
Use existing GTK APIs and no new dependencies or integrations. Validate/document,
normal commit/push, then stop for testing; no1.7 installation/release/tag/publication.

## 66. Explicit 1.7 GitHub release handoff

On 2026-11-25, while final1.7 checks were running, the user explicitly requested
creating the GitHub release and said they will manually install from GitHub and
run acceptance there. This supersedes the1.7 stop-before-publication gate, not
the no-agent-install boundary. Finish current validated changes/docs and normal
commit/push; freeze the exact source, prepare/build offline with existing inputs,
unchanged sandbox and a fresh unregistered export repo, verify packaged metadata,
uninstalled runtime/ABI, bundle import/commit/content and matching source/notices/
checksums, then publish v1.7.0 with explicit assets to the existing repository.
Preserve installed1.3.0, development app, user data/assets and all previous releases/
tags/repos. No Flatpak/runtime installation/update, Flathub publication, new
packages/downloads/integrations, remote, signing key or sandbox expansion. User
will perform installed-app/picker/hardware acceptance after publication.

## 67. v1.7.0 publication and manual acceptance handoff

Published GitHub Latest v1.7.0 on2026-12-05 under SPEC66. Source tag:
19372005f23048986960b99e77e42b1728bbbef4. Flatpak commit:
5edf4e29ec9d78fcbc32961a537e3375df33f5e268f21f213e4161d4a3f0fe94.
Bundle SHA256: dc181eebc0535f776a030c650f8761bf2962b0ddedbafe4914399038a655d99f.
Six uploaded assets and public SHA256 digests verified, matching prepared source/
vendor/archives/notices and unchanged sandbox. Existing offline inputs; current
installed GNOME51 SDK/runtime commits recorded in BUILD-INFO. Native/Rust and
uninstalled Platform/bundle checks recorded in NOTES; no installation performed.
The user will manually install/test from GitHub. Preserve every release/tag/asset,
user data and development app. No later-roadmap work, new dependencies/downloads,
integrations, sandbox expansion or agent installation authorized by publication.

## 68. Version 1.8 — appearance-first PowerPoint export (2026-12-05)

The user accepted 1.7 and explicitly requested `.pptx` export as the final new
feature for now. Confirmed: ordinary content need not be editable; match Lectern's
appearance, preserve reveal steps, keep videos embedded. Interactive HTML may be
flattened or linked; use its authored static companion, without executing HTML.

Add menu → Export PowerPoint and a local `.pptx` picker. Freeze validated sources
before rendering; preserve text, math, citations, figures, themes, templates and
backgrounds as raster appearance layers. Keep source stacking order and source
slide count. Translate grouped reveal steps into click-driven instant whole-object
entrances; no fades, motion, transitions or timed slide advances. Use native
embedded original MP4/WebM media with source poster, contained geometry, mute/loop
settings, click playback and reveal-and-play timing. GIFs remain embedded animated
pictures. Recipient PowerPoint media/animation support requires manual testing;
no transcoding, codec installation or new dependency is authorized.

Preserve document/history/selection, private notes, source files and earlier
releases. Export no private notes, raw bibliography, interactive HTML code or
linked-source paths. Validate destination separately from project/source assets;
write atomically and preserve previous output on failure/cancel. Bound layers,
raster dimensions, source memory and package size. Reuse existing frozen offline
WebKit rendering and ZIP support. No document schema/migration requirement.

Implement/check/document/normal commit/push, then stop for user testing. Do not
install, publish/tag 1.8, add dependencies/downloads/integrations, change sandbox
permissions or begin another feature. The 1.7 publication authorization applied
to 1.7 only. See docs/POWERPOINT.md for behavior and reproducible checks.

## 69. Final 1.8 video placement and explicit release request (2026-12-05)

User accepted the PowerPoint feature and requested a per-video choice between
Full screen (default) and On slide in both native presentation mode and exported
HTML. Apply it consistently to click-to-play and reveal-and-play, preserving
mute/loop settings and whole-presentation native Escape. Full screen fills the
audience/browser viewport, without another display integration. On slide keeps
the authored frame and stacking. Next advance, slide changes, close and teardown
stop playback; backward entry does not automatically play. Editor previews remain
unchanged. PowerPoint retains native embedded in-slide videos. Persist placement
as ordinary undoable video metadata, with no geometry changes; clipboard, project
copies and project ZIPs preserve it. Missing placement defaults to Full screen.

Refresh the editable demo, README and offline Help/authoring kit for current
PowerPoint and playback behavior. The user explicitly requests the GitHub1.8.0
release after this change and checks; this supersedes SPEC68's publication gate.
Normal commit/push, freeze exact validated source, prepare/package with existing
offline inputs in a fresh unregistered repo, verify uninstalled Platform ABI/data,
bundle commit/content and matching prepared source/notices/checksums, then publish
to the existing GitHub repo. No agent installation/update, downloads, dependencies,
integrations, sandbox change, Flathub publication or additional feature work.
Preserve every previous release/tag/asset, user data and exact app artwork.

Final menu steering while release preparation was in progress: group HTML, PDF,
.pptx and Project ZIP under one Export submenu in the three-line menu; label the
PowerPoint entry exactly .pptx. Preserve existing actions/accelerators. Revalidate
and freeze a fresh source for release; do not publish the earlier snapshot.

Final label correction: Export submenu entries are HTML, PDF, PPTX and ZIP.
This supersedes the earlier .pptx / Project ZIP menu labels only.

## 70. v1.8.0 published (2026-12-05)

Published GitHub Latest v1.8.0 under SPEC69 and the user's reiterated release
request. Final Export menu labels are HTML, PDF, PPTX and ZIP. Frozen source tag:
a02e66fd7630bdc73e6718e21bad0af70b431001. Flatpak commit:
828484309edce8b8e471190a5639592a077e55f8aa6196b4b93645976d2376dd.
Bundle SHA256: f60c9655a304ad825edabe9d252ff2d92ee05001ac0adec286e8383999d71ea3.
Six explicit artifacts include matching prepared source/vendor/notices, build
identities, install guide, release notes and checksums. Public server digests,
exact source tag, independent bundle import/fsck/content, unchanged sandbox and
uninstalled Platform run passed. No agent installation/update occurred. Prior
releases/tags/assets and user data were retained. Stop here; the user anticipates
no additional features for now. Future work requires a new request.

## 71. PDF presentation quality and startup (2026-12-26)

The user authorized the first post-1.8 maintenance milestone. Preserve the
resolution of linked and project-owned single-page PDF figures when presenting,
especially labels over photographs when slightly reduced. Investigate slow
startup with media-heavy decks. Keep original assets intact and offline.

Use Poppler's printing renderer on the existing Cairo SVG surface for frozen
views. Preserve vector paths and original JPEG data where supported. Cairo may
still rasterize unsupported effects. The editor retains its bounded PNG preview.
Do not pass active PDF content to WebKit. Keep single-page, size and resource
checks. Avoid discarded PDF previews and redundant media work during startup.
Reuse editor video posters only for the matching asset and file revision, while
freezing the current playback bytes. Preserve notes privacy and media behavior.

Check both supplied examples locally. Commit only synthetic test material.
Stop for manual testing before further milestones, packaging or installation.

## 72. PDF transparency follow-up (2026-12-26)

The user confirmed faster presentation startup/navigation and better label
quality, then reported jagged edges on a PDF containing masked raster images.
Preserve the vector path from §71. For matching single-use RGB images and
aligned grayscale soft masks in Cairo's generated SVG, combine color and
opacity at native image resolution before WebKit scales them. Preserve the
original SVG for unsupported mask forms or excessive processing costs.
Test wide and tall figures at different sizes, keeping research files local.
The existing manual testing gate and installation/release boundaries remain.

## 73. Milestone 4 and GitHub v1.8.1 (2026-12-26)

User accepted the PDF fixes, requested the previously planned fourth milestone
next, and explicitly requested a small GitHub update immediately afterward.
Replace modal notes editing with a collapsible native text panel above the
status bar. Keep the slide visible, refit the canvas, allow dragging the divider,
remember the height for the session and follow slide selection. Use the existing
header/menu shortcut. Update private notes as the user types with grouped
document history, existing limits and normal project Save. Preserve schema 13,
editable ZIP notes and exclusion from public views and exports.

Include both PDF fixes and the notes panel in 1.8.1. Validate, commit and push,
package from frozen source offline, check the uninstalled runtime and matching
source, notices and bundle, then publish the GitHub release. The user handles
installation. No other milestones, downloads, new permissions or dependencies.

## 74. v1.8.1 published (2026-12-26)

GitHub Latest v1.8.1 is live at source 165956b6a311935b1ae1e0bb291d100f2adffa40.
Verified all six assets and uninstalled Flatpak as recorded in NOTES.md.
The user will update manually. Other planned milestones remain pending.

## 75. R26 startup project chooser (2026-12-26)

User requested the startup chooser with recent projects, Open and New. Keep
the one-time demo on a fresh profile. On subsequent unqualified launches,
present the chooser. Direct project opens take priority. New or dismissing the
chooser enters an empty editor. Open uses the regular project folder picker.
Canceling the picker or failing to load a project returns to the chooser.

Keep ten most recently opened or saved project titles and folder paths in
the local profile only. Update on successful use, retain both copies for Save
As and retire the prior path on rename. The remove action forgets a shortcut
without changing files or grants. No scanning projects at startup. Preserve
normal validation and permissions. No R25, release, installation or later work.

## 76. Milestone 3 and 1.8.2 release (2026-12-26)

Cut Object and Ctrl+X use Lectern's existing object clipboard formats. Remove
the selected object only after a successful clipboard write. Cut and paste
are separate undo steps. Undo cut restores the original ID and reveal order.
Keep text editing shortcuts local to text editors.

In template drafts, replace the inclusion checkbox with Add component or a
destructive Delete component button. Delete on a focused preview removes only
the selected component. Retain local undo/redo and restore removed placement
and styling on re-add within that draft. Preserve branding data and assets.

User requests GitHub publication after validation, superseding the preceding
release boundary. Ship the startup chooser and these changes as 1.8.2 with
matching source, notices, bundle and checksums. No installation, new
dependencies or permission changes. Leave R25 and other milestones pending.

## 77. v1.8.2 published (2026-12-26)

GitHub Latest v1.8.2 at 0a1c19e6be894c4c26eaeb3ae26bb25ee8c97ea2.
Flatpak 71e04636185af6222113fe3ed6b8e92c77691a2b6c683b025831507a99539aa9.
Six assets verified. Permissions and schema unchanged. No installation.

## 78. Windowed audience updates and screen sharing (2026-12-29)

User reported a stale audience view when navigating from the private console
while sharing the audience window over Zoom. Keep the windowed audience
painting as slides and reveals change without taking focus. Use a borderless,
nonmodal window above the console, with a stable sharing title, top drag area,
edge resizing and no presenter notes. Release the stacking relationship in
fullscreen. Retain Escape, playback, editor restoration and separate-output
behavior. No meeting integration, new permission, installation or publication.
