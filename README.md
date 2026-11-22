# Lectern

Lectern is an offline presentation editor for Linux, built for research and
teaching. Compose slides visually, work with mathematics, and present or export
without relying on a cloud service.

- Freeform slide editing with Markdown-style text, equations and offline KaTeX.
- Linked images, SVGs, single-page PDFs and video, with refresh and relinking.
- Importable themes and templates, named text styles and shared academic branding.
- Self-contained interactive HTML figures with explicit interaction and static PDF companions.
- Private presenter notes, next-slide preview, stopwatch and separate audience display.
- Self-contained HTML and 16:9 PDF export. Presenter notes stay private to the app.
- Editable projects stored as ordinary folders with versioned JSON data.

Lectern’s application code and documentation are **100% AI-generated**, with
human direction and testing. The app uses third-party open-source libraries,
including GTK4, Libadwaita, WebKitGTK and KaTeX.

Lectern is in active development. A packaged release is not available yet.
Development currently uses Rust and an offline rootless Podman build image;
see [development setup](dev/README.md) before attempting a build.

Read the [user guide](docs/HELP.md), [presenter guide](docs/PRESENTER.md), or
[theme and template authoring guide](docs/CUSTOMIZATION.md).

See [interactive HTML figures](docs/INTERACTIVE_HTML.md) for Plotly/mpld3 preparation.
