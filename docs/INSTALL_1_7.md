# Lectern 1.7.0 for Linux x86_64

Download the Flatpak bundle and SHA256SUMS from this GitHub release. Keep all six
assets together if you want to verify every checksum and retain matching source.
The release workflow does not install or update your app.

From the download directory:

```sh
sha256sum -c SHA256SUMS
flatpak install --user --reinstall --no-deps --no-related ./Lectern-1.7.0-x86_64.flatpak
flatpak run io.github.sawyer_greaves.Lectern
```

The install command requires an already available GNOME Platform 51 x86_64
runtime and refuses dependency/related downloads. The runtime is not in the
bundle. Your existing development app remains separate.

Keep original projects and use copies for testing. All1.x project compatibility
is optional; this build writes schema13. Extract editable project ZIPs before
opening the folder containing deck.json. ZIPs include private presenter notes;
HTML/PDF do not. Projects retain font family names; exact editable layout needs
those fonts installed. HTML/PDF exports embed the selected fonts.

Suggested installed checks:

- Use arrow keys to select slides beyond the thumbnail viewport, then return.
  Check the selected thumbnail stays visible at your preferred panel/window sizes.
- Open Theme and Template lists with custom designs present. Built-ins should be
  above the divider; custom Apply/Edit/Export/Delete should target the right design.
- Try local theme/template Undo/Redo, backgrounds, fixed Date/Title and reusable
  design Save/Apply. New uses Lectern; Help opens the refreshed demo.
- Link/copy a real BibTeX file, change styles, edit/relink the source, save/reopen,
  generate cited references, and inspect HTML/PDF. Invalid files show red errors.
- Exercise actual Save/Save As/ZIP/asset pickers, cancellation and restart; use
  muted media and check that Escape ends the whole presentation.

The app's sandbox is unchanged: display/shared IPC/DRI/PulseAudio, no network or
blanket home/host filesystem grant. Choose project/source/output folders through
native portals. Real installed-picker and hardware acceptance is your next step;
native automated checks used disposable, muted fixtures.

BUILD-INFO.json records the exact Git/Flatpak/runtime/SDK identities and bundle
hash. The matching source archive includes vendored crates, Poppler inputs,
notices, relative checksums and BUILDING.md. Prior releases remain available.
