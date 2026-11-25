# Lectern

Lectern is an offline presentation editor for Linux, built for research and
teaching. Compose slides visually, work with mathematics, and present or export
without relying on a cloud service.

This software is in active development and is not intended for production use.
Presentation-format compatibility across development versions is not guaranteed.

- Freeform slide editing with Markdown-style text, equations and offline KaTeX.
- Linked images, SVGs, single-page PDFs and video, with refresh and relinking.
- Importable themes and templates, named text styles and shared academic branding.
- Self-contained interactive HTML figures with explicit interaction and static PDF companions.
- Private presenter notes, next-slide preview, stopwatch and separate audience display.
- Self-contained HTML and 16:9 PDF export. Presenter notes stay private to the app.
- Editable projects stored as ordinary folders with versioned JSON data.
- Local BibTeX citations with IEEE/APA-style formatting and generated cited references.

## Development screenshots

These actual app captures show the **1.1.0-dev** checkout with a disposable sample
presentation from the accepted 1.1 work, before the 1.3 canvas changes.
Version 1.4 adds [grouped reveal steps and optional video playback](docs/APPEARANCES.md),
shared text/monospace defaults, compact rulers and clearer assignment controls.

Version 1.5 adds [project-owned sources and editable ZIP sharing](docs/PORTABLE_PROJECTS.md),
optional HTML reveal interaction, a first-launch demo and refined editor controls.

See the [1.5.0 release notes](docs/RELEASE_1_5.md).
Version 1.7 adds [citations](docs/CITATIONS.md), local design-editor Undo/Redo,
solid snapping guides and clearer ZIP-opening instructions.

The current source version is **1.7.0 development**; see the [design editor guide](docs/DESIGN_EDITOR.md), [canvas guide](docs/CANVAS.md) and
[rich text guide](docs/RICH_TEXT.md).

![Lectern editor with academic slides and positioning controls](docs/screenshots/editor-1.1-light.png)

Visual editing, offline mathematics, slide thumbnails and responsive position controls.

![Lectern native foreground color controls](docs/screenshots/colors-1.1-light.png)

Named theme colors remain bound to the palette alongside fixed custom colors.

![Lectern sample presentation in dark app appearance](docs/screenshots/editor-1.1-dark.png)

The same sample presentation in dark app appearance.

Lectern’s application code and documentation are **100% AI-generated**, with
human direction and testing. The app uses third-party open-source libraries,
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

See the [future release roadmap](docs/ROADMAP.md) for proposed priorities and
planned features. It describes future work, not capabilities in the current release.
