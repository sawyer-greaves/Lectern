# Lectern: create, explore, share

Lectern works offline. Your presentation contains editable text, equations and
links to local media. Use Help > Open demo presentation for an editable tour.
Opening it asks about unsaved work first. Save makes your own copy; the original
demo can always be opened again from Help.

## Make your first presentation

1. The very first launch of a new Lectern profile opens the editable demo. On later launches, choose a recent project, **Open** a project folder or select **New** for an empty deck. Opening a project directly skips this chooser. The ten most recent projects you open or save are listed in this profile. Use the × beside a project to remove the shortcut. Its files stay in place. If a folder moved or access expired, choose **Open** to locate it again. Menu → New Presentation (Ctrl+N) starts an empty deck with the Lectern template. Add Slide creates another page.
2. Under Create > Add Object, choose Rich text, Figure, Video / animated GIF or Interactive HTML.
3. Select an object to edit its properties. Double-click text to type directly.
4. Save (Ctrl+S) creates a named project folder containing deck.json. Reopen that
   folder with Open. Use the Save arrow → Save As (Ctrl+Shift+S) for another
   project; Rename changes its name.
5. Export HTML for an offline presentation with media playback; export PDF for
   still pages. Exports freeze media/fonts/math and do not need the source project.

## Text, layout and history

Use **bold**, *italic*, `code`, - bullets, - [ ] tasks and - [x] completed tasks.
Task boxes are drawn, not clickable controls: edit their Markdown to change them.
Only the active Markdown span reveals its syntax. Inline math uses single dollars,
like $x^2$. Arrow into it to edit the LaTeX. Code keeps dollar signs literal.

Drag a selected object or its resize handle. Shift preserves text/equation box
proportions; figures/videos preserve proportions automatically. Numeric Width and
Height remain independent. X/Y describe the selected reference point (center
by default) as slide fractions. Objects may extend
outside the slide within bounded coordinates. The object dropdown under Edit
selects even fully off-slide objects; adjust X/Y to bring them back. Moving or
selecting outside the paper never changes zoom. The selected-object type label
is flat; no Show all objects or Bring onto slide controls are provided.

Canvas → Snap to objects and slide starts enabled and aligns the selected reference
point to slide or other-object edges/centers during dragging. Orange guides show
matches within six screen pixels. Hold Alt to bypass. Numeric edits, resizing
and arrow nudges stay exact. Changing these options never moves objects.
The pasteboard extends one slide beyond each edge; the entire object must fit
there. Output, thumbnails and presenting clip at the paper, hiding off-slide
objects. HTML still contains their rendered source under that clipping.

Plain arrows nudge a selected object one slide unit. In text/fields they move the
caret. Without selection they navigate slides; Page Up/Down also navigate.
Typed properties commit on Enter or focus loss; +/- steppers act immediately.
Escape or a blank inspector click commits and leaves a field, retaining selection
and scroll. An unfocused numeric field does not change when you scroll over it.

Arrange controls stacking. Ctrl+X cuts, Ctrl+C copies and Ctrl+V pastes the
selected object. In a text field these shortcuts work on text. Undo/Redo restore edits, geometry, stacking
and design selection. Drag thumbnails or use their menu to duplicate/delete.

## Mathematics and media

Rich text combines prose, code and equations in one object. The Math menu beside
Bold/Code inserts inline math or a display equation. Display equations use `$$`
on separate lines around the LaTeX; multiple lines are aligned automatically
unless you supply a LaTeX environment. Double-click to edit them on the slide.
Background adds the theme panel; Code font chooses this object's monospace family.

