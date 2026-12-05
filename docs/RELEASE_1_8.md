# Lectern 1.8.0

- **Export → PPTX:** save a `.pptx` with Lectern's appearance, slide order,
  overlapping objects and grouped instant reveal steps. Text, math, citations,
  figures and designs become image layers; MP4/WebM videos remain embedded as
  original media, and GIFs remain animated pictures. HTML uses its authored static
  companion. Private presenter notes and source paths are not added to the file.
- **Choose video playback size:** select a video and choose **Full screen**
  (default) or **On slide**. Lectern presentation mode and standalone HTML respect
  the same choice for both click-to-play and reveal-and-play. The setting is
  undoable, survives project/clipboard/ZIP sharing and does not move the object.
  Next advance/close stops playback; backward entry never starts playback.
- A unified Export submenu groups HTML, PDF, PPTX and ZIP.
- Updated editable demo, README and offline authoring kit explain the final feature
  set and demonstrate both video placements. Existing user assets and saved demo
  edits remain protected.

PowerPoint export prioritizes appearance, so ordinary content is not individually
editable. Keep the Lectern project or editable project ZIP for further editing.
The two other presentation outputs retain their roles: HTML for interaction and
PDF for static pages. All three omit private notes; editable project ZIPs include
notes. PowerPoint videos remain in-slide native media; the new playback-size
choice applies to Lectern and HTML.

Actual playback depends on the receiving PowerPoint version and codecs. MP4 with
H.264/AAC is the most portable choice; original media is embedded without
transcoding and retains its own metadata. GIF behavior differs from video.
Development checks verify byte-exact embedding, relationships, timing and static
appearance; actual Microsoft PowerPoint playback/reveal-and-play remains recipient
acceptance. Existing Impress import checks validate static appearance and instant
entrance structure, not embedded video playback. See [PowerPoint behavior and
checks](POWERPOINT.md).

Project schema remains13; absent playback-size metadata defaults to Full screen.
All1.x compatibility is optional. Keep originals and test project copies. Existing
citations/design editing/offline HTML/PDF features are retained. The built-in
IEEE/APA citation formatters cover common entry types, not a complete CSL engine.

This Linux x86_64 Flatpak is built offline from exact committed source, existing
locked crates and cached inputs, with unchanged sandbox permissions. It requires
GNOME Platform51, not included in the bundle. Matching prepared source/vendor/
notices, build identities and checksums accompany it. The release workflow does
not install/update the app. Follow the release's INSTALL.md or
[manual installation guide](INSTALL_1_8.md).

Native diagnostics use generated local muted fixtures. Real portal picker,
physical display/audio and recipient PowerPoint acceptance remain manual checks.
Detailed commands, actual results and retained failures are recorded in NOTES.md.

Validation includes167 passing Rust checks,31 JavaScript checks, generated native
manual/reveal playback at both sizes in Lectern and reopened HTML, Undo/Redo and
Escape/cleanup checks, and PowerPoint CRC/XML/media-byte/appearance checks. Release
packaging adds exact source, unchanged sandbox, uninstalled runtime and independent
bundle/source verification. Logs and qualifications remain in NOTES.md.
