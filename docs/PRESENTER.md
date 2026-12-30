# Presenter notes and in-app presenting

The prominent header **Present** button and **F5** open the presentation setup
dialog starting from the first slide. Its dropdown offers **From first slide**
and **From current slide**; **Shift+F5** also defaults to the current slide.
Choose the audience screen and whether
to start from slide one, then Present. No display settings or desktop permissions
are changed by Lectern.

## Notes

Toggle **Presenter notes** beside Present or press **Ctrl+Shift+N**. Drag
the divider above the notes to make more room for the slide or the text.
The panel scrolls and follows the current slide. Click the down arrow to
collapse it. Reopening restores its height during the session.

Notes update as you type. Undo groups nearby edits on the same slide.
A pause of two seconds, leaving the field or saving ends the group.
Use **Save** (Ctrl+S) to write notes to disk. Duplicate slide copies its notes; reorder/delete
and Undo/Redo retain the corresponding notes with the slide's identity.

Notes are private to the native notes editor/presenter console. They are not
slide objects and never enter thumbnails, copied objects, audience HTML, next
preview, exported HTML, PowerPoint or PDF. Editable ZIPs include notes. They are stored as plain structured project data,
not encrypted. HTML/PDF export otherwise uses the same rendering/print pipeline.
Notes support up to 32 KiB UTF-8 per slide and 1 MiB combined; invalid/oversized
changes are refused without partial edits.

## Screens and privacy

The existing editor window becomes the private presenter console; the audience
gets a separate slides-only window. Setup includes **Audience display** and
**Private console display**. Default placement prefers an external output when
a built-in laptop panel is identifiable, then ranks by desktop area. Otherwise
it uses the largest area. The console stays on its current output when different,
or moves to another output when the editor started on the audience screen.
Both output choices remain available before starting.

Fullscreen audience and console cannot use the same desktop area; choose **Windowed**
for one independent screen. Lectern requests fullscreen on the selected
outputs through GTK, without changing OS display settings. The compositor
controls final placement and window restoration; verify the physical outputs
before beginning. Returning restores the editor content and previous fullscreen/
maximized state.

With one independent display (or if the private screen cannot be identified),
the default is **Windowed (screen sharing or rehearsal)**. The borderless
audience window stays above the console so that it keeps drawing as you use
the presenter controls. Drag near the top center to move it beside your notes.
Drag an edge to resize. **Toggle audience fullscreen** fills the screen with
slides. Alt+Tab can return to the console while fullscreen.

For remote presenting, share only **Lectern · Audience presentation** in your
meeting app. Check the sharing preview before starting. Sharing the whole
desktop, the whole application or the console can expose private notes.
Leave the audience window visible and unminimized. On a physically mirrored
display anyone looking at the screen can see the console.
If the presentation starts on the wrong output, end with Escape and choose the
screen again. Lectern does not change your operating system's display layout.

If a display is removed or its geometry/layout changes, the session ends and
returns to the editor, avoiding a stranded notes console after monitor changes.
Reconnect/configure your screens outside Lectern, then start again.

## Console and controls

The console shows the current slide's title/number, its scrollable notes and a
large preview of the **next** slide. The preview uses still video posters and
has no interactive playback controls. At the final slide it says End of
presentation. Notes are read-only during a talk; end the session to edit them.

- Previous/Next, arrows, Page Up/Down and Space navigate slides. Home/End jump to
  the first/last slide. Navigation is bounded; it never wraps. Mouse-wheel input
  scrolls notes. Ctrl+C can copy selected native notes text.
- The **play icon** (Start timer tooltip) begins the stopwatch manually. Otherwise
  the first successful forward reveal or slide change starts it. Opening the mode,
  going backward or trying to advance beyond the last slide does not start it.
