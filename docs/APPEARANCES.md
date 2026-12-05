# 1.4 ordered whole-object appearances

These reveal features were developed in 1.4 and are included in 1.5.0.
The user's installed1.3.0 remains unchanged by release publication. Use copies of projects: compatibility with old versions is optional.
No fades, motion, disappearance effects, transitions, timers or timeline are added.

## Assign reveal order

**Edit → Assign reveal order** opens a draft using the same ↑, ↓ and − row
controls as **Sections**. Choose a specific always-visible object in the bottom
dropdown and click **Add reveal step**. Each numbered step contains one or more
objects. Its own dropdown and **Add to step** add another object to reveal at
the same time. ↑/↓ move the entire step; − beside its heading removes the step.
The smaller − beside an object removes just that object; an empty step disappears.
Removed objects become always visible and are not deleted from the slide.
When all objects are assigned, the add-object pickers disappear and a completion
message replaces the bottom picker. Remove an object/step to make it available
again; assigned rows keep their object names and video choices.

All objects within a step appear instantly together. Steps remain independent
of stacking; shared branding/header/footer/roadmap components are always visible.
Apply is one undo step; Cancel discards the entire draft. Save retains the groups
and video choices. Delete removes object references and empty steps atomically;
duplicating a slide remaps all references together. Pasted objects start visible.
The editor, thumbnails, next preview and PDF show every object in its final state.
Off-slide objects keep their authored steps and normal clipping.

Assign reveal order is disabled on an empty slide, with a hover explanation.
Assign section is disabled until sections exist, also with a hover explanation.
The selected-object type indicator is flat. Defaults/Create use the concise
Theme, Template, Math macros and Sections labels.

## Reveal and play video

Each video object in a step offers **Reveal** or **Reveal and play**. Reveal uses
its static poster. Reveal and play starts it inside its own object frame on that
forward advance, retaining its mute/loop settings. Several videos may play in one
step. The next advance stops playback and continues; there is no automatic/timed
advance. Backward navigation, jumps, re-entry, leaving the slide or ending the
presentation stop playback. Backward/jump entry shows posters and never starts
video automatically. Play is tied to that object's reveal, with no separate
play-only step for an already visible object.

Video controls retain their own keys; the console can always advance. Standalone
browsers may block playback, particularly unmuted video; a visible message asks
the viewer to press Play on the in-frame controls. Native checks use muted
fixtures and do not test sound output. Native Escape ends the whole presentation,
including video/HTML. Navigation disposes all active in-frame media.

## Reveal and interact with HTML

HTML objects offer **Reveal** (static companion) or **Reveal and interact**.
The latter starts the existing isolated offline iframe inside that object's frame
on its configured forward reveal. It retains the opaque allow-scripts sandbox,
CSP and denied host/storage/network/device capabilities. A Close interaction button
appears at the upper edge on hover/focus; Escape in the child also closes it.
Native Escape ends the whole presentation. Backward steps, explicit jumps,
re-entry, next advances and leaving dispose the iframe and show static companions;
none of those entries execute HTML. Several HTML objects/video may share a step.
Plain Reveal and unassigned HTML still require the usual explicit Interact action.
Editor/thumbnails/PDF/next preview remain static and never run imported HTML.

## Navigation and static output

- Starting first/current slide and explicit Home/End jumps reset to step 0,
  with assigned objects hidden and unassigned objects visible.
- Forward reveals the next complete group, then moves to the next slide at 0.
- Backward hides the latest group, then enters the previous slide complete.
  Forward re-entry resets at 0. Navigation never wraps or skips authored groups.
- The last step of the last slide is bounded. Native and standalone HTML agree.

The private console reports Step current / total; notes remain private. Its
next-slide preview is static final state. The first forward reveal/slide move
starts the stopwatch; navigation while paused leaves it paused. Space on a
focused native button activates that button. Playback state is never saved,
dirties no document and adds no history. Hidden controls cannot receive focus
or activate playback. Shared components remain outside the reveal sequence.

