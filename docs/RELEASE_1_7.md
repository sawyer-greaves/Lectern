# Lectern 1.7.0

This release includes the visual design authoring developed in1.6 and the
citation workflow and refinements from1.7. It follows the published1.5.0.

- Create, edit, import, export and delete custom themes/templates. Visual template
  editing uses a resizable right inspector, nine-point position reference,
  snapping/Alt bypass, arrow nudging and editor-local Undo/Redo. Bundled designs
  remain protected and can be copied; unchanged-name custom edits update in place.
- Place optional logo, institution, department, roadmap, section indicator, slide
  number, divider, Presentation Title and fixed Date components. Background images
  belong to the presentation. Theme/template previews use the current shared design.
- Create → Citations links a local BibTeX file with automatic refresh, or keeps
  a project copy. Search and preview entries, insert editable prose `\cite{key}`
  commands, choose IEEE numbered or APA author–year formatting, and optionally
  generate a final References slide containing only cited entries. Invalid sources
  retain their last validated display with a red error and a relink workflow.
- Lectern replaces Academic as the default template: app-icon logo, Date and
  Presentation Title, bottom roadmap, no separate section indicator. Also bundled:
  Lectern · Top roadmap, Midnight Plum and Warm Sand. Blank stays available.
- A refreshed fifteen-slide editable demo includes real grouped reveals, isolated
  interactive HTML, fictional citations and generated references. README captures
  and guides now show the current features.
- Arrow-key slide navigation scrolls the selected thumbnail into view while
  retaining focus. Theme/template choosers group built-ins above customs with a
  divider. Snap guides are solid; ZIP-opening errors explain extraction first.

Editable project schema is13. All1.x compatibility is optional. Keep original
projects and test copies. Extract project ZIPs before Open; editable ZIPs include
private presenter notes, while HTML/PDF exclude them. Named fonts must exist on
the recipient system for exact editable layout; exported HTML/PDF embed fonts.

The two built-in citation formatters cover common entry types/fields; this is not
a complete CSL/BibLaTeX engine. Titles retain supplied capitalization; preview
unusual records before presenting. One generated references page fits down to10px;
oversized lists give a warning and block output rather than silently clipping.
See [citations](CITATIONS.md), [design authoring](DESIGN_EDITOR.md) and
[portable projects](PORTABLE_PROJECTS.md) for behavior and limits.

Validation uses159 Rust tests, the existing29 JavaScript checks and generated
native editing/citation/source-refresh/history/demo/export/navigation/chooser
checks. Native tests use local, muted fixtures. The final source/build evidence
and retained failures/reruns are recorded in the repository's NOTES.md. Real portal
picker persistence, recipient fonts, bibliography edge cases and physical display/
audio hardware remain user acceptance checks after manual installation.

The Linux x86_64 Flatpak is built offline with existing locked inputs and the
same sandbox permissions as earlier releases. It requires GNOME Platform51,
which is not included. Matching prepared source/vendor/dependency notices,
build identities and SHA256 sums accompany the bundle. The release workflow
performs uninstalled runtime/bundle checks and does not install/update the app.
Use INSTALL.md from the release downloads (also [in the repository](INSTALL_1_7.md))
for verification and manual installation.
