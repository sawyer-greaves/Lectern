# Handoff prompt: implement Lectern 1.4

Ask the next chat to read this file and follow its implementation instructions.
This chat prepares the handoff; it does not implement 1.4.

---

Work in `/home/sawyer-greaves/repos/Lectern`. Begin implementing **version 1.4 —
ordered object appearances**, limited to the scope below. The user explicitly
requested this handoff after 1.3 and said compatibility with older presentations
is not required. Explain intended files and approach before editing, then proceed
within the existing offline/native testing permissions. Ask about a material
ambiguity if needed, while continuing independent work. Do not add other effects
or later roadmap features.

## Read and preserve the actual checkout

Read AGENTS.md and SPEC.md first (latest sections override historical milestones),
latest NOTES.md results, docs/ROADMAP.md, docs/CANVAS.md, docs/RICH_TEXT.md,
docs/PRESENTER.md, docs/EXPORT.md, docs/VIDEO.md, docs/INTERACTIVE_HTML.md,
docs/PROJECT_FORMAT.md, docs/VISUAL_EDITOR.md and docs/HELP.md. Read dev/README.md
and packaging/flatpak/README.md for the existing tooling and approval limits.

Inspect git status/log and current code before changing files. Continue current
main; do not reset to a release or assume the handoff's checkout is still clean.
The preceding work prepares/releases/installs 1.3.0 under the user's explicit
request; consult the final NOTES entry and GitHub/tag state for observed outcomes,
exact source/bundle identities and installed checks. Preserve published tags and
release assets. Normal focused commits and pushes to existing origin/main are
authorized. No force-push or separate CLI login.

The selected user SVG is assets/icons/candidates/podium-contrasting-edge.svg,
SHA256 `65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74` at this
handoff. Preserve these bytes or any newer user update; retain alternatives.
The native development app remains separate from the installed distribution app:
`org.example.Lectern.Devel` versus `io.github.sawyer_greaves.Lectern`.

## The user's complete animation request

> The only "animation" I want is the ability to have objects appear in a certain
> order on a given slide.

Implement instant, ordered reveals of whole slide objects. No fade, movement,
scale, disappearance effects, timed/autoplay sequence, slide transition, animation
library, timeline or per-word/per-bullet animation. Backward compatibility and
legacy migration are explicitly unnecessary. Use versioned validation and keep
original files safe; no silent rewriting on Open.

Use the following minimal behavior as the implementation starting point. Routine
UI/data choices are within this scope; do not turn them into new feature work.

1. **Author an order.** Objects are always visible unless assigned to the slide's
   appearance sequence. Give the native editor a clear list/control to add/remove
   whole objects and move them earlier/later, showing their reveal number.
   Reveal order is independent of stacking order. One ordered object appears on
   each forward advance; no grouping/effect options are needed. All supported
   authored object kinds use the same rule. Shared template/header/footer/roadmap
   decorations remain derived and visible, outside object appearance ordering.
2. **Keep editing usable.** Normal editing and static slide thumbnails show all
   objects. Hidden-in-presentation objects remain selectable/editable in the
   authoring UI; any step numbering is editor-only. Preserve the off-slide object
   selector/recovery, bounded geometry, native rich-text toolbar, exact numeric
   editing, reference behavior, snapping and its Alt bypass. Appearance metadata
   must not move, resize or restyle objects.
3. **Present deterministically.** Entering a slide normally starts with its
   ordered objects hidden and unassigned objects visible. Forward reveals the
   next assigned object, then advances slides after the sequence is complete.
   Backward reverses reveals before going to the previous slide; entering the
   previous slide backward shows its completed state. Retain existing navigation
   keys and controls. Explicit jumps/start-current should have a documented,
   consistent initial state. Show the presenter which step they are on without
   leaking private notes to the audience. Use the existing next-slide preview as
   a static final-state preview; no new playback editor is required.
4. **Share behavior with HTML.** Native audience and exported standalone HTML
   must use the same reveal semantics/order. Reveal state is transient and never
   dirties/saves the deck. Controls/media interaction do not accidentally advance
   the sequence. A hidden object cannot receive focus or activate playback/HTML.
   Revealing media never autoplays it or executes imported HTML: existing explicit
   activation and isolation remain. Preserve whole-presentation Escape, including
   during interaction, plus notes privacy and existing timer/pause/reset behavior.
