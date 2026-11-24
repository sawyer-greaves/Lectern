# 1.4 ordered whole-object appearances

This is the native 1.4.0 development checkpoint. Installed/published 1.3.0 stays
unchanged. Use copies of projects: compatibility with old versions is optional.
No fades, motion, disappearance effects, transitions, timers or timeline are added.

## Author the order

Open **Edit → Object appearances…** in the right panel. The numbered list is the
appearance sequence; the dropdown contains always-visible objects. Choose an
object and **Add**, select a numbered row and use **Earlier**, **Later** or
**Remove**. Removing a sequence entry makes the object always visible; it does
not delete it. Objects are labelled with their stacking-list number and a short
content/type description. Each entry reveals exactly one whole object.

**Apply** is one document undo step. **Cancel** discards the entire dialog draft.
Save stores the sequence with its slide. All authored object kinds follow the
same rule. Shared branding, headers, footers and roadmaps remain visible.
Appearance edits never change object geometry, style or stacking. Changing
stacking does not change appearance order. Normal editing, object selection,
thumbnails and the next-slide preview show every object in its final state.
Off-slide objects remain editable/selectable and retain their authored step,
even when ordinary paper clipping means the reveal has nothing visible to show.

Deleting an object removes its sequence reference in the same undoable edit.
Duplicating a slide remaps all object IDs and its sequence together. Reordering
slides carries their sequences. Pasted objects start always visible and can be
added explicitly. Invalid duplicate/dangling/wrong-slide references fail atomically.
New saves use schema 9, with a bounded data-only `appearances` array per slide.
No object source or executable expression is stored in the order.

## Present and export

Native audience and standalone HTML use the same navigation rules:

- Starting from first/current slide and explicit Home/End jumps start at step 0:
  ordered objects hidden, unassigned objects visible. Jumping to the same slide
  also resets its sequence. `lecternShow(index, step=0)` follows this rule.
- Next, arrows, Page Down and Space reveal one object per advance. After the
  final reveal, the next advance enters the next slide at step 0.
- Previous, left/up and Page Up reverse reveals first. At step 0 they enter the
  previous slide with every reveal complete. Re-entering forward starts at 0.
- At the last slide's final step, Next is disabled. Navigation never wraps.
  Slides with no sequence retain ordinary slide navigation.

The private console shows **Step current / total**, separately from slide number.
The HTML toolbar also reports the current step. Native audience has no console
chrome or private notes. Next-slide preview is always the static final state.
The first successful forward reveal or slide move starts the stopwatch; pause,
resume/reset and backward behavior are unchanged. Playback never saves, dirties
or adds history to the presentation.

Hidden objects cannot receive focus or activate media. A reveal displays a
poster/companion only: Play/Interact remains explicit and never runs on reveal.
Media/control keystrokes belong to the control while interacting. Space on a
focused native console button activates that button. Console
navigation closes active media. Native Escape ends the whole presentation,
including interaction; standalone HTML Escape closes its interaction overlay.
Imported HTML remains isolated in its existing sandboxed iframe.

PDF has one final-state page per slide, including every object subject to paper
clipping. It has no step pages or media controls. Printing standalone HTML also
shows the final state. Posters/companions stay static; private notes never export.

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
   some always visible; order the rest differently from stacking. Try every list
   control, Cancel, Apply, Undo/Redo, object deletion, duplicate/reorder slides,
   paste, Save and fresh-process reopen. Geometry/styles/order should be exact.
2. Present from first/current slide. Check step 0, all reveals, reverse reveals,
   previous-slide completed state, forward re-entry, Home/End and deck boundaries.
   Check private step/notes, static next preview, timer start/pause/reset and
   whole-session Escape from both windows, including active media/HTML.
3. Tab across the audience: hidden media actions must be skipped. Reveal muted
   media/HTML: only explicit Play/Interact activates it. Player/plot controls must
   not advance the sequence. Compare native behavior with exported offline HTML.
4. Export PDF: exactly one complete final-state page per slide with static
   companions/posters, no controls or notes. Compare thumbnails/next preview.
   Include partial/fully off-slide objects in the sequence; they stay clipped.
5. In light/dark appearance resize the window and both panels. Read the complete
   left ruler labels, especially 0.25/0.75; labels align with ticks and stay clear
   of graduation/projection lines, including Show all objects.
6. A new window starts with Snap to objects and slide enabled. Toggle it, try
   all reference points and Alt-drag. Toggling/referencing must not move objects
   or add history; typed coordinates, resizing and nudges stay exact.

Automated events supplement physical input/display acceptance. No 1.4 Flatpak
installation, tag, release publication or 1.5 work is authorized here.