- The **pause/play icons** (Pause timer / Resume timer tooltips) preserve elapsed
  time. Navigation while paused does not resume it. **Reset timer** stops at zero; Start or the next
  forward move can start it again. Timing uses a monotonic clock, not wall time.
  After an hour it displays H:MM:SS, with no hour wrap or truncation. Automated
  checks simulate eight hours and verify a native 1:00:00 display without waiting
  or changing the system clock; see NOTES.md for observed results.
- **Escape always ends the entire presentation**, including while audience media
  is playing. It works from the presenter console or audience view. The visible
  End presentation button and closing either presentation window also end it.
- Audience media uses the same explicit Play/Close and playback controls as HTML
  export. Advancing closes active media. No automatic sound/camera/mic test is
  performed. Use on-screen media controls for playback; Space outside those controls advances the sequence. The player’s
  separate browser fullscreen is disabled in this mode; use audience fullscreen
  instead, so Escape always returns through the presentation’s own controls.

The editor returns with its original slide/selection/history, not the last slide
shown during the talk. Presentation navigation, timer actions and media playback
do not edit or dirty the deck. Pending valid inspector values commit before
starting, as with other document actions. Finish/cancel in-place editing first.

## Frozen session, unchanged exports

Preparing a session takes a validated frozen slide/media/font snapshot, using
the same renderer as exports. Linked media changes during the talk do not alter
that snapshot. End and restart to pick up edits/replacements. Missing sources,
invalid equations or unavailable/nonportable fonts give a preparation error and
leave the editor available; fix the reported item and retry. Existing export
budgets apply. Two isolated WebViews render audience/preview, so large media
snapshots consume additional memory. No files are exported just by presenting.

Saved projects now use schema 5 with optional slide.notes; schemas 1–4 open with
empty notes in memory and are not rewritten until Save. Older builds reject
schema-5 saves safely. Presenter window state, screen choice, current talk slide
and elapsed time are session-only and are not saved into the deck.

## Manual acceptance for Feature 1

Close older instances and launch the approved native development app:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
./target/debug/lectern
```

Expected: tests/build succeed; no download or installation. If a command fails,
keep its log and use the existing development image; do not weaken isolation.
Use a disposable copy of the demo (Help → Open demo presentation has notes).

1. Click Presenter notes beside Present. Add different notes to several slides,
   including Unicode/newlines. Resize the panel,
   hide it, reopen it, try Undo/Redo, duplicate/reorder/delete a slide, Save, close and reopen.
   Notes should stay with the right slide; current objects/geometry stay intact.
   Try more than 32 KiB: useful error, preserved original notes and correction.
2. Click the header Present button → Windowed. Confirm notes show only in the private
   console, the audience has slides only and Next shows the correct upcoming
   slide. Move the audience window by dragging near the top center, then resize
   from an edge. Focus the console. Use Next, Previous and arrows several times
   and check the audience changes without a click. Try a reveal, toggle fullscreen
   twice and repeat. Navigate to the end and check that the last preview says End.
   End with Escape, select a later slide and use the Present dropdown's From
   current slide. Confirm setup and presenting start there. From first slide and
   the primary Present button should start from slide one.
3. Check the stopwatch starts stopped. Start, Pause, Resume and Reset manually.
   Reset, then Next: it starts automatically. Pause and advance: it stays paused.
   Backward-only movement and a failed advance on the last slide do not start it.
4. Press Escape with focus in notes, on buttons and inside the audience view:
   both views end and the original editor state returns. Start again, preview a
   **muted** video/GIF, then Escape: exit the whole mode and stop playback. Check
   Next during playback also stops it. Try End and closing each window.
5. With two extended physical displays, verify the default/selected audience
   screen is fullscreen with no notes or presenter UI, and the console appears
   on its separate chosen screen. Test starting with the editor on the projector
   as well as on the laptop; reject same-area assignments. Try another target,
   Shift+F5/current slide, windowed/fullscreen and different resolution/scaling.
   Check actual clicker/keyboard delivery on either window if available.
6. During a disposable presentation, unplug the audience display or change its
   layout manually. Expect the session to end with a useful message and no notes
   stranded in an audience window. Reconnect and restart. Mirrored outputs must
   be treated as rehearsal, not as private dual-screen presentation.
7. Export the same deck with and without unique private notes. Check HTML and PDF
   contain no notes, including searchable text/source. Compare their slides,
   dimensions/page count, fonts, vectors, math and media against accepted output.
   Move exported files outside the project and reopen offline as before.
8. Spot-check accepted native editing/focus/scroll, named text-style overrides,
   thumbnails, figures/source refresh/relink and Undo/Redo after repeated mode
   entry/exit. Failed preparation (e.g. missing source) must preserve the editor.
   Open menu → About Lectern: check purpose, AI disclosure and repository URL.
   Opening/closing it must not edit the deck or require a network connection.
   Following the link requires a browser/network; private GitHub access may be
   needed. Read README.md on GitHub (or locally) for the short project overview.

Expected: all eight pass. Report the step/fixture/log on failure. Actual physical
second-output placement, hotplug, clicker and native focus cannot be established
by single-screen synthetic tests. Stop after Feature 1 testing before the next
requested feature and later packaging; do not install tools to diagnose it.

## Approved native diagnostic extension

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern
```

