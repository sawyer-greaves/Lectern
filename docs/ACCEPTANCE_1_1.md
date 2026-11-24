# Lectern 1.1 development acceptance

This checkout implements the 1.1 editing-polish handoff. Installed stable 1.0.1
remains available. No 1.1 Flatpak installation or release is authorized here.
R02 drag ghosting remains unresolved: native synthetic frame probes have not
reproduced the intermittent artifact. Report conditions if it reappears.
Programmatic appearance switching during screenshot diagnostics also produced
blank paper in both widget and exact-window captures; a fresh dark startup
rendered the complete deck. This is an unresolved rendering observation, not a
claimed fix or proof of a normal-launch regression. Check live appearance changes
manually with a saved disposable deck, retaining the log if content disappears.

## Build and recovery

From the repository root, using the existing approved offline container:

```sh
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs dev/tests/interactive.test.cjs
```

Expected: tests pass and build exits zero without compiler warnings. Retain logs
on failure; do not fetch dependencies, install tools or alter sandbox permissions.
Launch the development app, separate from installed Lectern:

```sh
./target/debug/lectern
```

Use disposable projects and nonpersonal media. Close older development instances.
No display reconfiguration, sound-output or hardware tests are needed.
An initial native video regression timed out settling; a detailed rerun passed
all video/source/history/reopen checks. Its cause was not established. Include
rapid preview close/reopen and source replacement in your media spot check.

## Manual acceptance

1. Resize the window and both dividers in light/dark app appearances. The
   reference rectangle should fill the inspector width, with nine usable mouse/
   keyboard points. Switching points changes X/Y only: no dirty flag, geometry
   or undo step. Try top-left 0/0, bottom-right 1/1, independent Width/Height,
   bounds rejection/correction, Escape/blank-area field commit and panel scroll.
   The left ruler/paper and right paper/inspector gaps should look balanced;
   paper stays 16:9, guides align and pointer dragging tracks the object.
2. Drag/resize overlapping text, equations and figures slowly/quickly in both
   directions at several pane widths. Cancel with Escape and undo completed
   gestures: exact restoration, no ghost edges. R02 is not claimed fixed; record
   object type, appearance, widths, motion and whether it occurs during/after
   movement if you reproduce it.
3. Hover video/HTML figures without selecting them: upper-edge Preview/Interact
   appears, then disappears on leaving. Selection alone should not pin it open.
   Tab focus reveals the action too; Enter/Space explicitly activates it.
   Confirm dragging/selection and native inspector alternatives work. No playback
   or imported HTML starts on hover. Check the native audience and a moved,
   reopened standalone HTML export. PDF contains only posters/companions and no
   action labels. Close/Escape cleanup and private notes remain as accepted.
4. Save primary button uses ordinary Save. Its arrow offers Save As; the
   presentation menu has no Save As duplicate. Ctrl+S and Ctrl+Shift+S retain
   their operations. Try first save, overwrite refusal/confirmation, cancel
   name/parent pickers, Save As, Rename and Save, unsaved-work prompts, then
   restart/reopen. Keep original sources available for linked media.
5. Select Text and Equation. Choose named colors alongside the custom swatch.
   Theme choices follow the presentation theme; Custom freezes the resolved
   color, even if it equals a role. A text-style-bound object says inherited;
   choosing a named role overrides only color, even when choosing the current
   role. Use text style color restores only that inheritance. Font/size overrides
   stay intact. Equation Background retains its theme behavior. Switch
   themes, undo/redo each choice, save/reopen, inspect thumbnails and HTML/PDF.
6. Spot-check accepted Markdown/inline math, unique macros, clipboard, stacking,
   thumbnail reorder, linked-source refresh/relink, notes and presentation Escape.

Passing automated checks does not replace these user acceptance exercises.

## Native generated-data diagnostics

These use the existing approved app-only native workflow and `.cache` fixtures:

```sh
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_1=1 ./target/debug/lectern
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_1=1 LECTERN_VERIFY_1_1_CONTROLS=1 ./target/debug/lectern
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_1=1 LECTERN_VERIFY_1_1_MEDIA=1 ./target/debug/lectern
```

The first captures synthetic drag paths; inspect `.cache/screenshots/v11-drag-*`.
The second exercises native color/reference/history controls and disposable
HTML/PDF export. The third checks native hiding/focus reveal in editor, audience and reopened
HTML, plus PDF hiding and no hover/focus activation. Physical hover remains a
manual check: this desktop's compositor did not honor XTest pointer coordinates.
The experimental `LECTERN_VERIFY_1_1_POINTER=1` option additionally moves the
pointer only inside exact PID/title-matched Lectern windows; its targeting guards
remain intact and it fails if the compositor places the pointer elsewhere.
Keep input idle for that optional check; no playback clicks or sound are sent.
Expected: corresponding `1.1 … CHECK PASSED` marker and exit zero. Retain failure
logs and fixture paths; diagnose without changing system settings/permissions.

README capture fixture (same approved app-only capture scope):

```sh
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_1=1 LECTERN_VERIFY_1_1_SCREENSHOTS=1 ./target/debug/lectern
```

Expected: `1.1 SCREENSHOTS CHECK PASSED`, unchanged unsaved sample deck and four
`.cache/screenshots/v11-{editor,picker}-{light,dark}-window.png` files. These contain
only the actual app and nonpersonal sample content, with no project paths.
The existing X11 helper reads only the exact PID/title-matched client window,
never the desktop/root, with bounded dimensions and no input injection. This
reads actual client-window pixels instead of relying on GTK widget snapshots. For a fresh dark-only run,
add `LECTERN_VERIFY_APPEARANCE=dark` and
`LECTERN_VERIFY_1_1_SCREENSHOT_APPEARANCE=dark` to that command. Copy reviewed PNGs
unchanged into `docs/screenshots/` for GitHub's README.
