# Standalone HTML and PDF export

Use the presentation menu → **Export HTML…** or **Export PDF…**. Choose a local
`.html` or `.pdf` file. Existing output replacement uses the native save chooser's
confirmation; a destination changed during export is refused. A failed export
preserves previous output. Export does not save or alter the project, its live
links, geometry, selection, saved state or undo history. Finish in-place text
editing before exporting. Pending inspector values commit on focus loss first.

Each export freezes validated deck content, referenced source files and font
faces before rendering. HTML and PDF use the same snapshot and shared slide
renderer. Separate export actions freeze the state at the time each runs; keep
sources unchanged between those actions when creating a matching pair. The app
uses a separate ephemeral WebKit renderer, with no editor bridge or external
file/network access. No new server or desktop browser login is needed.

## Portable output

The HTML is one self-contained file: styles, trusted scripts, KaTeX and its fonts,
presentation fonts, figures, posters and video bytes are embedded. Move it outside
the project and open it directly in a browser. Arrow keys, Space, Page Up/Down,
Home/End and Previous/Next navigate. Move the pointer to the bottom center or
Tab into the controls to reveal the toolbar; it stays hidden during keyboard-only
presentation so it does not cover the slide footer. Fullscreen uses the browser's normal control.
Play video/GIF opens a temporary local preview; Close/Escape returns to the slide.
Navigation closes playback. Video starts explicitly, retains the saved mute/loop
settings and has browser controls; GIF uses its own timing/repetition. Codec
support depends on the viewing browser. No sound-output check is automated.

PDF has one exact slide per page, no margins, browser headers or footers. Default
1280×720 slides produce 960×540 point pages (16:9). Backgrounds and template
branding, ordered sections/roadmap, numbering, object stacking, font styles,
alignment and math use the shared renderer. Video/GIF use first-frame posters;
PDF contains no playable media. Editor selection, rulers, projection guides,
resize handles and viewer controls stay out of printed pages.

Original raster resolution is retained. SVG and single-page PDF figures/logos
are rendered by native libraries into self-contained vector SVG with native
paths and embedded raster components. Original SVG markup/scripts/external
references never enter the exported page. As in the editor, SVG must be
self-contained; references to separate files have no base URI. PDF figure paper
remains white. Rendering effects may internally rasterize in Cairo/WebKit.

The HTML snapshot embeds installed OpenType/TrueType faces and required glyph
fallback faces in full, including normal/bold/italic variants and variable font weight ranges.
KaTeX fonts are bundled separately. PDF contains the print backend’s glyph
subsets/outlines from that snapshot. Missing fonts, unsupported font collections,
restricted outline embedding flags or unsupported glyphs produce an error rather
than silently dropping portable typography. Choose an installed embeddable font
to recover. Exporting does not add font files to the saved deck.

## Errors and bounds

Missing, corrupt or changing linked sources block export with a useful message;
restore/relink them and retry. Invalid equations block export after bounded KaTeX
rendering; correct the source/macros in the editor. No placeholder-only deck is
silently accepted. Relative asset paths resolve against the current project;
source paths are not written into the output. Referenced sources and the project
deck cannot be chosen as export destinations, including parent-path aliases.

Existing per-source figure/video limits apply. Additional portable-export budgets:
128 MiB combined source media, 192 MiB frozen vector/media data, 64 MiB font CSS, at most 32 font families / 32
fallback faces per style, and 256 MiB final HTML. Large clips should be shortened
or compressed outside Lectern before linking. Sources are read/decoded off the
GTK thread with revision checks. Print/load readiness has bounded waits; retry a
failed operation after correcting its reported cause. No dependency download or
permission expansion is an automatic recovery step.

## Inspector focus

Escape inside the inspector leaves the editing field. Clicking a blank area or
noninteractive label/gap in the inspector does the same. Typed values commit
using the existing focus-loss behavior; the object stays selected. Native field
clicks, +/- steppers, text selection, buttons and dropdowns retain their behavior.
After leaving a numeric field, wheel input scrolls the panel again.

## Manual acceptance

