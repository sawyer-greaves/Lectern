# Handoff prompt: implement Lectern 1.1

Copy the prompt below into a new chat, or ask that chat to read this file and
follow it. This is a prepared implementation prompt; no 1.1 code was changed in
the chat that wrote it.

---

Work in `/home/sawyer-greaves/repos/Lectern`. Begin implementing **version 1.1 —
everyday editing polish**, using the seven items below. This prompt authorizes
implementation of this scope in this new chat; explain the intended files and
approach before editing, then proceed without asking for the same implementation
authorization again. Do not start later roadmap versions.

Read before working:

- `AGENTS.md`, `SPEC.md`, the latest relevant entries in `NOTES.md`.
- `docs/ROADMAP.md`, especially the 1.1 scope and current later-release order.
- `docs/VISUAL_EDITOR.md`, `docs/CUSTOMIZATION.md`, `docs/TEMPLATES.md` and
  `docs/PROJECT_FORMAT.md`.
- `docs/VIDEO.md`, `docs/INTERACTIVE_HTML.md`, `docs/PRESENTER.md`,
  `docs/EXPORT.md` and `docs/HELP.md`.
- `dev/README.md` and `packaging/flatpak/README.md` for the approved workflow.
- Additional relevant documentation/code as needed. Some older guide sections
  describe historical milestones; use the latest SPEC/NOTES/roadmap context.

## Checkpoint and source control

- `main` is the working branch, normally pushed to `origin/main`. Read current
  `git status` and `git log` first; preserve changes made since this handoff.
  Do not reset the tree to a release tag or assume it is still clean.
- v1.0.0 and v1.0.1 are accepted and published. Current installed stable app is
  1.0.1, ID `io.github.sawyer_greaves.Lectern`. Tag `v1.0.1` points to source commit
  `3f2bdd9ed32d0c322ffd749e5ffc6c3d0c52aa6d`; later main commits contain notes and
  roadmap/handoff updates. Use current main, not the older tag, as the starting
  checkout. Do not overwrite published tags/assets or force-push.
- Keep the accepted installed app available. The native development app is
  separate (`org.example.Lectern.Devel`, `target/debug/lectern`).
- User-selected icon: `assets/icons/candidates/podium-contrasting-edge.svg`.
  The accepted updated SVG hash was
  `9c5010af1e9d1fb1f5307650072f91e2f55f6ca341efe697cf2d89968544021d`.
  Preserve its bytes and any newer user changes; retain icon alternatives.
- Make focused commits and normal pushes to existing origin/main under standing
  authorization. Record dated commands, failures, observed outcomes and remaining
  acceptance checks in NOTES.md. Keep documentation accurate as changes land.

## Implement only these seven requests

1. **R02 — Drag ghosting/tearing.** Investigate stale bounding-box edges left
   briefly while dragging. The user could not consistently reproduce it and it
   was deferred from 1.0. Capture evidence in the real native app before choosing
   a fix. Preserve smooth dragging, selection, bounds, cancellation and exact
   undo. If unreproduced, report that honestly with attempted conditions; do not
   invent a fix or silently declare the item complete.
2. **R19 — Responsive reference selector.** Make its representative rectangle
   resize with available inspector width while staying centered. Keep all nine
   points usable with mouse and keyboard. Reference changes alter X/Y readouts
   only, never object geometry, document dirty state or history.
3. **R20 — Stage spacing.** Reduce excess right-side space between the paper and
   inspector, balancing the left paper/ruler/thumbnail-panel side. Inspect the
   actual layout at different window/pane widths; preserve the 16:9 paper,
   ruler alignment, accurate hit testing and slide coordinates.
4. **R11 — Media action placement.** Move video Preview and HTML Interact away
   from the figure center into consistent edge/adjacent controls. Retain explicit
   activation, selection/drag access, useful keyboard access and inspector
   alternatives. Check affected editor/audience/export surfaces; do not add
   autoplay or weaken imported-HTML isolation.
5. **R15 — Save dropdown.** Primary click still performs Save. Add a dropdown
   with Save As, and remove Save As from the three-line menu. Preserve shortcuts,
   unsaved-change prompts, overwrite protection, rename behavior and portal
   parent selection/cancellation. Reuse the existing document operations.
6. **R08 — Named theme colors.** Add named theme-role choices alongside custom
   colors in the native picker workflow. Use existing explicit palette bindings
   and per-property overrides; do not guess role intent from equal hex values.
   Make inherited/role-bound versus fixed color understandable. Preserve theme
   switching, undo/redo, persistence, text presets/font overrides and common
   editor/thumbnail/HTML/PDF resolution. Review supported color targets first.
7. **R18 — README screenshots.** After the UI work, capture the actual app with
   a disposable representative deck and no personal data. Add repository-hosted
   screenshots and short descriptions that render on GitHub. Use approved
   app-only captures, not synthetic images or whole-desktop screenshots.

