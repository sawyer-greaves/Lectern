# Interactive HTML figures

Lectern can link self-contained local HTML figures and small browser-based
visualizations. Zooming, panning, hover labels and JavaScript controls work inside
an explicit isolated interaction view. No Python runtime, notebook kernel,
web server, URL embedding or package installation is involved.

## Insert and use

1. Use **Create → Add Object → Interactive HTML…**. Choose a UTF-8 `.html` or
   `.htm` file with all scripts, styles, fonts, images and data embedded.
2. Choose a **static companion**: PNG/JPEG, SVG or single-page PDF. Export this
   from the same plotting script with the desired view, labels and aspect ratio.
   Cancel either chooser to leave the import unapplied. Invalid input likewise
   leaves no partial object.
3. Position/resize normally. The editor and thumbnails display the companion,
   without running the HTML. Proportional corner resizing and Fit box to image
   use its proportions; inspector Width/Height remain independent.
4. Hover the object or Tab-focus its upper-edge **Interact** action, or use **Interact with HTML** in
   the inspector. The separate native interaction window supports mouse/keyboard
   plot controls. Close it or press Escape to return to the unchanged editor.

Pending valid inspector values commit before starting, as with other document
actions; cancelling adds no HTML object or import history step.

The two sources are live links, consistent with figures/videos. Keep both files
available for offline reopen. Replacing the HTML affects the next interaction;
replacing the companion refreshes still previews. Neither changes object bounds.
Use **Relink HTML + preview…** to choose both replacements as one undoable edit.
Missing/invalid sources are reported in the inspector or on interaction/export.
Import, relink, clipboard, slide duplication, stacking and history retain source
identities. Save As retains original links; it does not collect or copy media.

Projects use schema 6 with `interactive_html` objects referencing an `html` asset
and a separate static `poster_asset_id`. Source markup is not injected into deck
JSON, the editor DOM or clipboard. Schemas 1–5 migrate in memory until Save.
Old builds safely reject new schema-6 saves. No live interaction state is saved.

## Presentation and exports

- In the app's audience presentation, **Interact** opens the figure over the
  slides. The console retains private notes and a static next-slide preview.
  Escape from either native view ends the entire presentation, including active
  HTML. Advancing from the console closes the current interaction.
- Standalone HTML embeds frozen HTML source and companion bytes. Interact works
  after moving the export away from all sources, without internet. Its Close
  control or Escape within the figure returns to the slide. Previous/Next remain
  host controls; while the figure has focus, its arrow keys belong to the plot.
- PDF uses the authored static companion, preserving SVG/PDF vectors through
  the existing export path. It never runs imported HTML to manufacture a still.
  Choose the desired static view in the plotting application before exporting it.
- Notes never enter either exported document. Import, reopen, thumbnail creation,
  PDF generation and initial HTML export rendering do not run figure scripts.

Plot toolbar file-download controls are restricted; create static exports in the
plotting application. HTML controls that depend on network/file access will not
work. HTML keeps its own colors, fonts and layout; deck theme/text defaults do not
rewrite imported figure styles. Embed figure fonts when exact cross-computer
typography matters; Lectern does not collect fonts from arbitrary HTML scripts.
Native interaction starts fresh each time. Export/presenter preparation freezes
both sources once; replacements during a talk do not alter the frozen talk.
As with all linked sources, finish writing both files before preparing a talk.

## Preparing Plotly output

In an environment where you already use Plotly:

```python
fig.write_html("figure.html", include_plotlyjs=True, full_html=True)
# Also export the desired still using your existing static export setup:
# fig.write_image("figure.svg")
```

Use embedded libraries (`True`), not CDN/directory references. Static image export
may require tools in your plotting environment; Lectern does not install them.
Use an ordinary SVG-rendered 2D trace for native compatibility. WebGL-based traces,
3D figures, online maps and charts needing remote resources are outside current
verified native support. Browser exports can have different capabilities.

## Preparing mpld3 output

mpld3 translates supported Matplotlib artists/interactions into JavaScript; it
cannot retain arbitrary Python callbacks. Its default HTML can reference remote
D3/mpld3 libraries. Those requests are blocked in Lectern. Explicitly inline the
libraries already installed with mpld3, for example:

```python
from pathlib import Path
import mpld3
from mpld3 import urls

# fig is your existing Matplotlib Figure.
fig.savefig("figure.svg")
body = mpld3.fig_to_html(fig, template_type="simple", include_libraries=False)
def inline_script(path):
    js = Path(path).read_text(encoding="utf-8").replace("</script", "<\\/script")
    return "<script>" + js + "</script>"
html = ('<!doctype html><meta charset="utf-8">'
        + inline_script(urls.D3_LOCAL)
        + inline_script(urls.MPLD3_LOCAL)
        + body)
Path("figure.html").write_text(html, encoding="utf-8")
```

Custom plugins must also be inlined. Validate the figure using Interact before
your talk; Matplotlib-to-mpld3 artist coverage and library versions vary.