5. **Keep PDF static.** Export one final-state page per slide with all objects
   visible subject to ordinary paper clipping. No page-per-step option. Static
   companions/posters remain for interactive HTML/video, with no media controls
   in PDF. Thumbnails/static next preview use that same final state. Fully
   off-slide objects remain clipped even if assigned a reveal step; do not move
   them or silently reorder the authored sequence.
6. **Validate and preserve history.** Rust owns bounded, validated order data
   referencing real objects on that slide. Reject duplicate/dangling references
   atomically. Ordering edits are undoable, persist through restart and integrate
   with delete, object/slide duplication, clipboard and reordering. Deleting an
   object removes its appearance reference atomically; slide duplication remaps
   IDs consistently. Pasted objects may start always visible, avoiding sequence
   collisions. Ordinary stacking changes do not alter reveal order. Retain
   source/asset limits and plain data-only persistence; no executable expressions.

If an existing navigation/media interaction prevents the above behavior, explain
the concrete conflict before expanding scope. Do not implement ZIP/project-owned
assets, GUI design editors, citations or other animations as incidental work.

## Workflow and boundaries

Use the existing rootless development image `localhost/lectern-dev:video`, offline
by default through dev/cargo.sh. No dependency/library download or installation,
new integration, sandbox expansion, display setting change, sound-output,
camera/microphone test or physical printer. Keep the existing selected-directory
portal workflow and finished app permissions. New downloads/installations and
integration changes require separate manual approval; do not ask again for
already-authorized reversible implementation or existing native diagnostics.

The prior 1.3 release/install request applies to 1.3. It does not authorize an
automatic 1.4 release, replacement installation or tag. Preserve the installed
app for comparison. Build/test 1.4 natively, supply exact manual checks, and stop
for the user's testing before new release/install work.

List intended files before editing. Prefer small reviewable changes. Record dated
commands, failures, observed results and outstanding manual checks in NOTES.md;
update SPEC/AGENTS/Help/format/presenter/export documentation as behavior lands.
Make focused validated commits and normal pushes to existing origin/main.

## Checks and completion gate

Standard commands from the repository root:

```sh
bash dev/cargo.sh test --locked
node dev/tests/geometry.test.cjs
node dev/tests/inline-editor.test.cjs
node dev/tests/math.test.cjs
node dev/tests/interactive.test.cjs
bash dev/cargo.sh build --locked
```

The 1.3 source baseline passed 104 Rust and 20 direct JavaScript tests. These
are historical observations, not passes for changed 1.4 code. Add focused reveal
state/navigation/model tests rather than assertions that merely mirror UI code.
Keep the offline build warning-free. Preserve logs and generated fixtures under
.cache; diagnose failures within existing tools, without fetching dependencies.
Do not rebuild while a native diagnostic runs: fresh-process checks must use
that exact executable. Test flags require LECTERN_VERIFY_RENDER=1.

Use the approved app-only native diagnostics/captures and muted media fixtures.
The 1.3 focused commands use LECTERN_VERIFY_1_3=1 and LECTERN_VERIFY_1_2=1.
Existing native checks are examples, not substitutes for new reveal verification.
Installed diagnostics use app-private working directories, explicit disposable
LECTERN_VERIFY_DIRECTORY where needed and the GTK capture fallback; no blanket
home/host grant. Never use personal projects as disposable data.

Required new checks: no-reveal slide; several ordered/unassigned objects;
forward/back/start-current/jump/end boundaries; resetting on re-entry; order and
z-order independence; exact undo/cancel/save/restart; delete/duplicate/paste ID
handling and atomic invalid orders; native audience/HTML parity; hidden controls
inaccessible; explicit muted media/isolated HTML behavior; notes privacy/timer/
whole-session Escape; final-state one-page PDF and thumbnail/next preview;
negative/fully off-slide geometry and guide exclusion. Verify the real native
UI in light/dark and different pane widths. Physical input/presentation hardware
remain user acceptance checks; distinguish them from synthetic events.

Finish this narrow implementation or identify a concrete unresolved issue with
evidence. Supply a working offline build, accurate docs, focused commits/pushes
and a short manual acceptance guide, then stop for user testing. Do not claim
manual acceptance from automated tests or begin version 1.5.