Uses generated notes/projects, existing muted media, windowed audience output and
app-only captures under .cache/presenter-*. It does not fullscreen another physical
output, reconfigure/disconnect displays, print physically or test sound/camera/mic.
Expected: PRESENTER CHECK PASSED and exit zero. It exercises native note editing,
resizing, navigation, grouped undo, save/load, private audience/preview DOM, current/next navigation,
timer rules, Escape from both views and media cleanup, then HTML/PDF output.
It also opens the header notes button, verifies both header Present choices and
checks the About dialog's disclosure/link without opening an external browser.
Keep failures and repeat physical checks above; no new integration is implied.


Video Play and HTML Interact actions appear at the upper edge on hover or
keyboard focus in the audience view. Hover alone never activates media.
Interactive HTML objects have an Interact control in the audience view. Their
scripts run in an opaque-origin sandbox with the presenter bridge in a separate
JavaScript world. Notes and next-slide preview remain private/static. Escape
ends the whole session; advancing from the console disposes the active figure.
See [interactive HTML](INTERACTIVE_HTML.md).


## Version 1.4: reveal steps and fonts

Edit → Assign reveal order uses the Sections-style ↑/↓/− row controls. Choose an
object to add a step, or add objects to an existing step to reveal them together.
Video objects offer Reveal or Reveal and play in the object's frame. Playback
stops on the next advance; backward/jump entry never starts it. HTML offers
Reveal or Reveal and interact, opening its isolated iframe in the object frame
only on that forward reveal. Navigation stops interaction; other entries stay static. Apply is one history step; Cancel discards the whole draft.
Assign reveal order is disabled without objects; Assign section is disabled
without sections. Hover either for an explanation. Stacking stays independent.

Forward reveals a complete step, then changes slides. Backward reverses steps,
then enters the previous slide complete. First/current/Home/End start at 0.
The private console reports steps and keeps notes private. Its next preview,
thumbnails and PDF remain final-state stills; PDF has one page per slide. Native
Escape ends the entire session. See [reveal behavior and checks](APPEARANCES.md).

Defaults groups Text font and Monospace font. Under Edit, both object pickers are
together under one Use default fonts toggle. On inherits text defaults (including
named theme text styles) and the presentation's monospace default; off enables
independent text/code overrides. Font changes are undoable and persist. Copying
between presentations preserves the source's appearance. No fonts are installed.
Theme, Template, Math macros and Sections buttons have no ellipses. The selected
object-type indicator is flat. The two pasteboard/recovery buttons and automatic
zoom-out are removed; use the object dropdown and X/Y for off-slide objects.

In1.8 the selected video's Playback size controls both explicit Play and
reveal-and-play: Full screen fills the audience viewport; On slide preserves its
object frame and stacking. Standalone HTML respects the same metadata. Native
Escape continues ending the entire mode, including with a video open.
