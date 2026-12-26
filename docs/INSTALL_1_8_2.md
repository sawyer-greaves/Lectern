# Lectern 1.8.2 for Linux x86_64

Download the Flatpak bundle and SHA256SUMS from this GitHub release. Retain all
six assets for complete checksums and matching source/notices. The release
workflow does not install/update your app.

Close Lectern before updating. Run these commands in the download directory.

```sh
sha256sum --ignore-missing -c SHA256SUMS
flatpak install --user --reinstall --no-deps --no-related ./Lectern-1.8.2-x86_64.flatpak
flatpak run io.github.sawyer_greaves.Lectern
```

The installation command requires GNOME Platform 51 x86_64 already available and
refuses dependency/related downloads. The runtime is not included. Your development
app remains separate. Keep original projects; all 1.x compatibility is optional.
This version writes schema 13. Extract editable project ZIPs before opening the
folder containing deck.json. ZIPs include notes; HTML/PDF/PowerPoint exclude them.

On relaunch, choose a recent project or Open.
Try cutting an object and pasting it onto another slide. Undo twice to restore
the original. In a template draft, delete a component and undo before saving.

Sandbox permissions are unchanged: display/shared IPC/DRI/PulseAudio, no network
or blanket home/host filesystem grant. Select project/source/output folders
through native portals. Automated native checks use disposable muted media.

BUILD-INFO.json records exact Git/Flatpak/runtime/SDK identities and the bundle
hash. Matching source includes vendored crates, cached Poppler inputs, notices,
relative checksums and BUILDING.md. Every earlier release remains available.
