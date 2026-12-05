# PowerPoint export

In the presentation menu, choose **Export PowerPoint** and save a `.pptx` file.
Keep the Lectern project for future editing: this export prioritizes appearance.
Playback size (Full screen / On slide) applies to Lectern and HTML; PowerPoint
keeps native embedded videos on the slide.
The same source slides remain in the same order, at 16:9.

- Text, math, citations, figures, template components and backgrounds are frozen
  into image layers, up to 2560 × 1440 pixels. They are not individually editable.
  Layer ordering preserves overlaps, including objects above a video.
- HTML objects use their authored static companion. HTML scripts do not run
  during export or travel in the PowerPoint file. Use standalone HTML export
  when the audience needs interaction.
- Reveal groups become instant on-click entrances. Objects in one group appear
  together, in their original stacking positions. There are no fades, motion,
  slide transitions or timed slide advances.
- Original MP4/WebM bytes are embedded, with their static posters. Click the video
  to play; reveal-and-play starts playback with its appearance group. The next
  reveal group stops that playback. Loop and mute settings are retained.
- GIFs remain embedded animated pictures. PowerPoint controls their animation;
  their playback controls differ from MP4/WebM video controls.
- Private presenter notes, source filesystem paths, HTML code and raw BibTeX are
  excluded. Rendered citations and the derived References slide are included.
  Export does not change the deck, history or selection.

Media playback and animation behavior depend on the receiving application and
its codecs. Microsoft recommends MP4 with H.264 video and AAC audio for broad
PowerPoint compatibility. WebM support varies by version/platform. Lectern embeds
original media, including its existing metadata, without transcoding or installing codecs. Test the exported file
in the recipient's actual PowerPoint before presenting. See Microsoft's
[media formats](https://support.microsoft.com/en-us/powerpoint/video-and-audio-file-formats-supported-in-powerpoint)
and [embedded video structure](https://learn.microsoft.com/en-us/office/open-xml/presentation/how-to-add-a-video-to-a-slide-in-a-presentation).

Sources are frozen and validated using the same offline exporter as HTML/PDF.
A bad/missing source reports an error before output replacement. Canceling the
picker writes nothing. Successful output is atomic; concurrent destination changes,
symlinks, project data and source assets are protected. Rendering uses an isolated
renderer with external requests blocked. The existing source budgets apply;
additional limits are 2048 image/media layers, 128 MiB of image layers and a
256 MiB package. Split the presentation or reduce source media if a limit is hit.

## Developer verification

From the repository root, use the existing offline development image:

```sh
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/*.test.cjs
```

Expected: all tests/build pass without downloads. For an export failure, fix the
reported source/destination issue and retry; previous output is preserved.

The existing authorized native app-only muted diagnostic generates its own source
projects and outputs under `.cache`; it never installs the app or changes desktop
settings:

```sh
env GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 \
  LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_8=1 ./target/debug/lectern
python3 dev/test-pptx.py .cache/v18-check/fixture.pptx .cache/v18-check/demo.pptx
```

Expected: `1.8 CHECK PASSED`, unchanged model/selection and valid ZIP/XML/internal
relationships, timing targets and exact embedded fixture bytes. Outputs contain a
full-feature demo plus a two-slide fixture with grouped reveals, MP4/WebM/GIF,
HTML companion and overlap/off-slide content. Native rendering needs the existing
approved display integration. Diagnostic output can be regenerated; do not replace
or remove user projects to recover a failed check. Validation evidence and limits
are recorded in `NOTES.md`; Microsoft PowerPoint recipient acceptance remains a
manual check.

## Recipient acceptance

In Microsoft PowerPoint, check that the file opens without repair, each click
reveals the expected group, and overlaps stay correct. Test both click-to-play and
reveal-and-play videos, stopping on the next reveal, mute/loop preferences, GIF
animation and return navigation. Confirm the HTML companion, equations and
references match Lectern. The development checks verify structure, original media
bytes and static appearance; they do not replace this recipient playback check.
