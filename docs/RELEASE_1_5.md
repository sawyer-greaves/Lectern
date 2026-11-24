# Lectern 1.5.0

This release includes the ordered-reveal and editing refinements developed in
1.4, plus portable project assets and ZIP sharing from 1.5.

- Group whole objects into instant reveal steps. Videos can reveal and play;
  HTML figures can reveal and interact inside their own frames, using the existing
  offline sandbox. Backward/jump entries and static outputs stay static.
- Make project-owned copies of linked media, including HTML previews and logos.
  Originals stay intact; Undo/Redo and Save As preserve the right source files.
- Export an editable project ZIP with deck.json and assets/ directly at its root.
  The suggested filename is the presentation name. Extract into a same-named
  folder, then Open that folder in Lectern.
- Refined text/monospace defaults, assignment controls, rulers and object guides.
  Snap guides contrast with the current GNOME accent, and slide reorder arrows
  stay at the bottom of the thumbnail panel.
- A new profile's first launch opens the editable demo once. New stays blank and
  opening an existing file takes precedence during startup.

HTML export continues embedding media/fonts in one standalone file; PDF stays
static. Presenter notes are excluded from HTML/PDF but **included in editable ZIPs**.
ZIPs preserve font family names, not installed font files. Copies/packages have a
256 MiB total source budget and existing per-format/deck limits.

Project schema is 12. Compatibility with earlier 1.x presentations is not
guaranteed. Keep original projects and test copies before replacing data.
Direct ZIP editing/import is not implemented: extract the archive first.
Copied files remain on disk for Undo/Redo; failed storage operations can leave
unreferenced copies while preserving source files and document data.

Validation includes 128 Rust tests, 25 direct JavaScript checks, light/dark native
HTML interaction and sandbox probes, ZIP CRC/byte/extraction/reopen checks,
accent/ruler/placement checks, reveal/media/static export regressions, and isolated
first/second/file-open startup checks. Native tests use generated, muted data;
physical display hardware, sound output and recipient portal-picker acceptance
are not claimed from those automated tests.

The x86_64 Flatpak is built offline against GNOME Platform 51 using existing locked
inputs and unchanged app permissions. It does not bundle the GNOME runtime.
Matching prepared source, third-party notices, build identities and SHA256 sums
accompany the bundle. Publishing this release does not install or update an app.
See [portable project testing](PORTABLE_PROJECTS.md), [reveal behavior](APPEARANCES.md)
and [project format](PROJECT_FORMAT.md) for usage and limits.
