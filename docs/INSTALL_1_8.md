# Lectern 1.8.0 for Linux x86_64

Download the Flatpak bundle and SHA256SUMS from this GitHub release. Retain all
six assets for complete checksums and matching source/notices. The release
workflow does not install/update your app.

From the download directory:

```sh
sha256sum -c SHA256SUMS
flatpak install --user --reinstall --no-deps --no-related ./Lectern-1.8.0-x86_64.flatpak
flatpak run io.github.sawyer_greaves.Lectern
```

The installation command requires GNOME Platform51 x86_64 already available and
refuses dependency/related downloads. The runtime is not included. Your development
app remains separate. Keep original projects; all1.x compatibility is optional.
This version writes schema13. Extract editable project ZIPs before opening the
folder containing deck.json. ZIPs include notes; HTML/PDF/PowerPoint exclude them.

Suggested installed checks:

- Open the refreshed demo. On the media slide, MP4 uses On slide; GIF/WebM use
  Full screen. Change Playback size in the inspector and try Undo/Redo, save/reopen
  and project ZIP/clipboard copies. Geometry should not change.
- Try click-to-play and reveal-and-play in Lectern and reopened HTML exports.
  Confirm size, controls, mute/loop and cleanup on next advance/close. Native
  Escape ends the whole presentation; HTML Escape closes media.
- Export PowerPoint and open it in the actual recipient application. Confirm no
  repair prompt, correct appearance and reveal groups, overlapping objects,
  embedded-video playback, GIF animation and the static HTML companion. Test
  codecs on that machine; H.264/AAC MP4 is the most portable option. No codec
  download/transcoding is performed by Lectern.
- Exercise actual source/project/export pickers, cancellation and overwrite;
  check notes privacy, citations, fonts and template/theme authoring with copies.

Sandbox permissions are unchanged: display/shared IPC/DRI/PulseAudio, no network
or blanket home/host filesystem grant. Select project/source/output folders
through native portals. Automated native checks use disposable muted media.

BUILD-INFO.json records exact Git/Flatpak/runtime/SDK identities and the bundle
hash. Matching source includes vendored crates, cached Poppler inputs, notices,
relative checksums and BUILDING.md. Every earlier release remains available.