Suggested work order: R02 investigation, R19/R20, R11/R15, R08, then R18.
Use judgment for routine implementation details. A new document model is not
planned for 1.1. If existing role binding or another item cannot meet the request
without a substantial schema/editor redesign, explain the concrete issue before
expanding scope. Do not substitute static swatches for requested role semantics.

## Preserve accepted behavior

- Rust owns validated structured state. No rendered HTML persisted. Keep themes,
  templates and content separate; branding/logos/numbering/roadmap remain derived.
  Template changes never reposition/resize existing objects.
- One blank startup slide; New only in the menu, Open in menu and toolbar;
  Undo/Redo icons; Presenter notes beside Present; Add Slide/Assign Section.
- In-place Markdown, active-span syntax and arrow entry into inline math;
  offline KaTeX/macros (use a unique command for macro-isolation tests, not `\R`).
- Font inheritance/overrides; Enter/focus-loss commits, immediate steppers,
  focus-only wheel changes; Escape/blank inspector clicks commit, preserve
  selection and scroll. Plain arrow nudges leave field/caret editing intact.
- Current on-slide bounds still apply in 1.1. Error:
  `Cannot place object out of bounds`, shown near X/Y. Preserve independent
  Width/Height, reference precision, Shift aspect ratio and proportional media
  resize/Fit behavior, including at slide bounds.
- Clipboard, stacking, thumbnail drag/menu/reorder, derived numbering and exact
  undo/redo; no thumbnail heading/captions or redundant Inspector heading.
- Linked static figures, single-page PDF validation, media posters, muted/loop
  settings, refresh/atomic replacement/missing/relink and offline reopen.
- Isolated offline interactive HTML, static companions and explicit interaction.
  No imported code in the editor bridge, file/network access or Python runtime.
- Private notes; presenter next preview, timer and whole-session Escape.
  HTML/PDF exclude notes; exports freeze assets/fonts/math and remain offline.
- Native light/dark surfaces, aligned rulers and readable code/task styling.

Later work stays deferred: unified rich text/math, code-font/multiline/list/Tab
changes, removing floating text controls, off-slide placement/snapping, animations,
owned assets/ZIP, GUI design editors and BibTeX citations. The revised roadmap is
1.2 rich text, 1.3 canvas, 1.4 animation, 1.5 portability, 1.6 design editors,
1.7 citations. Do not implement those as incidental polish.

## Workflow, tools and permissions

Continue this desktop-chat/rootless-container workflow; no separate CLI login.
Offline by default, existing image `localhost/lectern-dev:video`.

Standard commands from the repository root:

```sh
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
```

Expected: relevant tests pass and warning-free offline build. On failure, retain
logs, diagnose within the current environment and report evidence; do not fetch
or install software as a workaround. Software installation, dependency downloads
and new desktop integrations require manual approval. Do not broaden mounts,
network/bus/filesystem grants, use sudo, disable isolation or run cleanup removal
mode. If tools change, keep cleanup tooling consistent using dry-run/safety tests.

Existing approved native editor/math/figure/template diagnostics, app-only
captures, muted video/interactive/export checks and documented test clipboard
replacement remain available as recorded in AGENTS.md. Read the matching guide
before running a diagnostic; use disposable data and retain failing logs. No
physical printer, sound-output, camera/microphone or display-reconfiguration tests.
Do not use personal/manual acceptance projects as disposable fixtures.

Last observed baseline: 100 Rust tests and 12 JavaScript tests passed before the
icon-only update; warning-free native/offline SDK builds; all recorded installed
feature/portal checks and user real-picker acceptance passed. 1.0.1 repeated the
icon/source checks and installed startup smoke, not the entire feature suite.
These are historical results, not results for your changed 1.1 code. Known PDF
Poppler Type 3 bounding-box warnings and diagnostic sample equation-box clipping
are documented; do not claim them fixed by unrelated work. The installed runtime
font workaround and document-portal locking/origin/parent-picker fixes must stay.

## Verification and completion gate

Run tests appropriate to the changes; avoid repeated full suites without a new
reason. Verify pointer/keyboard behavior and light/dark layout with the real
native app, not only source assertions. Exercise color-role switching/history/
save-reopen and shared exports, media controls/isolation, reference no-op and
geometry accuracy, inspector focus/scroll, and Save/Save As/rename/cancel paths.
Use existing diagnostics and add focused checks where they expose real risks.

Finish the seven-item implementation or clearly identify a genuinely unresolved
item with evidence. Supply a working offline build, screenshots, updated docs,
focused commits/pushes and specific manual acceptance instructions. Then stop
for the user's testing/approval. Do not treat passing automated checks as manual
acceptance. Do not replace the accepted installed stable app, tag/publish 1.1,
change the sandbox or start 1.2+ as part of this handoff. If installed-candidate
verification is needed, prepare the exact bundle and narrowly scoped test plan
for review first, keeping the accepted development/stable app available.
