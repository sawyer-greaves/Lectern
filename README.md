# Lectern

Lectern is an offline presentation editor for Linux, built for research and teaching. Compose slides visually, work with mathematics, and present or export
without relying on a cloud service. Features full live-preview markdown-style text editing, LaTeX equation support, linked media that updates as you edit the source file, embedded interactive .html for live demonstrations, a fully featured presentation mode, custom themes and templates, and a basic reveal order editor.

> [!IMPORTANT]
> Lectern’s application code and documentation are **100% AI-generated**, with
> human direction and testing.

## Quick Start
Download the latest [release](https://github.com/sawyer-greaves/Lectern/releases), navigate to your `Downloads` directory, and install with
```
flatpak install ./Lectern-1.8.2-x86_64.flatpak
```

## Features
- **Resume work** with a choice of recent projects, Open or New after the first launch.
- **Edit visually:** cut, copy, paste, resize, reorder and nudge whole objects; use rulers,
  nine-point position references and snapping with an Alt-drag bypass. Undo/Redo
  tracks document edits. Text supports Markdown lists, tasks, code, inline/display
  mathematics, offline KaTeX and presentation-wide math macros.
- **Keep design consistent:** named text styles, shared fonts including monospace,
  theme-bound colors, logos, fixed dates, backgrounds and derived slide numbers.
  Lectern is the default template; Blank, Adwaita Clean Layout and a Lectern
  layout with its roadmap at the top are also bundled. Light/dark Lectern,
  Adwaita, University Red, Midnight Plum and Warm Sand palettes are included.
- **Make reusable designs:** create, edit, import, export and delete custom themes
  and templates. The visual template editor places optional shared components;
  live previews, snapping, keyboard nudging and local Undo/Redo help refine them.
  Bundled designs are protected and can be copied. See the
  [design editor guide](docs/DESIGN_EDITOR.md).
- **Work with local sources:** linked PNG/JPEG/SVG, single-page PDF, GIF, MP4 and
  WebM with refresh, relinking and project-copy options. Self-contained HTML
  figures offer explicit interaction and a static PDF companion.
- **Reveal at your pace:** group objects into ordered steps; optionally reveal
  and play a video or reveal and interact with an HTML figure. Whole objects
  appear without fades, motion, transitions or timed effects. See
  [reveal order](docs/APPEARANCES.md). Videos can play Full screen or On slide;
  the per-video choice applies to Lectern and exported HTML.
- **Cite local research:** link a BibTeX file for automatic refresh or keep a
  project copy; search and insert editable `\cite{key}` commands. IEEE numbered
  and APA author–year formats include a preview and an optional cited-only
  References slide. These are common-entry formatters, not a complete CSL engine.
  See [citations](docs/CITATIONS.md).
- **Write notes alongside slides:** toggle Presenter notes (Ctrl+Shift+N) and
  drag the divider to resize the scrollable panel. Save keeps edits on disk.
- **Present privately:** audience display plus private notes, next-slide preview
  and a pausable timer. F5 starts presenting; Escape ends the whole mode.
- **Save and share offline:** ordinary editable project folders, portable ZIPs
  with assets, self-contained interactive HTML, 16:9 PDF and appearance-first
  PowerPoint with reveal groups and embedded video. The Export submenu groups
  HTML, PDF, PPTX and ZIP. See [PowerPoint export](docs/POWERPOINT.md). Extract a project
  ZIP before opening its folder. ZIP includes private notes; HTML/PDF/PowerPoint exclude
  them. See [portable projects](docs/PORTABLE_PROJECTS.md).

The first launch opens an editable demo. On subsequent launches, select one of
your ten most recently opened or saved projects, choose **Open** to browse for
a project folder, or choose **New**. Opening a project directly skips the chooser.
The × beside a recent project removes only the shortcut.
**Help → Demo presentation** opens a fresh copy of this demo at any time; New creates an empty deck
with the default Lectern template. Each project embeds its selected custom definitions.

See the [1.8.2 release notes](docs/RELEASE_1_8_2.md) for changes and testing limits.

## App screenshots

Actual **1.7.0 development** captures, using the bundled demo and generated
sample content. Slide themes are independent of the app's light/dark appearance.

![Lectern with its default template and refreshed demo](docs/screenshots/editor-1.7-light.png)

The default Lectern template, app-icon logo, date, presentation title and bottom roadmap.

![Top roadmap template with the Midnight Plum theme](docs/screenshots/top-roadmap-1.7.png)

The bundled top-roadmap layout in Midnight Plum.

![Lectern demo in dark app appearance](docs/screenshots/editor-1.7-dark.png)

The same editing workspace in dark app appearance.

## Development and Usage

The app uses third-party open-source libraries,
including GTK4, Libadwaita, WebKitGTK and KaTeX.

Download the Linux x86_64 Flatpak and installation instructions from
[GitHub Releases](https://github.com/sawyer-greaves/Lectern/releases).
The bundle requires the GNOME Platform 51 runtime and does not include it.
Projects and linked media use native file pickers; no blanket home access is required.

Development uses Rust and an offline rootless Podman build image;
see [development setup](dev/README.md) before attempting a build.

Read the [user guide](docs/HELP.md), [presenter guide](docs/PRESENTER.md), or
[theme and template authoring guide](docs/CUSTOMIZATION.md).

See [interactive HTML figures](docs/INTERACTIVE_HTML.md) for Plotly/mpld3 preparation.