PDF remains one final-state page per slide, with static posters/companions and
ordinary paper clipping; printing HTML also shows the final state. No reveal
pages, controls, imported HTML execution, notes, transitions or motion effects.
Schema 12 stores grouped data-only references and video play/HTML interact choices; see
[project format](PROJECT_FORMAT.md). Compatibility with prior presentations is
optional; retain originals. Open never rewrites them.

## Checks and recovery

Run from the repository root using existing offline tooling:

```sh
bash dev/cargo.sh test --locked
node dev/tests/appearances.test.cjs
node dev/tests/geometry.test.cjs
node dev/tests/inline-editor.test.cjs
node dev/tests/math.test.cjs
node dev/tests/interactive.test.cjs
bash dev/cargo.sh build --locked
LECTERN_VERIFY_APPEARANCE=light GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_4=1 ./target/debug/lectern
LECTERN_VERIFY_APPEARANCE=dark GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_4=1 ./target/debug/lectern
LECTERN_VERIFY_APPEARANCE=light GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_3=1 ./target/debug/lectern
```

Expected: passing suites, warning-free build, `1.4 APPEARANCES CHECK PASSED` and
`1.3 CANVAS CHECK PASSED`. Preserve logs/generated `.cache/v14-*` fixtures on
failure, fix the reported cause, then rebuild/retry with the same offline inputs.
Do not rebuild during a native run. No install, download or expanded permission
is needed. See NOTES.md for observed results; commands alone are not evidence.

## User testing before release

Launch `./target/debug/lectern` (development app), keeping installed 1.3 separate.
Use a disposable project and keep originals.

1. Add several overlapping text, equation, figure, video and HTML objects. Leave
   some always visible; order the rest differently from stacking. Try group and
   object removal, every row control, Cancel, Apply, Undo/Redo, object deletion, duplicate/reorder slides,
   paste, Save and fresh-process reopen. Geometry/styles/order should be exact.
   Long names must not push row icons out of view. Hover truncated chooser names for details.
   Assign every object: no empty (None) pickers should remain. Remove a step and
   check the available objects return.
2. Present from first/current slide. Check step 0, grouped reveals, reverse reveals,
   previous-slide completed state, forward re-entry, Home/End and deck boundaries.
   Check private step/notes, static next preview, timer start/pause/reset and
   whole-session Escape from both windows, including active media/HTML.
3. Tab across the audience: hidden media actions must be skipped. Reveal muted
   media/HTML: Reveal and play starts video only on its configured forward reveal;
   Reveal and interact starts HTML only on its configured forward reveal; plain Reveal still needs Interact. Player/plot controls must not advance the sequence. Compare native behavior with exported offline HTML.
4. Export PDF: exactly one complete final-state page per slide with static
   companions/posters, no controls or notes. Compare thumbnails/next preview.
   Include partial/fully off-slide objects in the sequence; they stay clipped.
5. In light/dark appearance resize the window and both panels. Read the complete
   left ruler labels, especially 0.25/0.75; labels align with ticks and stay clear
   of graduation/projection lines, with no clipped numbers. Off-slide edits and
   selections must not change zoom. Selection boxes and projections should have
   matching thickness and follow your GNOME accent. Snaps remain thicker/dashed.
6. Click Add Slide: the status should stay Creating slide… until ready, then
   change once to Ready. Check both assignment buttons are disabled with hover
   explanations when their required sections/objects are absent.
7. Toggle Use default fonts under Edit; both adjacent font pickers enable or
   disable together. Change the default Monospace font: inheriting objects update,
   custom fonts stay fixed. Try Undo/Redo, save/reopen and cross-project paste.
8. A new window starts with Snap to objects and slide enabled. Toggle it, try
   all reference points and Alt-drag. Toggling/referencing must not move objects
   or add history; typed coordinates, resizing and nudges stay exact.

Automated events supplement physical input/display acceptance. These features are
included in the user-authorized1.5.0 GitHub release. Installation and 1.6 work
require a separate request.


Video playback size is chosen per object in the inspector: Full screen (default)
or On slide. Both click-to-play and reveal-and-play respect it in Lectern and
standalone HTML. Playback still stops on the next advance; backwards/jump entry
never starts it. Native Escape ends presentation mode; HTML Escape closes media.