Use triple-backtick fences on separate lines for multiline code. Code is literal
and never executes. Indent bullet/task source by two spaces for each nested level
(up to eight). While editing on the slide, Tab indents and Shift+Tab outdents;
inside code Tab inserts a literal tab. Ctrl+Tab or Ctrl+Enter finishes editing,
and Escape cancels the whole session. Formatting, alignment, Finish and Cancel
are native controls above the inspector; the floating buttons are removed.
Ctrl+M inserts inline math; Ctrl+Shift+M inserts a display equation.
Math macros belong to the presentation: Defaults > Math macros takes one
backslash-name = definition per line, for example \myVector = \mathbf{#1}.
Use a unique name; KaTeX already includes commands such as \R. Invalid equations
stay editable and display a useful error; fix them before exporting.

Figures link local PNG, JPEG, SVG or single-page PDF files. A changed source
refreshes without moving its box. Relink repairs a missing source; Fit box to
image removes padding. Multipage PDF is rejected. SVG must be self-contained.

Video links MP4/M4V, GIF or WebM. Slides show a still poster. Hover or Tab-focus
the upper-edge Preview action, then activate it to play; Close/Escape returns to editing. MP4/WebM support controls, mute and
loop. GIF uses its source timing. Preview is explicit and stops when closed.
HTML exports play frozen media; PDF uses still posters.

Keep linked media available after saving. Save As retains the original sources;
it does not collect them. External source files are not copied automatically.
Demo sources live in Lectern's private app-data demo folder, not the source repo.

Create groups Add Slide, Add Object, Math macros and Sections. Edit starts
with Assign Section, followed by selected-object controls.

## Position and source controls

Choose a corner, edge midpoint or center on the centered Reference point rectangle
above X/Y. The selected point is highlighted. Switching it changes the displayed
coordinates without moving the object. X/Y are slide fractions: center 0.5/0.5,
top-left 0/0 or bottom-right 1/1. Width/Height stay independent and size-only edits
retain the top-left. Pending valid fields commit before a reference change;
correct invalid fields before switching. The reference is per-window UI state.

Linked objects show Linked, Loading or Source unavailable. Source details opens
their full paths and error details; Relink and Fit stay in the main panel. HTML
lists its source and static preview separately. Presenter notes is a normal
header button beside Present.

## Interactive HTML figures

Add Object → Interactive HTML links a self-contained UTF-8 HTML file, then asks
for a static companion (PNG/JPEG/SVG/single-page PDF). All scripts/data/fonts must
be embedded; CDN/local sibling resources, live Python and servers do not work.
Use Plotly's write_html with include_plotlyjs=True, or inline your mpld3 and D3
libraries. No dependencies are downloaded automatically.

Editing, thumbnails, next-slide preview and PDF show the authored companion.
Hover the object or Tab-focus to reveal its upper-edge Interact action. Activate
it, or use Interact with HTML in the inspector, to run its JavaScript in a separate isolated native window. Escape/Close returns to the
editor. Audience/standalone HTML actions also appear on hover or keyboard focus;
PDFs show only static companions/posters. Hover never activates media. Notes stay private.
In app presentation, Escape ends the whole mode. Advance from the console to
close interaction and change slides. Relink HTML + preview chooses both sources
as one edit; source replacements apply on the next interaction.

The sandbox restricts access to parent/editor data, files, network, storage,
popups and downloads. Only activate source HTML you trust; browser scripts can
still consume resources. Verify your plot's interactions before presenting.
HTML is capped at 32 MiB; existing figure/export limits apply. Save/reopen retains
links, not live state, so keep both source files available.

## Presenter notes and presenting

Click Presenter notes in the top bar beside Present, or use the presentation menu's
Presenter notes (Ctrl+Shift+N), for the current slide.
Drag the divider above the notes to resize the panel. The panel follows the
selected slide. Use the down arrow to hide it. Typing updates the project and
nearby edits undo together. Save writes the changes to disk. Notes are plain text,
private to the native console, and omitted from thumbnails, copied objects,
audience/next-preview documents, HTML and PDF. Duplicate slide copies its notes.

The header Present button or F5 opens setup from the first slide. Its dropdown
offers From first slide and From current slide; Shift+F5 also uses the current
slide. Choose separate audience and private console displays. Lectern prefers an
external audience output when identifiable and requests fullscreen on the two
chosen outputs, even when the editor started on the audience screen.
On one screen choose **Windowed (screen sharing or rehearsal)**. Share only
**Lectern · Audience presentation** and check the preview for privacy.
The borderless slides stay above the console while you navigate from your
notes. Drag near the top center to move the window or drag an edge to resize.
Leave it visible. Mirroring your screen can expose the notes.

The existing window becomes the console with notes and next-slide preview. Use
Previous/Next, arrows, PgUp/PgDn, Space and Home/End. The play icon starts timing;
otherwise the first forward move starts it. Pause/play icons retain elapsed time;
Reset stops at zero. Moving slides while paused does not resume the stopwatch.

Escape always ends the whole presentation from either view, including during
media playback. End presentation and closing either view also return to the
original editor state. Starting/ending and timing do not edit the deck. Fix
missing sources, invalid math or unavailable fonts if preparation reports them.
A display layout change ends the session; choose screens again and restart.

## About Lectern

Presentation menu → About Lectern explains the app's purpose and its 100%
AI-generated application code and documentation, with human direction and
testing. Its GitHub repository link opens the project when you choose it; the
dialog itself works offline. A private repository requires GitHub access.

## Themes, templates and text styles

Themes provide colors and named text defaults. Lectern Light and Lectern Dark
are built in. The native app's light/dark chrome is independent of slide colors.

Select a text object and choose Theme text style: Title, Heading, Body or Caption.
These supply color, font and size without moving or resizing the box. A null
font_family means the presentation's default font. Bound properties follow the
selected theme. Manual changes override only the changed properties. Reset style
overrides reapplies the whole named style; Custom detaches it at its current
appearance. Bold/italic/alignment stay independent. Check content fits its box.

Existing objects keep their stored colors/fonts until you opt in. Fixed #rrggbb
colors remain fixed; role:ink or role:accent follows the selected theme's color.
Use the native color controls to choose Theme · Ink, Accent or any of the twelve
named roles alongside the custom swatch. Theme choices follow the selected theme;
Custom freezes the current color. Matching hex values never create a binding.
Text style · inherited identifies a named style's color. Choosing a role overrides
only color; Use text style color restores that inheritance, retaining font/size
overrides. These controls apply to text and equation foregrounds; equation
backgrounds retain their theme behavior.

A presentation font applies to text without a named font override. An explicitly
named font in a theme style takes precedence while that property remains bound.
Cross-project paste freezes the source's resolved text appearance.

Templates own geometry, initial new-object defaults and shared components.
Changing a template leaves existing objects in place. Lectern is the default:
shared app-icon logo, institution, department, presentation title, fixed date,
numbering and a bottom section roadmap, without a separate section indicator.
Lectern · Top roadmap places the roadmap above the header. Blank hides decorations.
Create > Sections orders/names sections; Edit > Assign Section assigns a slide.
Changing a shared logo updates every applicable slide. None are repeated editable
objects. Custom templates can reposition these components and choose new-object
sizes. Named text styles override template initial typography only when selected.

Apply in a theme/template dialog also remembers imported/selected custom designs
in your personal library for future presentations and app restarts. Save embeds
the definitions used by the project, independently of that library and the
original imported JSON. Cancel does not remember new imports. Undo changes the
presentation, not the personal library. Open older saved projects and Apply their
custom design once to add it to the new library. Conflicting IDs are never replaced
silently: change the imported file's ID to keep both definitions.

## Create your own theme or template (authoring kit)

Save the authoring kit from Help. It contains this guide, palette.starter.json
and template.starter.json. Edit copies or send all three to an AI. The starters
are complete importable files. Theme files keep kind "palette" for compatibility.

Theme version 2: format "lectern-design", version 2, kind "palette". Keep the
starter's twelve color roles and four text_styles (title, heading, body, caption).
Each text style has font_family (null or a family name), font_size (4–512 slide
units) and color_role (one of the twelve keys). Fonts must already be installed;
font names do not install/download fonts. Missing fonts may fall back in the
editor and prevent portable export until corrected. Version-1 color-only palettes
still import and use Lectern's standard named text defaults.

Colors: paper, ink, muted, accent, divider, surface, surface_border, code_surface,
code_border, task_border, task_fill, task_mark. Use #rrggbb only; check text on
paper/surface/code_surface and task_mark on task_fill for contrast. Retain labels
and roadmap emphasis so meaning does not depend on color alone.

Template version 1: format "lectern-design", version 1, kind "template". Keep
16:9 / 1280x720, fractional-top-left coordinates and fixed semantic binding names.
Rect x/y is the top-left corner, followed by width/height. Rects must fit within
[0,1] and sizes must be at least .01. Font sizes are 4–512. Logo size is in slide
fractions, at least .001, within header height and half its width. New-object
width/height and media maximum boxes must fit inside content_area. Media uses
contain fitting and preserve_aspect true. Keep role references rather than hex
colors in templates. Shared names/sections/numbers come from the deck bindings.

Both: use a new lowercase-letter/digit/hyphen ID (1–64 characters), a short name
and plain description. Do not use built-in IDs blank, academic, lectern-default
or lectern-dark. Keep each JSON under 64 KiB; no extra fields, scripts, CSS, HTML,
expressions, URLs, remote resources or asset/font paths. The importer validates
all fields and rejects conflicts without changing the current presentation.
Up to 32 palettes/themes and 32 templates fit each project/personal library.

AI prompt for a theme:
"Read the attached Lectern guide and palette starter. Make a version-2 theme for
[describe appearance]. Keep all twelve colors and four text styles. Choose clear
contrasts and [installed font names or null for presentation font]. Change ID,
name and description. Return one complete JSON, no code/URLs, plus contrast notes."

AI prompt for a template:
"Read the attached guide and template starter. Make a version-1 template with
[describe header, logo, roadmap, footer, content area and new-object sizes]. Keep
all fixed bindings and supported fields; use palette role references and on-slide
bounds. Return one complete JSON and a short long-label/overlap checklist."

Import through Defaults > Theme or Template & branding and Apply. Check both
new and existing objects, long labels, media proportions, Undo/Redo, save/reopen
and HTML/PDF. Revisions need a new ID if their definition differs from a saved
library entry. Keep original files and backups. Graphical theme/template editing
and PowerPoint theme/template import are not available.


## Version 1.4: reveal steps and fonts

Edit → Assign reveal order uses the Sections-style ↑/↓/− row controls. Choose an
object to add a step, or add objects to an existing step to reveal them together.
Video objects offer Reveal or Reveal and play at their saved Playback size. Playback
stops on the next advance; backward/jump entry never starts it. HTML offers
Reveal or Reveal and interact, opening its isolated iframe in the object frame
only on that forward reveal. Navigation stops interaction; other entries stay static. Apply is one history step; Cancel discards the whole draft.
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


## Project-owned assets and portable ZIP (1.5)

Media starts linked. Select media and choose Make project copy to stop following
its original files; HTML copies its source and preview together. Shared sources
update together. Save an unsaved project first when prompted. Originals are kept;
Cancel changes nothing. Undo restores links and Redo restores project copies.
Presentation menu → Make project copies of all assets also includes the logo.
Source details identifies Project copy versus Linked. Relink can choose a new
live source again. Save As copies owned files, including files needed by history;
live links continue following their original files. Copied files are retained
for Undo/Redo and are not automatically deleted. Cross-project clipboard paste
still creates links; use Make project copy to own those sources in the destination.

Presentation menu → Export project ZIP makes an editable copy with referenced
assets, embedded designs, reveal groups and PRIVATE PRESENTER NOTES. Extract the
whole ZIP into a folder named for the presentation, then Open that folder. deck.json and assets/ are at ZIP root; there is no extra wrapper directory. It does not save/change the
current project or detach its live links. Fonts are named, not bundled; the
recipient may need matching installed fonts. HTML sources need to be self-contained
under the existing offline interaction rules. Nothing is downloaded or activated
by packaging. Missing/invalid files prevent packaging and preserve existing output.
Copies/packages allow 256 MiB of total sources, with existing per-format limits.
On a failed copy, some unreferenced files may remain; originals and deck data are
preserved. Retain them for history; there is no automatic cleanup in 1.5.

Export HTML continues to embed assets in one standalone file using its existing
button, without presenter notes. Export PDF remains static. No separate HTML ZIP
option or direct ZIP editing/import is needed. This development version does not
guarantee compatibility with previous 1.x projects. Keep originals.


Slide reorder arrows are fixed at the bottom of the thumbnail panel. Snap guides
choose a blue/orange hue contrasting with the current GNOME accent, with thicker
dashes and a light outline. These preferences never move objects or add history.
First-launch state is remembered per profile across version updates; existing
Lectern data counts as prior use. Help can reopen the demo whenever you want.


## Visual themes and templates (1.6)

Defaults → Theme / Template now provides New, Edit, Import, Export and Delete
from library. Edit updates a custom design when its name is unchanged; renaming or using a
bundled default creates a custom copy. Save returns to the selector; Apply uses/remembers it as
one document undo step. Cancel discards draft work. Each presentation retains
its own embedded definitions. Confirmed library deletion is immediate, preserves
open/saved decks and is independent of document Undo or parent Cancel. Applying
an embedded design remembers it again. Built-in designs stay available.

Theme drafts expose twelve color swatches and the four named text styles, with
explicit presentation-font inheritance. Preview uses the current template and
sample rich text/code/tasks/math; named color swatches remain in the right inspector. Template drafts
use the current theme and a fixed optional library: logo, institution, department,
roadmap, section indicator, slide number, divider, Presentation title and fixed Date.
Choose **Add component** to place it. To remove it, select it and click the red
**Delete component** button or press Delete with the preview focused. Undo restores
it. Adding it again in the same draft also restores its position and styling.
Drag components, resize with the lower-right handle or edit fractional X/Y/Width/Height.
Set component font sizes, roles, justification and optional surfaces. An all-off
layout is valid. Existing authored objects never move/resize on template Apply.
Preview-only outlines/handles never appear in presentation or HTML/PDF export.
JSON export/import and project/ZIP embedding preserve the validated definitions;
no custom code, extra components, downloads or new font installation is involved.


Design selectors display friendly names; duplicate names get short number suffixes.
Template properties follow the selected component, with justification, vertical
alignment, foreground and optional background surface colors. Inapplicable fields
are hidden. The old layout/new-object-defaults form is removed.
Copies retain source typography/alignment and classic roadmap appearance. Numeric
wheel editing requires focus; blank-space clicks clear it and restore scrolling.


Design editors mirror the main view: preview left, contrasting resizable inspector
right, without thumbnails. Position reference and snapping controls align components
to paper/object edges and centers; Alt bypasses snapping. Title uses the presentation
name, and Date uses the fixed Presentation date in branding settings. All nine kinds
are optional. Native color choosers keep their normal width and modest extra height, with no
added header swatch. Custom updates preserve other decks' embedded versions
and reject conflicting library writes. See the design editor guide for acceptance.

The design inspector surface extends through its own header. Save is a raised
neutral button at the left of that header. The shared graphical nine-point
selector matches the main editor and does not move objects when changed.

In Template & branding, Choose / relink background sets an image for every slide,
including Blank. It crops to fill behind content. Remove background clears it;
Apply and Undo work normally. Backgrounds belong to this presentation, not the
reusable theme/template. Portable ZIP and HTML/PDF include the image. In the
visual template editor, click a component and use arrow keys for one-unit moves.

**Citations** in Create links a local BibTeX file or keeps a project copy. Use
`\cite{key}` or `\cite{key1,key2}` in ordinary text outside math/code. Choose IEEE
(numbered) or APA 7 (author–year), search/preview entries, and optionally generate
a References slide with only cited entries. Linked sources refresh automatically;
use Choose / relink for source errors. See [citations](CITATIONS.md) for ownership,
formatting limits, history, export and testing details. Theme/template editors
also have their own Undo/Redo buttons and Ctrl+Z/Ctrl+Shift+Z.

Keyboard slide navigation keeps the selected thumbnail in view without moving
focus away from the current control. Text-entry arrows and selected-object nudging
retain their editing behavior. Theme/template lists show built-ins first and
custom designs below a divider; the line is not a selectable design.


## Export PowerPoint

Choose Export → PPTX in the presentation menu and save a `.pptx` file.
Slides keep their appearance, object stacking and click-driven reveal groups.
Text, math, citations and figures become images; they are not individually
editable. Interactive HTML uses its authored static companion. MP4/WebM videos
are embedded with their posters and playback settings; GIFs are animated pictures.
Reveal-and-play video starts with its reveal step and stops at the next step.
PowerPoint version and available codecs affect playback; MP4 with H.264/AAC is
the most portable choice. Check the file in the recipient's PowerPoint before
presenting. Presenter notes and source paths are excluded. Export does not alter
the editable project. Keep that project or a project ZIP for future editing.


## Video playback size

Select a video and choose Playback size → Full screen (default) or On slide.
Lectern presentation mode and exported HTML respect the same per-video choice,
for both Play and reveal-and-play. Full screen fills the audience/browser area;
On slide keeps the video in its authored box with the other objects visible.
Hover or focus exposes playback/close controls. Close video or advance to stop;
HTML Escape stops media, while native Escape ends the whole presentation.
Changing playback size is undoable and never moves/resizes the object. Project
copies, clipboard and editable ZIPs preserve it. Editor previews keep their large
preview; PDF uses a still, and PowerPoint keeps embedded in-slide media.

For structured authoring, video playback metadata uses
`"playback":{"looping":false,"muted":true,"placement":"slide"}`.
Placement values are `fullscreen` (default) or `slide`; do not encode live player
state. The inspector edits this metadata through the normal document history.