References: [Plotly HTML export](https://plotly.com/python/interactive-html-export/),
[mpld3 API](https://mpld3.github.io/modules/API.html).

## HTML boundary and limits

HTML runs in a sandboxed opaque-origin iframe, with scripts permitted inside the
figure. It cannot access the editor DOM, native editor/presenter bridge, private
notes, parent page data or persistent origin storage. Network requests, local
file reads, nested frames, forms, popups, downloads and top-level navigation are
restricted. Native camera/microphone, clipboard, WebRTC, WebGL and browser
fullscreen requests are disabled. Use Lectern's audience fullscreen control.
An offline content filter additionally blocks HTTP/WebSocket/FTP resources in
native viewers. The presenter bridge runs in an isolated JavaScript world.

All dependencies must be embedded. Import checks size, regular-file access,
UTF-8 and basic markup, not every possible dynamic JavaScript dependency. A file
can link successfully yet fail to draw if it expects CDN scripts, local sibling
files, a server or unsupported browser features. Interact is the compatibility
check; fix/export the source with embedded dependencies, then retry or Relink.
Lectern does not fetch missing dependencies automatically.

Only activate HTML you trust. Sandbox restrictions do not guarantee arbitrary
scripts cannot consume excessive CPU/memory or encounter a browser-engine bug.
Native preview uses an ephemeral session without an editor bridge. Exported HTML
relies on the browser's iframe/CSP restrictions; browser behavior can vary.

HTML is capped at 32 MiB per source. Static companion input retains figure
limits. The existing 128 MiB combined export-input and 256 MiB output budgets
also apply. JavaScript state, screenshots of live HTML and runtime output are
not persisted. The native offline-filter cache is ordinary app cache, not a new
installed dependency or desktop integration.

## Acceptance

Build/test with the existing offline image:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs dev/tests/interactive.test.cjs
./target/debug/lectern
```

Expected: successful tests/build without downloads. Keep any failing log/source
and retry using the existing image; never loosen permissions to make HTML work.
Try the authored `examples/interactive/curve.html` with `curve.svg` as companion.

1. Import both files, cancel each chooser, and try invalid HTML/invalid or
   multipage-PDF companions. Valid import selects one object; failed/cancelled
   import leaves no new object or import history step. Edit/resize/Fit/Arrange and Undo/Redo.
2. Interact: zoom, drag/pan, hover and reset. Close/Escape returns to the same
   selection/slide. Repeat with your self-contained Plotly/mpld3 exports. Check
   their labels, toolbar, tooltips and chosen interactive functions.
3. Replace each source independently; verify static refresh, next interaction
   updates and fixed geometry. Move a source aside, restore/relink, undo/redo
   the relink. Save/reopen, duplicate slide, copy/paste across projects, Save As
   and rename while retaining links. No script runs just by opening the deck.
4. Present with notes. Interact on the audience view; console stays private and
   next preview stays static. Advance from console, restart interaction, then
   Escape from either view. Verify cleanup and original editor state/history.
5. Export HTML and PDF. Move them outside the project and open offline: HTML
   interacts, PDF shows the chosen still with vector quality where applicable.
   Check neither includes private notes. No embedded code runs during PDF export.
6. Check accepted editor/text/math, linked figures/videos, templates, fonts,
   properties/gestures, clipboard, history and presenter controls after repeated
   interaction. Recheck extended physical displays and real input as appropriate.

Native diagnostic (generated projects/captures/HTML/PDF only):

```bash
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HTML=1 ./target/debug/lectern
```

Expected: HTML CHECK PASSED, exit zero. For explicitly approved compatibility
fixtures, run `python3 dev/prepare-html-fixtures.py` (offline, verifies recorded
hashes) then add `LECTERN_VERIFY_HTML_LIBRARIES=1` to that diagnostic. Cached JS
inputs are listed in dev/fixtures/interactive-libraries.json. They are test-only,
not bundled app dependencies. That script never downloads or installs anything;
missing inputs need the user's separate download approval.

## 1.1 interaction actions

Interact appears on hover or keyboard focus in editor, native audience and
standalone HTML. Selection alone does not keep it visible. Hover/focus never
runs the imported figure. PDF contains only the companion and no Interact
label; isolation and explicit activation are unchanged.


For explicit project-owned source copies and editable ZIP sharing, see
[portable projects](PORTABLE_PROJECTS.md). Existing standalone HTML continues to
include its assets through Export HTML; ZIP is for editable Lectern projects.


### Opt-in reveal interaction in 1.5

Assign reveal order offers Reveal and interact for an HTML object. Only its forward
reveal starts an iframe, inside the object's box with the existing opaque offline
sandbox. Close interaction, child Escape, navigation and exit dispose it. Ordinary
Reveal, backward/jumps, editor, thumbnails, initial export rendering, PDF and next
preview stay static. Native Escape still ends the whole presentation. This opt-in
does not grant additional capabilities or download dependencies.