Build/check offline, close older instances and launch through the approved native
workflow:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
./target/debug/lectern
```

1. Type a numeric property, then Escape: expect a committed value, retained
   selection and inactive wheel adjustment. Repeat by clicking a blank inspector
   gap/label. Check text/LaTeX fields, invalid value feedback, +/- and Undo/Redo.
2. Create a multi-slide deck with Blank/Academic templates, shared logo/branding,
   sections/roadmap, reordered/duplicated slides, inherited/custom fonts, bold/
   italic/code, alignment, inline/display math and a unique custom macro. Export
   HTML and PDF. Check correct content, geometry, stacking, numbering and no UI
   chrome on every slide/page, including the last page without an extra blank page.
3. Include PNG, JPEG, self-contained SVG and single-page PDF figures, transparent
   and portrait examples, independent boxes with padding and overlapping objects.
   Zoom the PDF/vector figures and compare against the editor. Check text/math
   sharpness and extracted/searchable text where supported by the PDF viewer.
4. Add animated GIF, MP4 and WebM. Export HTML: check Play, pause/seek, mute/loop,
   Close/Escape, rapid open/close and navigation cleanup. PDF must show posters
   with no play controls. Use your own audio setup if testing sound manually.
5. Export both formats, move them outside the project, then move/overwrite the
   disposable linked sources. Disconnect networking and reopen the moved files
   in a fresh browser/PDF viewer: content/fonts, HTML navigation/math and local
   media must remain intact. Reconnect afterward. Do not alter valuable sources.
6. Try missing/corrupt sources and invalid LaTeX. Expect useful errors and preserved
   previous output/project. Correct errors, retry, cancel a chooser and replace a
   disposable existing export. Selecting a linked PDF as output must be refused.
   Automated tests also cover unavailable fonts and destination revision conflicts.
7. Confirm editor state/history/selection and save/reopen are unchanged by export.
   Spot-check accepted arrows/caret behavior, Shift/proportional resizing, bounds,
   numeric focus/commits, thumbnail dragging/menus, figures, templates and video.

Expected: all seven exercises pass. Retain the failing project, source and output
with terminal logs if one fails. Stop for approval before Milestone 8 packaging.

## Approved native diagnostic

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EXPORT=1 ./target/debug/lectern
```

Uses generated/copied sources and a disposable project under `.cache/export-check-*`.
It exports and validates files without a physical printer, app-only captures and
muted exported-media checks are approved. Expected: EXPORT CHECK PASSED, printed
fixture path and exit zero. Synthetic callbacks supplement physical chooser,
Escape/click, browser interaction and explicit network-disconnected testing.

## Verified PDF backend quirk

The current WebKit/Skia backend emits embedded Type 3 glyph subsets. Poppler's
command-line tools can warn about glyph bounding boxes; the generated five-page
fixture was rendered page by page and reviewed without a visible glyph defect,
with extracted/searchable text and correct dimensions. Retest text, math and zoom
in your intended PDF viewer during acceptance, and retain any failing file.

## Imported designs

Embedded validated palettes/templates resolve through the same Rust renderer as
the stage and thumbnails. Frozen HTML/PDF retain resolved role colors, overrides,
component geometry, derived branding/numbering and logo assets without reading
the original design JSON. Palette changes do not change font embedding rules.
The importer acceptance exercises are in [customization](CUSTOMIZATION.md).

Named theme text defaults resolve before font collection and rendering. Frozen
HTML/PDF embed the actual resolved named fonts, including fonts provided by a
bound Title/Heading/Body/Caption style; explicit overrides retain precedence.
Lectern Dark and the editable demo use the same export path.

Presenter notes are native-only metadata. They are not rendered, collected as
font text or serialized into exported HTML/PDF. Tests compare the complete HTML
print/export inputs before/after adding private notes; the accepted PDF pipeline
is unchanged. In-app presenting reuses frozen output in isolated views without
writing an export file or changing the editor. See [presenter mode](PRESENTER.md).


## Interactive HTML figures

Self-contained HTML objects embed frozen source bytes in standalone HTML, inside
opaque-origin sandboxed iframes activated by Interact. External dependencies are
blocked; ordinary browser-based Plotly/mpld3 plots must inline their libraries and
data. Initial export validation does not activate them. PDF and next-slide
preview use the authored static companion; no imported code runs to generate
stills. Companion SVG/PDF remains vector through the existing conversion path.
Private notes never enter the iframe or output. See [HTML figures](INTERACTIVE_HTML.md).

## 1.1 hover actions

Standalone HTML and native audience views reveal upper-edge Play/Interact
controls on hover or keyboard focus. Activation remains explicit; leaving the
figure hides an unfocused action. PDF hides these controls and renders the
frozen still posters/static companions. Notes and editor guides remain excluded.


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


For explicit project-owned source copies and editable ZIP sharing, see
[portable projects](PORTABLE_PROJECTS.md). Existing standalone HTML continues to
include its assets through Export HTML; ZIP is for editable Lectern projects.

1.8 adds [PowerPoint export](POWERPOINT.md): raster appearance layers, instant
reveal groups, static HTML companions and embedded original videos. HTML and native
presentations also share the selected video's Full screen / On slide setting;
PowerPoint retains embedded in-slide media and PDF remains static.
