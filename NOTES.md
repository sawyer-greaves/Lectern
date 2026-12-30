# Lectern development notes

`SPEC.md` is authoritative. Status: **Milestones 0–6 and subsequent refinements
accepted; video object implementation authorized before Milestone 7**.
Build-container isolation is verified; the desktop chat retains
broader read access as recorded in `SPEC.md` section 10.
Dates use the user's America/Denver timezone.

## 2026-11-20 — Initial inspection (observed)

- `/etc/os-release`: Ubuntu 26.04.1 LTS (Resolute), x86-64.
- Session environment: GNOME, Wayland (`wayland-0`), with `DISPLAY=:0`.
  Environment variables alone do not establish permission to connect to a GUI.
- Git 2.53.0, GCC 15.2.0, pkg-config 2.5.1, Meson 1.10.1, Ninja 1.13.2,
  Flatpak 1.16.6, and Bubblewrap 0.11.1 are available.
- `rustc`, `cargo`, `rustup`, `podman`, `docker`, `flatpak-builder`, and
  `blueprint-compiler` were not found on PATH.
- `pkg-config --modversion` failed separately for `gtk4`, `libadwaita-1`, and
  `webkitgtk-6.0`: their development metadata was not available.
- GNOME Platform runtimes 50 and 51 are installed. No GNOME SDK appeared in
  `flatpak list --runtime --columns=application,branch,arch`.
- Local APT candidates: Rust/Cargo 1.93.1, GTK development library 4.22.4,
  Libadwaita development library 1.9.1, Podman 5.7.0. These are package-index
  observations, not installed or build-tested versions.
- A read-only host simulation of installing Rust/GTK reported 49 new packages
  and 3 upgrades. The approved container approach avoids those host GTK upgrades.
- Initial Git state: `main`, tracked `README.md` deleted, `SPEC.md` untracked.
  These user changes have been preserved.

### Isolation inspection (observed)

- Process label: `bwrap//&unpriv_bwrap (enforce)`.
- `NoNewPrivs: 1`, `Seccomp: 2`; effective, permitted, and bounding capabilities
  were all zero in `/proc/self/status`.
- `findmnt` showed the project and host `/tmp` writable, with the root mount
  read-only. The project's `.git` is separately mounted read-only; `.agents`,
  `.codex`, and `.aws` are separately masked read-only.
- Host personal directory paths remain visible under the read-only root mount.
  Only directory metadata was checked; personal file contents were not opened.
- `/run/user/1000` is visible read-only. A read-only socket mount is not itself
  a guarantee that connecting to the socket is prevented.
- Docker and Podman engine sockets were absent at their standard system paths.
- Conclusion: current command execution has enforced write restrictions, but
  project-only read isolation has **not** been established. A build container
  alone would not change the parent agent's access.

### Diagnostic commands executed

Commands included the following (loops were used for the individual tools and
libraries). All were inspection commands; APT used simulation only.

```bash
cat /etc/os-release
uname -m
git status --short --branch
git log -1 --format='%h %s'
command -v rustc cargo rustup podman docker bwrap
pkg-config --modversion gtk4
pkg-config --modversion libadwaita-1
pkg-config --modversion webkitgtk-6.0
flatpak list --runtime --columns=application,branch,arch
apt-cache policy rustc cargo libgtk-4-dev libadwaita-1-dev podman bubblewrap
apt-get --simulate --no-install-recommends install rustc cargo libgtk-4-dev libadwaita-1-dev
apt-get --simulate install podman
id
cat /proc/self/attr/current
rg '^(NoNewPrivs|Seccomp|Cap(Inh|Prm|Eff|Bnd|Amb)):' /proc/self/status
findmnt --raw --noheadings --output TARGET,FSTYPE,OPTIONS
findmnt -T /home/sawyer-greaves/repos/Lectern -o TARGET,FSTYPE,OPTIONS
findmnt -T /home/sawyer-greaves -o TARGET,FSTYPE,OPTIONS
```

The first mount-inspection attempts used incompatible `findmnt` arguments and
failed. The successful commands above supplied the recorded mount findings.
Successful inspection prints versions and mount flags; a missing command or
pkg-config package means the corresponding dependency is not yet available.
Do not try to fix this by expanding host access or installing packages without
approval; follow `dev/README.md`.

## 2026-11-20 — Approved setup preparation

User approval: "Yes, I approve the Milestone 0 file plan and rootless Podman
approach. Please proceed, keeping software installation and desktop integration
subject to manual approval."

Prepared `AGENTS.md`, `.gitignore`, `dev/Containerfile`, `dev/README.md`, and this
log. The container recipe uses Ubuntu 26.04 and a non-root development user.
Application source files remain deferred until isolation is verified.

Additional observations:

- `newuidmap`, `newgidmap`, `slirp4netns`, and `pasta` were not found on PATH.
- `getsubids` was unavailable, so subordinate UID/GID ranges were not verified.
- Podman, uidmap, and slirp4netns have candidates in the local Ubuntu index.
- The exact host simulation `apt-get --simulate install podman uidmap
  slirp4netns` reported 23 new packages, zero upgrades, and zero removals.
- Existing Codex CLI reports `0.171.0-alpha.13`; its help was inspected without
  logging in or changing configuration. It reported an inability to create PATH
  aliases on the read-only filesystem. No agent process was started.
- Available tools in this chat do not expose an operation to relocate its
  filesystem/shell execution into a Podman container. An independently started
  container does not change this chat's boundary.

### Milestone 0 acceptance checklist

- [x] Manually approve and complete host Podman installation.
- [x] Verify rootless Podman, subordinate IDs, and storage configuration.
- [x] Manually approve image download and installation of image dependencies.
- [x] Inspect actual runtime mounts and privileges; verify personal host paths
      and engine sockets are absent and networking is disabled.
- [x] Establish and document the revised desktop-edit/container-build workflow.
      Full project-only isolation of the desktop chat is not established.
- [x] Create minimal Rust/GTK4/Libadwaita application and lock dependencies.
- [x] Build successfully with documented commands.
- [x] Manually approve narrowly scoped desktop integration.
- [x] Observe a native window and verify system light/dark preference behavior.
- [x] Record results and obtain user approval before Milestone 1.

No application build, launch, container runtime check, or appearance check has
passed yet. See subsequent entries for installation results.

## 2026-11-20 — Host installation blocked (observed)

After preparing the approved setup files, requested manual elevated execution
of this exact command through the command approval mechanism:

```bash
sudo -n apt-get update && sudo -n apt-get install -y podman uidmap slirp4netns
```

It exited with status 1 before APT ran:

```text
sudo: The "no new privileges" flag is set, which prevents sudo from running as root.
sudo: If sudo is running in a container, you may need to adjust the container configuration to disable the flag.
```

This is an execution-environment restriction, not an APT package failure.
No package installation or package-index refresh succeeded. Do not follow the
generic sudo suggestion to weaken this session's isolation. The user must run
the two host installation commands from section 1 of `dev/README.md` in a normal
Ubuntu terminal, with their own manual review and administrator authentication.
If that fails, retain the error for diagnosis. Once installed, resume rootless
verification; image building still needs its own software-installation approval.

Application source files remain uncreated because the approved prerequisite,
verified development isolation, is not yet satisfied. Milestone 0 remains open.

### Setup-file validation (observed)

- Checked all five prepared files: final newlines present; no trailing
  whitespace.
- Parsed the fenced Bash examples and passed each to `bash -n`: 2 examples in
  `NOTES.md` and 6 in `dev/README.md` passed syntax checks. These checks did not
  execute the example commands or validate Podman behavior.
- `git diff --check` exited zero. Untracked prepared files were covered by the
  separate file checks above because Git's ordinary diff excludes them.
- No container image was downloaded or built, and no desktop integration was
  attempted. Containerfile runtime correctness remains unverified.

## 2026-11-20 — Rootless Podman and container verification

The user reported that the two host APT commands completed successfully.
`dpkg-query` confirmed installed Podman 5.7.0, uidmap 4.17.4, and slirp4netns
1.3.3. `getsubids sawyer-greaves` and `getsubids -g sawyer-greaves` both reported
a range starting at 100000 with 65536 IDs.

Initial Podman calls from the default command sandbox failed because
`/run/user/1000` was read-only. A manually requested outside-sandbox diagnostic
then failed with `newuidmap: write to uid_map failed: Operation not permitted`.
The user ran `podman info --format 'rootless={{.Host.Security.Rootless}}'` in a
normal terminal and supplied `rootless=true`. After that initialization, a
subsequent manually requested host diagnostic succeeded directly:

```bash
podman info --format json
podman image inspect localhost/lectern-dev:milestone0 --format '{{.ID}} {{.Labels}}'
```

Observed: rootless true, UID/GID maps of host 1000 plus subordinate range
100000:65536, overlay storage, cgroup v2, seccomp enabled. The engine socket now
exists in the host runtime directory; it is not exposed to the containers.
The Podman information reported `apparmorEnabled: false`; do not claim AppArmor
is an additional development-container boundary. No host security settings
were changed by the agent.

The user manually built the image using `dev/Containerfile` after being told
it downloads Ubuntu and installs development dependencies in the image. They
provided successful verification output. The agent then directly ran
`bash dev/verify-container.sh` through the host command approval mechanism and
reviewed its full mount output. Both the script and all its checks exited zero.

Verified development-image ID:
`29b1a41959a0a07818a088ccac163b6c4c8b02ccec250746840fbafd16388c8e`.

Observed runtime evidence:

- UID/GID 10001 inside the container; zero effective/bounding capabilities;
  `NoNewPrivs: 1`.
- Only `/workspace` (the project, writable) and `/workspace/.git` (read-only)
  are host user-data mounts. Other listed mounts are standard container mounts.
  Overlay backing paths name Podman's storage, not mounts of the host home.
- Host home, host runtime directory, Docker/Podman sockets absent at the checked
  paths. Network namespace has only loopback and no default IPv4 route.
- Rust 1.93.1, Cargo 1.93.1, GTK 4.22.4, Libadwaita 1.9.1 available in the image.
- User namespace maps are relative to the outer rootless Podman namespace:
  container UID 10001 maps to outer UID 0, which maps to host UID 1000. This does
  not mean the development user is host root.

## 2026-11-20 — Future cleanup script

The user explicitly requested a script to remove unnecessary development tools
after the project is finished. Added `dev/cleanup-development.sh` and focused
safety tests in `dev/tests/test_cleanup.py`; updated `AGENTS.md` and
`dev/README.md` with usage and maintenance rules.

Verified installation provenance in `/var/log/apt/history.log`: transaction
starting 2026-11-20 21:24:54, command `apt-get install podman uidmap slirp4netns`,
23 newly installed packages, matching the earlier pre-install simulation.
The cleanup script records their exact architectures. Pre-existing tools are
outside its removal list.

Read-only APT simulations found:

- Removing only podman/uidmap/slirp4netns proposed 10 new i386 packages as
  replacements. This plan was not executed.
- Removing the complete recorded group proposed exactly 23 removals, no new
  installations, no upgrades, and no other removals.
- `bash dev/cleanup-development.sh --dry-run` exited zero with the latter
  preview and explicitly reported no removals performed.

The script defaults to preview, refuses unexpected simulated package actions,
avoids autoremove/purge, requires a terminal and typed confirmation for apply,
and retains APT's own confirmation. It refuses apply if Podman has containers.
Its optional image removal is limited to the named, labelled development/agent
images, without force or parent pruning. Project data, caches, and volumes stay.

`PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s dev/tests -v` passed
14 tests, including unsafe dependency plans, foreign architectures, failed
simulation, missing packages, conflicting modes, terminal/confirmation guards,
existing containers, image labels, scoped removal, and image-removal order.
The tests fake all APT, sudo, and Podman operations. No real apply/removal mode
was run. ShellCheck is unavailable; it was not installed.

## 2026-11-20 — Isolated agent image and offline sandbox test

Prepared `dev/Agent.Containerfile` and `dev/run-agent.sh`. Through the manual
command-approval mechanism, copied only the already-installed Codex executable
and Bubblewrap executable into a new image based on the local development image.
The build used `--pull=never --network=none`; no packages were downloaded and no
login, model call, or desktop integration was performed.

Source executable SHA-256 values:

- Codex (`/usr/lib/chatgpt/resources/codex`):
  `63279cf1860a285495fa0bad3c40f5eb38c3487f7425adb603bcbd49175fcaf8`.
- Bubblewrap (`/usr/bin/bwrap`):
  `523da3e7399044be5163aee6f57a77a6bef7454376e28f0a0627920bae1b76b6`.

Verified agent-image ID:
`1f4522d922c27c7c4b6620cbdeed2fc4fffe2ffa109b274f9940a6cbd96b8a34`.

The offline executable check exited zero: container user 10001, Codex CLI
0.171.0-alpha.13, Bubblewrap 0.11.1. An initial sandbox test using only the
legacy `--sandbox workspace-write` option stopped at argument validation:
this version's diagnostic command requires `--permission-profile`.

Retried with `codex --no-daemon sandbox --permission-profile :workspace --cd
/workspace -- /bin/sh -c ...`. It exited zero and observed all three checks:
a project-cache write succeeded, a write to the container home was denied, and
the host home was absent. The reproducible test is now in
`bash dev/run-agent.sh --check`. The CLI's `login --help` confirmed support for
`--device-auth`. No credentials were accessed or copied.

Still pending: user-initiated login/start in the isolated agent, followed by its
own execution-context check and creation of the minimal app. The launcher keeps
the workspace sandbox and `on-request` approvals, with no host home or desktop
mounts. Login/start explicitly enables outbound NAT networking; it is not a
domain allowlist. Login state uses the separate container-managed
`lectern-agent-home` volume. This desktop chat has not migrated and still has
the previously documented broader host read access.

Milestone 0 remains incomplete: no application source, dependency fetch, native
application build, GUI launch, light/dark check, or user acceptance yet.

### Final verification for this setup step (observed)

- `bash dev/run-agent.sh --check` exited zero with executable versions and the
  nested sandbox proof. It did not authenticate or start an AI agent.
- `bash dev/cleanup-development.sh --dry-run --remove-image` exited zero against
  the real host: 23 recorded package removals proposed, no installations or
  upgrades, and exactly the labelled agent/development images previewed.
  It ended with `PREVIEW ONLY`; no packages, images, or project data were removed.
- Checked all 10 prepared source/documentation files for final newlines and
  trailing whitespace. All shell scripts and fenced Bash examples passed
  `bash -n`. `git diff --check` exited zero; untracked files were covered by the
  separate checks. Existing deleted `README.md` and untracked `SPEC.md` preserved.
- No Git checkpoint was created: this session's Git metadata mount remains
  read-only. No push, release, GUI access, host settings change, or credential
  copy was performed.

## 2026-11-20 — Continue from the desktop chat

The user reported that organization restrictions prevent separate CLI login
and asked to start development from the current chat. Updated `SPEC.md` section
10, `AGENTS.md`, and `dev/README.md` to use this chat for project edits and the
verified rootless development image for dependency fetching and builds. The
optional agent image/launcher remain available but are not prerequisites.
No organization settings, authentication policies, or app permission profiles
were changed, and no alternate credentials were requested.

Security distinction: build processes have only the project as host user data;
this desktop chat retains its previously documented broader read visibility.
This is not project-only agent isolation. The original stronger agent-isolation
arrangement remains unfulfilled; the revised workflow and its limits must be
included in the user's Milestone 0 acceptance review.

Added `Cargo.toml`, generated `Cargo.lock`, and added `src/main.rs` for a minimal
native window, header bar, and welcome message. The development application ID
is `org.example.Lectern.Devel`; distribution identity is deferred to packaging.
The app uses Libadwaita's default system-appearance behavior.

Added `dev/cargo.sh`: uses the local labelled development image, non-root mapped
user 10001, no capabilities, no-new-privileges, project mount and read-only Git
metadata. It never pulls images. Normal Cargo commands run offline with network
disabled; `--fetch` is an explicit manually approved download step. Two compiler
jobs limit resource use. Caches and build output remain in the ignored project
directories `.cache/cargo` and `target`.

Through the manual command-approval mechanism, ran:

```bash
bash dev/cargo.sh --fetch
```

Observed exit zero: Cargo locked 67 dependency packages compatible with Rust
1.93 and downloaded them from crates.io. Direct dependency Libadwaita 0.9.2
resolved GTK4 0.11.5. No host packages were installed. `Cargo.lock` is a versioned
app source file; subsequent fetches preserve an existing lockfile.

Started the network-disabled compilation using:

```bash
bash dev/cargo.sh build --locked
```

Build completion and desktop results will be recorded below. GUI integration
has not yet been approved for this app. Read-only host library resolution and
help-output checks will precede a separately approved native launch.

### Build and host runtime checks (observed)

- `bash dev/cargo.sh build --locked` exited zero inside the network-disabled
  rootless development container. Cargo reported `Finished dev profile` in
  1 minute 38 seconds, with no warnings. Output: `target/debug/lectern`.
- `ldd target/debug/lectern` exited zero; all shared libraries resolved on the
  host, including GTK4 and Libadwaita. No host runtime installation was needed.
- `./target/debug/lectern --help` exited zero and printed GApplication help
  without opening a graphical window.
- Both Cargo files parsed successfully; the lockfile contains Lectern plus
  67 dependency packages. The edited documentation's Bash examples and
  `dev/cargo.sh` passed `bash -n`; whitespace checks passed.
- No new application unit tests were added for the minimal welcome window;
  real compilation and desktop acceptance checks validate this milestone.
  Existing cleanup code/tests were unchanged.

### Desktop acceptance (observed and user-reported)

Through the separate manual desktop command-approval mechanism, launched:

```bash
./target/debug/lectern
```

The native host process started without reported startup errors. No Podman
desktop/bus mounts, host packages, `.desktop` files, or system settings were
installed or changed by the agent. The app uses the existing host GNOME runtime
and is not running inside the build container or a Flatpak sandbox.

The user was asked to verify the welcome window, switch desktop appearance
between light/dark, and close the window. They replied:
"Window opens and both appearance modes work."

After the user closed the window, the launch process exited with status zero
and no terminal errors. The final `git diff --check` also exited zero.

This is the evidence for the visual/appearance acceptance checks; no screenshot
or automated visual inspection was performed. Build and launch verification
does not establish project-only isolation for the desktop coding agent.

Files changed for this step: `Cargo.toml`, `Cargo.lock`, `src/main.rs`,
`dev/cargo.sh`, `SPEC.md`, `AGENTS.md`, `dev/README.md`, and `NOTES.md`.

Milestone 0 is ready for the user's acceptance under the explicitly documented
revised isolation workflow. Stop here. Do not start Milestone 1 until approved.
The next proposal is the slide list, 16:9 WebKit stage, inspector placeholder,
and bundled offline KaTeX; its dependency changes need separate manual review.

## 2026-11-20 — Milestone 0 accepted; Milestone 1 authorized

The user approved Milestone 0 and requested Milestone 1, retaining manual
approval for software installation and desktop integration. Updated operating
rules and `SPEC.md` section 11. Stop before Milestone 2 for user testing/approval.

Read-only host baseline: WebKitGTK 6 and JavaScriptCore 6 runtime packages were
already installed at 2.52.6-0ubuntu0.26.04.1. Their development packages were
absent. These pre-existing host runtime packages must not enter the future
cleanup script's package-removal list.

Through the manual software command-approval mechanism, ran:

```bash
podman build --pull=never --network=slirp4netns:allow_host_loopback=false \
  --tag localhost/lectern-dev:milestone1 --file dev/WebKit.Containerfile dev
python3 dev/vendor-katex.py
bash dev/cargo.sh --resolve
```

All exited zero. New development image ID:
`7becc67fab759a1fa1368d197995ac001be165f5426432336fa0e77c67bbd25b`.
APT installed 77 packages inside that image (49.5 MB download, reported 180 MB
installed), including WebKitGTK 6 development files and native dependencies.
No host package installation or host setting change occurred.

Verified release metadata from the publishers: WebKit6 0.6.1 uses GTK4 0.11 and
GLib 0.22, matching this app. Its fetch added six locked packages: webkit6 0.6.1,
webkit6-sys 0.6.0, javascriptcore6 and javascriptcore6-sys 0.6.0, soup3 and
soup3-sys 0.9.0. Existing compatible lockfile entries were retained.

Bundled KaTeX 0.19.1 from the npm publisher archive after SHA-512 verification.
The vendor script copied only regular JS/CSS/font/license files, never executed
npm hooks, and recorded a SHA-256 manifest in `assets/vendor/katex/provenance.json`.
63 distribution files include all fonts and the MIT license. Build-time GLib
resource compilation embeds the assets in the executable; no runtime vendor
folder or CDN is needed. Download metadata needed a narrowly approved network
exception after the default command sandbox's DNS restrictions blocked it.

Implemented the native three-panel workspace and read-only sample fixtures in
`src/workspace.rs` and `src/samples.rs`, WebKit rendering in `src/stage.rs`, and
resource compilation in `build.rs`. Panels are GTK Paned widgets. Rust validates
the selected sample index; there is no JavaScript-to-native edit bridge or deck
persistence yet. The inspector is a read-only placeholder.

Stage resources are served only from embedded GResources through the strict
`lectern://app/` URI router. WebKit uses an ephemeral session, denies permission
requests/downloads/new windows/external navigation, and disallows arbitrary
file access. The document CSP blocks network connections and permits only
internal scripts, styles, fonts, and images. KaTeX uses `trust: false` and errors
are shown in the stage. WebKit's own process sandbox is not disabled.

Added an opt-in GUI diagnostic (`LECTERN_VERIFY_RENDER=1`) in
`src/verification.rs` and `assets/stage/verify.js`: await real math/font loads,
check fixed 1280×720 geometry and 16:9 fit, move both native dividers, select all
three samples, and snapshot only this app's widget tree to `.cache/screenshots`.
Desktop approval and actual execution are still pending at this point.

Updated the build/verification helpers for the Milestone 1 image. Updated the
future cleanup script to preview the WebKit image before its Milestone 0 base;
its host package list remains unchanged. Real cleanup/removal was not run.

### Initial automated checks (observed)

- Offline Rust build succeeded after installing dependencies in the image.
- `bash dev/cargo.sh test --locked`: four tests passed (HTML/attribute escaping,
  fixture documents/indices, URI traversal/external-file rejection, and the
  internal resource allowlist). Tests do not require a display.
- `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s dev/tests -v`: all
  15 cleanup safety tests passed with faked commands, including descendant image
  ordering. No real sudo/package/image removal was executed.
- The first build reported unused diagnostic members before the verification
  module was wired in; the subsequent build with that module compiled without
  warnings. A later JS font-readiness adjustment requires the final rebuild.

### Native rendering and visual review (observed)

The final offline rebuild succeeded without warnings. The Milestone 1 container
verifier exited zero; full mount output was reviewed again: only the project is
a host user-data mount, Git metadata is read-only, capabilities are zero, and
networking is disabled. Reported native versions: GTK 4.22.4, Libadwaita 1.9.1,
WebKitGTK 2.52.6. Host `ldd` resolved all libraries and `--help` exited zero.

Two explicit desktop-diagnostic attempts with extra parent isolation failed:

- `codex --no-daemon sandbox --include-managed-config --permission-profile
  :workspace --cd ... -- /bin/sh -c 'LECTERN_VERIFY_RENDER=1 ./target/debug/lectern'`
  exited 1 with GTK unable to open the display. Read-only diagnostics showed
  display sockets visible and an empty route table; the network-disabled
  sandbox's connection restrictions prevented display access.
- A temporary Bubblewrap launcher confirmed no default route, but its read-only
  runtime and nested namespace arrangement conflicted with WebKit's own sandbox.
  It exited 134 before rendering. No kernel/host policy was changed and WebKit's
  sandbox was not disabled. The experimental `dev/run-offline.sh` file created
  during this step was removed through an explicit manual approval command;
  no user-authored file was deleted.

Used the reviewed native-host launch workflow instead, through the separate
manual desktop command-approval mechanism:

```bash
LECTERN_VERIFY_RENDER=1 ./target/debug/lectern
```

The final diagnostic exited zero, without startup/runtime errors. It reported:

- Initial slide: 16:9; equation typeset; 4 loaded math fonts; 744×723 viewport;
  9 internal resource requests.
- After moving both dividers: 16:9; equation typeset; 4 fonts; 444×723 viewport;
  9 internal resource requests.
- Second sample: 16:9; equation typeset; 4 fonts; 794×723 viewport; 5 internal
  resource requests.
- Third sample: 16:9; equation typeset; 5 fonts; 794×723 viewport; 6 internal
  resource requests.

Resource counts come from native WebKit resource callbacks; the JavaScript
Performance API does not provide useful custom-scheme resource counts here.
All observed URIs passed the internal allowlist. The native callback releases
its resource-state borrow before test callbacks select another slide.

Reviewed `.cache/screenshots/milestone1.png` and `milestone1-resized.png` with the
image tool. Confirmed the native three-panel layout, selected-slide styling,
typeset integral, diagram, readable inspector, and fitted paper with no clipping
in the default and resized states. Made a small inspector title-order correction
and repeated the native diagnostic after the final adjustments.

Verified all 63 KaTeX distribution files against their recorded SHA-256 hashes.
Rust manifests and Python parsed; JavaScript, shell, and documentation examples
passed syntax checks; whitespace checks and `git diff --check` passed.
The cleanup tests passed 15/15 and the four headless Rust checks passed; cleanup
remains preview-only in real host testing.

The native diagnostic does not disable host networking. Embedded resources,
strict CSP, and native request observations establish that the app loads only
internal stage resources. A fresh-process test with the user temporarily
disconnected is still pending for the explicit offline acceptance check.

Milestone 1 user acceptance remains pending: sample switching, manual divider
dragging/window resizing, and fresh offline rendering. Persistence and object
editing are intentionally deferred. Do not start Milestone 2 without approval.

### User acceptance feedback and workspace fixes

The user confirmed that dividers, window resizing, central rendering, and the
disconnect/reconnect test worked. They reported two issues: arrow keys did not
switch slides, and the left overview used different fonts/colors and omitted
the diagram/equation box. Both were addressed within Milestone 1 workspace
polish; neither was deferred to a later milestone.

The overview previously used simplified native text. Replaced it with real
640×360 textures captured from the current WebKit stage, cropped to the paper
and cached in memory. Added `src/thumbnails.rs` to prepare all three previews
with the existing renderer behind a brief loading overlay, then restore the
selected first slide. There are no additional WebViews or downloads. Removed
the duplicate thumbnail-equation strings and unused native thumbnail styling.

Added `src/navigation.rs` and a window-level capture controller so arrows work
even when the stage has focus. Left/Up/Page Up move backward; Right/Down/Page
Down move forward; Home/End select first/last. Selection does not wrap. Modified
keys and native editable-widget focus are preserved. Milestone 3 must also
disable viewer shortcuts while canvas text is being edited.

Observed checks after these changes:

- Seven Rust tests passed: the previous four plus three navigation tests covering
  directions, ends, invalid/empty selection, Home/End, and modified/unrelated keys.
- The updated offline build completed without warnings.
- The updated native diagnostic exited zero. It verified three populated,
  distinct 640×360 preview textures, exercised the shared keyboard-selection
  path, rendered all three equations, and preserved 16:9 when dividers moved.
- Reviewed the updated full-window capture and individual preview images with
  the image tool. The preview includes the same math typography, colors,
  equation box, and diagram as the main slide.
- This GUI diagnostic did not synthesize physical input; the user was asked to
  retest actual arrow keys after closing older app instances and reopening the
  updated executable. That final feedback is pending at this point.

No dependencies, host packages, or desktop settings were added for these fixes.
The user's successful central/offline-rendering and resizing results remain
recorded; no new network/resource source was introduced.

Milestone 1 change inventory: `Cargo.toml`, `Cargo.lock`, `build.rs`; the Rust
UI/rendering/sample/navigation/thumbnail/verification modules under `src/`;
embedded stage HTML/CSS/JS, native CSS, and licensed KaTeX assets under `assets/`;
`dev/WebKit.Containerfile`, `dev/vendor-katex.py`, Cargo/container verification
helpers, the cleanup script and safety tests, and `dev/README.md`; plus this log,
`AGENTS.md`, and `SPEC.md`. No local Git commit was created because this chat's
Git metadata mount remains read-only. No push or publication was performed.

### Final Milestone 1 user verification

After reopening the updated build, the user replied "Both fixes work" to the
request to check matching overview thumbnails and real arrow-key navigation,
including after clicking the stage. Their earlier successful central rendering,
manual divider/window resizing, and disconnected rendering results are also
recorded above.

Milestone 1 acceptance checks now pass. The final implementation builds offline;
seven Rust tests and fifteen cleanup safety tests pass; the native integration
diagnostic passes and its default/resized window and thumbnail images have
been reviewed. Both reported workspace issues are fixed. No extra software
installation or desktop settings change was needed for those fixes.

Known scope limits: slides are read-only sample fixtures, the inspector is a
placeholder, and project persistence/object editing remain in later milestones.
The active build container is isolated as documented; the desktop chat itself
still has the broader read visibility accepted in the revised workflow.

Ready for Milestone 1 approval. Stop before Milestone 2, whose proposed work is
the versioned Rust deck model, validation, sections/template metadata, and
atomic project save/load. Software installation and desktop integration remain
subject to manual approval in subsequent work.

## 2026-11-20 — Milestone 2 and Git checkpoints authorized

The user explicitly approved Milestone 1 and requested Milestone 2. Software
installation and desktop integration still require manual approval. They also
requested committing/pushing the existing work to the configured GitHub remote
and making commits at appropriate checkpoints. Updated `AGENTS.md` and
`SPEC.md` section 12 to record that authorization.

Initial Git state: `main` tracks `origin/main`; the only existing commit is
`5de4692` (a placeholder README). All implementation/spec/development files are
untracked, and the placeholder README was already deleted by the user at the
start. The requested initial checkpoint will represent the current project,
including that existing deletion. Build output, local caches, screenshots, and
credential volumes are excluded. No credentials are included in the checkpoint.

The first checkpoint contains the approved Milestone 1 implementation and its
existing verified results. Milestone 2 code will be committed separately after
its model/persistence tests and native integration checks pass.


### Git checkpoint and Milestone 2 storage core

Created and pushed `34f68c6` (`Build native workspace with offline slide
rendering`) to `origin/main`. Verified the remote main hash equals the local
commit. This includes the pre-existing placeholder README deletion.

Added the schema-1 Rust deck model and bounded, validated project I/O, with
stable IDs, explicit geometry operations, metadata and styles. Serde and
serde_json (with exact float round trips) and their two new transitive packages
were fetched into the development container cache after manual tool approval;
no host package was installed. Saves use a same-directory temporary file,
file sync, atomic rename, directory sync reporting, a per-project advisory lock,
and optimistic revision checking. No project asset files are read yet.

Executed `bash dev/cargo.sh test --locked` in the existing offline rootless
container: seven existing unit tests and nine new project integration tests
passed. The latter cover three slides with fractional coordinates through a
save and fresh process, unchanged IDs, validation, malformed/newer formats,
conflicts, read-only/busy/oversized projects and unsafe asset paths. Native
save/load UI and model-driven rendering are the next integration step.


### Milestone 2 native integration and verification

Committed the tested model/storage core as `f1d9a6a` (`Add versioned deck model
and atomic project storage`). Added model-driven HTML rendering and workspace
construction, so persisted dimensions, text, styles, sections, template metadata,
element IDs and rectangles drive the displayed deck. No HTML is persisted.
The starter deck has three slides; New creates one blank slide. Existing viewer
navigation and true rendered previews use each deck's actual slide count.
Failed math rendering no longer stalls preview preparation until its timeout.

Added native New/Open Project Folder/Save/Save As/Rename actions and accelerators,
unsaved-title markers, and Save/Discard/Cancel prompts for New/Open/Close. Native
folder dialogs keep the project-folder format explicit. File I/O runs on the Gio
worker pool; document actions and viewer keys are suspended during modal/file
operations. Invalid open leaves the current document available. Save As confirms
existing-deck replacement and rechecks the approved revision. Relative asset
links block Save As to another folder until asset copying is implemented.
Command-line opening accepts a project folder or deck.json; --check-project is
headless and read-only.

Changed the existing Libadwaita feature flag from v1_4 to v1_5 for its native
AlertDialog API; both inspected host and container runtimes are 1.9.1. This used
the cached crate and installed libraries, with no additional software download
or host installation. An initial compile caught four missing Option wrappers
on choose_future parents; corrected them. The subsequent test run passed 15 Rust
tests (six unit tests and nine storage/operation integration tests). The replaced
static sample HTML tests are covered by the model-driven rendering test.

Executed `bash dev/cargo.sh build --locked --examples --bin lectern` in the
existing offline rootless container: completed without warnings. Added the
reviewable `examples/roundtrip_fixture.rs` helper, which refuses an existing
folder, creates a sample/blank fixture, and compares its reopened data. Used it
in .cache/milestone2-roundtrip and .cache/milestone2-blank. These fixtures are
ignored and contain no user data. The sample varies fractional positions and
one width to prevent a false pass from rendering hard-coded coordinates.

After separate manual desktop approvals, launched fresh native processes with
LECTERN_VERIFY_RENDER=1 and LECTERN_VERIFY_PROJECT pointing at each fixture.
Both exited zero. The three-slide run verified five stored element rectangles
per slide, one typeset equation per slide, four/five loaded math fonts, three
populated distinct previews, internal-only requests, navigation and divider
resizing. The blank run verified zero elements/math/fonts, a populated blank
preview, navigation bounds and resizing. Reviewed the three-slide window capture
and first thumbnail: math, colors, equation panel and illustration match. These
captures contain only Lectern widgets, not the desktop; subsequent diagnostic
runs overwrite them.

Documented schema, limits, atomic-save boundaries, linked-asset scope and user
commands in docs/PROJECT_FORMAT.md and dev/README.md. The existing future cleanup
script needs no change: this milestone added no host tools. It was not run in
removal mode. No desktop launcher, association, Flatpak or system setting was
installed. Manual native file-dialog selection, rename, New/Open and real
save/restart/reopen acceptance were requested from the user and remain pending.
Stop for Milestone 2 acceptance before editing Milestone 3.


## 2026-11-20 — Milestone 2 project organization feedback

The user confirmed title persistence and a sensible GUI layout, but reported
that a title-only Rename, generic deck.json and loose assets/exports folders make
projects difficult to identify. They also supplied three GLib-GIO subprocess
name-release warnings. Milestone 2 is not yet accepted.

Discussed ZIP as an ordinary archive containing the same JSON/images, with a
private extracted working area, whole-archive saves, and the distinction between
embedded copies and live external figure links. The user explicitly chose
"Named project folders for editing; add ZIP sharing later (recommended)".
Recorded the updated requirements in SPEC.md section 13. No ZIP dependency or
archive format was added.

Implemented first Save/Save As as name + parent location -> one new named child
folder. Existing destinations, even empty ones, are refused. The internal title
matches the new folder name. Removed eager creation of empty assets/exports;
existing folders/files remain untouched. Rename stages a new title/folder name;
Save presents exact old/new paths and moves the complete project as a sibling,
keeping relative asset paths and unrelated contents. Ordinary Save does not
rename a legacy project's containing folder implicitly. Old schema-1 decks
remain readable; the JSON schema did not change.

Folder rename writes/syncs the pending JSON before moving, holds the advisory
lock, uses Gio's non-overwriting move with no copy/delete fallback, then replaces
deck.json atomically and syncs folder/parent. If replacement fails after moving,
it attempts to restore the old folder name; a rollback failure identifies the
previous saved deck's location. The two filesystem operations are not a single
transaction: a crash can leave a new folder name with the old saved title.
Documented that limit and the unchanged Save As restriction for relative assets.

Added four integration tests covering named Unicode folders, no empty support
folders, existing-folder refusal, rename/reopen in a fresh process, unchanged
model/positions/IDs/relative asset metadata, preserved asset and unrelated files,
name collisions, external edits, unsafe names, and linked optional directories.
The initial run after changing folder behavior failed only the obsolete test
asserting that empty assets/exports are created; updated that expectation to
require their absence. The next offline run passed all 19 tests: six unit tests
and thirteen project integration tests.

### WebKit subprocess warning investigation and renderer lifecycle

Consulted primary upstream sources:
- GLib's gio/gdbusnameowning.c: the reported message comes from failure to release
  a D-Bus name, not project JSON I/O. Current upstream also checks closed
  connections and excludes G_IO_ERROR_CLOSED in this path.
  https://github.com/GNOME/glib/blob/main/gio/gdbusnameowning.c
- WebKit's WebProcessGLib.cpp: closing the last page terminates that web process.
  https://github.com/WebKit/WebKit/blob/main/Source/WebKit/WebProcess/glib/WebProcessGLib.cpp
- Gio's File.move documentation specifies that an existing target is refused
  without the overwrite flag. No copy/delete fallback is allowed here.
  https://docs.gtk.org/gio/method.File.move.html

Code inspection found a new WebView/context/session created for every New/Open.
Added an opt-in native check through the actual handlers using a weak reference
to the original renderer. Built offline successfully, then after manual desktop
approval ran LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 with the existing
three-slide fixture. The baseline failed at the first New operation because it
replaced the renderer. That run did not reproduce the user's exact D-Bus warning;
do not claim that warning's complete cause was proven.

Changed New/Open to reuse the existing sandboxed ephemeral WebView/context/session.
Document generation cancels stale readiness/thumbnail callbacks. The first reuse
run completed three New/Open cycles but exposed a Gtk-CRITICAL while reparenting
the reused status label. Corrected its container ownership before further checks.
Strengthened assets/stage/verify.js to receive dimensions, element IDs/order and
rectangles directly from the authoritative Rust model instead of relying on DOM
metadata alone.

Built offline without warnings, then after manual desktop approval ran the
switch diagnostic with G_DEBUG=fatal-criticals. It exited zero: three New/Open
cycles, the same renderer throughout, three-slide/blank transitions, math/fonts,
internal resource requests, and exact model-derived geometry checks all passed.
No GTK criticals or D-Bus name-release warnings appeared in this final switch run.
No warnings were suppressed, and no accessibility or sandbox settings changed.
This reduces renderer shutdowns during project changes; a host library shutdown
warning on final application exit is still possible and has not been ruled out.

Updated docs/PROJECT_FORMAT.md and dev/README.md with the new workflow, limits,
and repeated-New/Open command. No software download or host installation was
needed. Desktop diagnostic launches received separate manual tool approvals.
The final full-slide renderer check and user retest of native dialogs/folder
renaming are the remaining acceptance checks at this point.


### Final feedback-fix verification

The full three-slide native diagnostic with G_DEBUG=fatal-criticals also exited
zero: all three equations, true distinct thumbnails, model-derived rectangles,
16:9 sizing, navigation and divider resizing passed. No GTK criticals or D-Bus
warnings appeared. Reviewed the fresh workspace capture: layout and previews
remain correct.

A final storage review added parent-directory sync after initial named-folder
creation, with a durability warning if that cannot be confirmed. The ensuing
parallel test run exposed intermittent WouldBlock when the busy/read-only test
immediately tried to acquire a lock just released by Save. A concurrent spawned
process can inherit the same open-file description briefly before exec, so close
alone need not release it immediately. Added an explicit-unlock RAII guard on
all Save exits, plus a deterministic regression test retaining a duplicate of
the locked descriptor. This checks release independently of child timing.

The next `bash dev/cargo.sh test --locked` passed all 20 tests (seven unit and
thirteen integration tests), including the new descriptor regression. Final
native file-dialog and project-folder rename acceptance still belongs to the
user; no claim of their retest is made here. No additional software installation
or desktop configuration was performed. Milestone 3 remains unauthorized.


Repeated the thirteen integration tests with
`bash dev/cargo.sh test --locked --test project_roundtrip -- --test-threads=16`
after the explicit-unlock fix: all passed, including immediate reacquisition,
fresh-process reopen and folder rename cases. `git diff --check` passed. Asked
the user to retest first Save, real folder rename on Save, fresh reopen, repeated
New/Open and any terminal warnings. User acceptance remains pending.

## 2026-11-21 — Milestone 3 authorized and visual editor implementation

The user confirmed Milestones 0, 1 and 2 are implemented and accepted and
explicitly requested Milestone 3. Updated AGENTS.md and SPEC.md section 14;
older pending-acceptance entries above remain historical observations.
Software installation and desktop integration still need separate approval.

Implemented explicit validated Add/Remove/Replace/SetRect/SetText/SetTextStyle
and AddSlide operations, keeping schema 1 compatible. History retains up to
50 snapshots and a 16 MiB serialized snapshot budget per undo/redo stack
(retaining one larger snapshot when necessary). Failed and no-op operations
leave history unchanged; new edits clear redo. History is session-only and
survives saves, with saved-state comparison for the unsaved marker. Project
renames are outside object undo; snapshot titles follow Rename/Save.

Added the typed bounded WebKit editing channel. It accepts only known requests,
checks a fresh per-load token, and validates element IDs and candidate decks in
Rust. There is no filesystem/network/eval endpoint. CSP, embedded resources,
ephemeral session and WebKit sandbox remain. Added safe small Markdown preview
(**bold**, *italic*, `code`, newlines); HTML and links remain literal. Existing
text is interpreted with this small syntax; the persisted source is unchanged.

The initial offline test attempt was blocked by the chat sandbox's read-only
Podman runtime path. Reran with the normal narrow tool escalation; no sandbox
bypass or new installation was used. The first compile caught a shadowed
NetworkSession variable. The first bridge test caught Serde flatten/unknown-field
behavior, and the next caught unit-variant extra fields being accepted. Replaced
flatten parsing with an explicit bounded envelope and strict unit-field check.
Subsequent `bash dev/cargo.sh test --locked` passed all 25 tests (7 existing unit,
13 existing storage integration, 5 editor integration). New tests cover the
create/edit/move/resize/delete/undo/redo/save/reopen path, fresh-process validation,
invalid/no-op edits, redo branching, history bounds, Unicode, escaped HTML and
strict bridge input. `bash dev/cargo.sh build --locked` completed without
warnings. `git diff --check` and `node --check assets/stage/stage.js` passed.
Small final changes and the native diagnostic still need verification below.

No dependencies, host packages, desktop launchers, settings or file associations
were added. The cleanup tool remains unchanged because no host tool was added.

### Final Milestone 3 verification (observed)

Tightened preview synchronization: after an edit, document/canvas navigation
waits for its refreshed thumbnail, excluding selection handles from the cached
image. Undo/redo rebuild all derived previews with the existing renderer and
restore the selected slide where possible. Added a three-pixel drag threshold
and cancellation restoration to preserve double-click editing under mouse jitter.
Direct-source editing uses explicit Apply/Cancel; while it is open, slide
selection and document actions are disabled to protect the uncommitted draft.
Inspector property fields likewise need Apply; changing selection replaces those
drafts. These boundaries are documented in docs/VISUAL_EDITOR.md.

The final offline `bash dev/cargo.sh test --locked` passed all 25 Rust tests;
subsequent changes were the small JavaScript drag threshold and diagnostic
coverage. `bash dev/cargo.sh build --locked` after the final changes completed
without warnings. `git diff --check` and `node --check assets/stage/stage.js`
passed. No dependency fetch or installation occurred.

After separate manual desktop command approvals, executed:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
```

The final editor run exited zero with EDITOR CHECK PASSED. It used actual native
Add/Apply buttons, synthetic DOM pointer events through the canvas handlers and
typed bridge, and checked Rust data after scaled drag/resize. It also verified
that click jitter and cancelled drags preserve geometry, direct editing protects
navigation/save until Apply, Markdown previews and literal HTML work, stale
messages cannot mutate state, undo/redo restore exact deck snapshots, and adding
a blank slide selects it and can be undone from that slide. Atomic storage
reopened the edited deck exactly, and a fresh process accepted the saved project.
The diagnostic invokes the same storage functions as Save without selecting
native file dialogs; physical input and manual Save remain user checks.

Final ignored fixture:
`.cache/milestone3-check-b7760667-c74a-430f-826f-3ac5fe4da105`.
The model-to-DOM geometry/resource check passed after editing. Reviewed the
fresh `.cache/screenshots/milestone3.png`: the selected text box, exact inspector
properties, literal script text, Markdown emphasis, cached overview and original
math/diagram render correctly, without clipped controls. Earlier diagnostic
captures intentionally placed the new object over sample text; the final test
arranges it in unused slide space for the review capture.

The lifecycle run exited zero after three New/Open cycles, using the same
WebView throughout and checking model geometry, equations, fonts and internal
resources for each blank/sample transition. No GTK criticals or D-Bus warnings
appeared in these runs. No warning filters or security/system changes were used.

Files: authorization/status docs; src/model.rs and the new src/editor.rs core;
src/render.rs, src/stage.rs, assets/stage/stage.js and stage.css; the new native
src/inspector.rs plus workspace/controller/navigation/thumbnail wiring and
src/main.rs/src/lib.rs; src/verification.rs; tests/editor.rs; and
new docs/VISUAL_EDITOR.md with dev/README.md links and current commands.
Cargo manifests, dependencies, project schema and cleanup tooling are unchanged.

Milestone 3 is implemented and ready for user testing, not yet accepted. Follow
the create/edit/move/resize/undo/save/restart/reopen checklist in
`docs/VISUAL_EDITOR.md`. Optional snapping/guides remain unimplemented; object
editing is basic and uses an explicit source Apply step. Do not begin Milestone 4
before acceptance. No release publishing is authorized.

## 2026-11-21 — Milestone 3 user feedback fixes (in progress)

The user confirmed useful inspector/undo/thumbnail behavior but reported that
inspector properties revert, direct editing cannot accept typing, inspector
syntax/help looks like stray text, and history shows a preparation splash.
Recorded this as Milestone 3 scope in SPEC.md section 15, with acceptance pending.

Code inspection found explicit-Apply-only inspector drafts, a canvas editor
without explicit native keyboard focus, pointer capture retargeting real clicks,
and full workspace reconstruction for all history operations. The prior native
check directly emitted dblclick and assigned textarea.value, so it did not
establish real input delivery and missed these interaction defects.

Added automatic debounced/focus-leave property commits with inline errors and
signal guards, a bordered text field and formatted help. Paper updates now use
trusted Rust-rendered content passed as data to the existing WebView; history
updates the affected slide/list in place and retains cached previews. No project
schema, dependency, installation, host setting or cleanup package list changed.
Added a narrowly scoped opt-in input helper using existing libX11/libXtst and
Python ctypes, not a new installed tool. It targets only the diagnostic process's
visible window. Desktop execution remains separately approved.

Observed so far: `bash dev/cargo.sh test --locked` passed 25 tests. The first build
warned that the new cover field was unused before its diagnostic assertions were
added; the subsequent build completed without warnings. `node --check
assets/stage/stage.js` and `git diff --check` passed. The first manually approved
X11 input diagnostic stopped before typing because its helper selected GTK's
hidden process window (X_SetInputFocus BadMatch); constrained the helper to visible
windows. The next actual-click run reproduced missing canvas input focus. The
real pointer capture makes dblclick target the element container, while the old
handler required its text child. Changed capture to the element and resolve its
text child from that container; added explicit native and DOM focus handling.
Final real-input/default-backend results will be recorded below.

The default GNOME-backend native diagnostic subsequently passed (exit zero),
including auto-apply from typed numeric field text without Apply, native/DOM
textarea focus after starting in the inspector, persistent document/workspace
identity through object undo/redo, no preparation cover for history (including
slide creation), model geometry, thumbnails and save/fresh-process reopen.
Reviewed the fresh app-only capture: the bordered source field and formatted
help are distinct, with no clipped inspector controls.

The opt-in X11 helper did not pass on this host. Its development uncovered
hidden GTK windows, HiDPI surface/shadow coordinate conversion and focus guards;
added viewable-window filtering, descendant focus checking and pre-click pointer
validation. The last attempt stopped before clicking: X11 requested (4572,982)
but the compositor reported pointer (4454,1376). Do not claim trusted input
passed or weaken focus/pointer guards. Ordinary launches keep the user's default
backend; no system scaling, desktop input configuration or permissions changed.
Used GTK's documented surface-to-widget translation for diagnostic coordinates:
https://docs.gtk.org/gtk4/method.Native.get_surface_transform.html
Physical double-click and typing on the normal GNOME launch remain user checks.

The extended default-backend run also passed automatic numeric/text/style
persistence across deselect/reselect, invalid live-color rejection and recovery,
and no-cover history assertions. It logged one intermittent initial preview
failure before the first native frame was available. Added bounded 100 ms
thumbnail retries (up to ten) in src/thumbnails.rs, and made the diagnostic fail
if any initial thumbnail is absent; final checks after this change follow.

### Final feedback-fix verification

After the thumbnail retry and inspector signal-lifetime review, the final
`bash dev/cargo.sh build --locked` completed without warnings. The final
`node --check assets/stage/stage.js`, Python AST parse of
`dev/test-editor-input.py`, and `git diff --check` passed. The 25 Rust regression
tests passed earlier after the editor/history behavior changes; subsequent
changes were diagnostic coverage, bounded thumbnail retries and avoiding an
inspector signal-reference cycle. No new dependencies were fetched.

The final manually approved desktop command was:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
```

Both diagnostics exited zero, with EDITOR CHECK PASSED and SWITCH CHECK PASSED.
The editor checked all initial previews were populated; automatic typed numeric
and source/style commits without Apply; deselect/reselect persistence; invalid
color error/recovery without model mutation; native WebView and DOM textarea
focus; exact undo/redo state; retained workspace/document and hidden cover for
object history; no cover or workspace rebuild for slide creation/history;
geometry, previews, literal HTML, stale bridge rejection and fresh-process
validation of the saved edited deck. Final ignored fixture:
`.cache/milestone3-check-6f5e2aa3-8794-4e98-9ad5-0f916a69720e`.
The lifecycle check passed three New/Open cycles with the same renderer,
model-derived geometry, equations/fonts and internal-only resource requests.
No GTK criticals, D-Bus warnings or initial preview warnings appeared in the
final combined run. Source capture remains app-only; no desktop screenshots.

Real double-click/typing on the normal GNOME launch is still a user acceptance
check; the failed experimental X11 helper is not evidence of passing trusted
input. docs/VISUAL_EDITOR.md now provides numbered tests with concrete font,
position/color, source, history, save/reopen and invalid-input expectations.
All reported issues remain Milestone 3 work, and none was deferred to Milestone 4.
Stop for the user's retest and acceptance before proceeding further.

## 2026-11-21 — Milestone 3 refinements after successful user tests

The user confirmed all five previous manual tests pass, including actual canvas
text entry on GNOME, inspector persistence, history and save/reopen. They then
requested eight editor refinements, recorded in SPEC.md section 16. Milestone 4
remains unstarted pending this refinement retest.

Implemented Enter/focus-loss property commits with no debounce timer; removed
Apply Now; added concise color validation and a native color picker/swatch using
already-cached GTK APIs. Added validated slide reordering and up/down controls,
retaining selected IDs and regenerating all derived footer/overview numbers.
Previews refresh behind a frozen paper texture with the same WebView, not a
preparation splash or new renderer. Added live Rust-owned text updates with a
formatted preview, click-away/Done completion, Cancel rollback, and one undo
snapshot per session. Added Ctrl+B/Ctrl+I in both editors and escaped flat bullet
and task-list rendering. Task boxes use [ ]/[x] source markers; nesting, numbered
lists, interactive checkbox clicks and drag slide ordering remain later polish.

The first test build found one diagnostic reference to removed Inspector.apply;
updated the diagnostic to native focus transitions and the new behavior. The
next test suite passed 28 tests (7 unit, 13 storage, 8 editor integration),
including reordering/history/serialization/numbering, list escaping and Unicode
formatting with grouped sessions. A follow-up combined-bold/italic test caught
an ambiguous single-star boundary inside bold; fixed both text editor toggles
and added triple-delimiter/nested inline preview support. The ensuing 28-test
run passed; `bash dev/cargo.sh build --locked` completed without warnings.
`node --check assets/stage/stage.js` and `git diff --check` passed.

No dependencies, host software, cleanup removal lists or desktop settings were
changed. The existing experimental X11 helper was not rerun; the user has now
confirmed ordinary GNOME typing. Native refinement results follow below.

### Final eight-refinement verification

The first normal-backend refinement diagnostic reached reordering/numbering,
property focus commits and concise color validation, then found that a queued
blur from a native inspector field could close the live canvas editor as soon
as it opened. Changed the blur handler to defer and confirm focus is still
outside. The next native run passed. Extended coverage to picker RGBA selection,
combined Ctrl+B/Ctrl+I, live bullet/task preview, click-away completion and live
Cancel rollback; rebuilt offline without warnings.

The final separately approved desktop command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
```

Exited zero with EDITOR CHECK PASSED and SWITCH CHECK PASSED, with no warnings
or GTK criticals. Verified selection follows a reordered slide and its footer
number changes, Undo restores order/selected ID, all initial/refreshed previews
are populated, a paused unfinished numeric entry does not alter Rust data,
focus loss commits fields, invalid color is exactly “Invalid color code”, picker
selection updates the hex model value, live text reaches Rust before finishing,
combined formatting renders, bullet/task DOM is present, click-away finishes,
one Undo restores the pre-session deck, Cancel restores the baseline, and the
edited deck saves/reopens with fresh-process validation. Three
New/Open cycles retained the same renderer and passed geometry/math/font/internal
resource checks. Final ignored fixture:
`.cache/milestone3-check-4a1f2f18-d892-4c6f-9950-3beb01c328b2`.

Reviewed `.cache/screenshots/milestone3.png` and `milestone3-live.png` using the
image tool. Reorder controls, swatch, absence of Apply Now, and readable live
source/preview with bullet/checkbox markers are visible without clipped controls.
Only Lectern widgets were captured. `git diff --check` and
`node --check assets/stage/stage.js` passed after the final changes. The expanded
28-test Rust suite passed; final UI/event guard and diagnostic-only additions
were verified by the warning-free build and the combined native run above.

Updated docs/VISUAL_EDITOR.md with concrete slow-entry, ordering/numbering,
color, shortcut/live text, list, undo/cancel and save/reopen tests. The native
check uses synthetic DOM/key events and a programmatic picker selection; real
picker-dialog interaction and physical shortcuts remain user retest items.
No additional dependencies, packages, settings, installations or cleanup-list
changes were needed. Milestone 3 refinements await user acceptance. Stop before
Milestone 4. Future polish: nested/numbered Markdown lists, clicking task boxes
to toggle source, and drag-and-drop slide ordering; the requested basic versions
are implemented now.

## 2026-11-21 — Project, inline Markdown, fonts and overview refinements

The user confirmed all five prior tests pass, then requested six more refinements.
They explicitly selected active-span-only Markdown markers when asked. Recorded
this in SPEC.md section 17; Milestone 4 remains unstarted pending retest.

Added read-only named collision inspection and a Cancel-default native overwrite
prompt for First Save/Save As. Approval replaces only deck.json using the existing
lock/atomic save/revision checks; other files remain. Named symlinks, unrelated
folders and external edits after confirmation are rejected. Rename continues to
refuse colliding destinations instead of merging assets from two folders.

Added schema-2 presentation font and optional per-text-box family overrides,
validated explicit operations and schema-1 in-memory migration. Opening legacy
files does not write them. Added native family pickers, inheritance control and
B/I/Code inspector buttons. Text rendering resolves the shared default rather
than copying it to every box; exact box typography is copied into the inline view.
No external font is downloaded or embedded; missing installed fonts fall back.

Added assets/stage/inline-editor.js with source-offset mapped contenteditable
views, active Markdown spans, plain-data paste/copy, composition completion,
source-aware selections, Ctrl+A and formatting/local history, and DOM text-node
construction for user text. Rust still validates every live text request and
records one undo snapshot per finished session. The former split textarea/preview
is replaced by editing at the original box position and dimensions. Resource
routing admits only this new bundled script alongside the existing allowlist.

Changed sidebars/header to the window surface and the center to the view surface;
no host theme settings changed. Added minimum aspect-driven thumbnail row heights,
a top-aligned overview list and uniform slide-number width. Native many-slide
checks use 24 fixtures and app-only light/dark overrides. The first many-slide run
reported differing row heights; normalized the number column and added a layout
settling interval before its next check.

Observed so far: 31 Rust tests passed, including legacy non-writing migration,
font inheritance/override rendering/history/serialization, and confirmed named
overwrite preserving assets/unrelated files, stale revisions, symlinks and
unrelated-folder rejection. JavaScript token/shortcut tests passed with
`node --test dev/tests/inline-editor.test.cjs`; syntax/whitespace checks passed.
Offline builds completed without warnings. The first native active-span/font
check passed, including exact typography, active/inactive marker transitions,
source typing/deletion, history and fresh-process save validation. Reviewed its
app-only capture: text edits in its actual font on the paper without a split pane.
Further caret-boundary/Select All and many-slide checks follow below.

No package/dependency fetch, software installation, system setting, launcher or
cleanup removal-list change occurred. Build isolation and the chat's broader read
visibility remain as documented in SPEC.md section 10.

### Final project/editor refinement verification

The 24-slide test initially found different row heights; assigning a fixed-width
slide-number column and allowing the layout to settle made all 24 paper frames
102 pixels tall. Both app-only light and dark runs passed with a scroll range of
3600 pixels. Reviewed their app-only captures: the final rows remain full size,
the overview scrolls, dark sidebars are lighter than the center, and header/sidebar
surfaces align. Light mode remains readable. No host appearance settings changed.

A later run stalled during initial preview preparation before reaching editing.
The verification/capture path awaited animation frames without a timeout. Added
window.afterPaint with a bounded timer fallback, retaining font-readiness checks,
geometry validation and existing bounded native-preview retries. The final
many-slide test also requires 24 distinct texture captures, so a stale frame
cannot count as passing just because its dimensions are correct.

The next native editor run exposed an intermittent stale window-blur race when
opening from a focused native field. Removed blur-based completion; an actual
DOM outside click, a native click outside the stage within Lectern, Done or the
optional Ctrl+Enter finishes the session. App deactivation keeps the editor open.
This avoids turning delayed focus notifications into commits. Added source-boundary
checks and explicit Ctrl+A handling so hidden markup is included in replacement;
active list items expose their own source prefix for task-marker editing.

After these fixes, `bash dev/cargo.sh test --locked` passed all 31 Rust tests and
`bash dev/cargo.sh build --locked` completed without warnings. JavaScript syntax,
`node --test dev/tests/inline-editor.test.cjs` and `git diff --check` passed.
The final manually approved desktop batch was:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_MANY=1 LECTERN_VERIFY_APPEARANCE=dark ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 ./target/debug/lectern
```

All four diagnostics exited zero, without GTK criticals, D-Bus or preview warnings.
Editor checks verified presentation font updates preserve an explicit box-family
override, the inline font family/size equal the rendered box, active markers show
and inactive markers hide, browser caret movement retains source mappings,
boundary typing inserts outside the intended Markdown token, Ctrl+A replacement
leaves no hidden delimiters, formatting/list input stays escaped, cancellation
and grouped undo restore exact model snapshots, and schema-2 edited data survives
save/reopen with fresh-process validation. Final ignored fixture:
`.cache/milestone3-check-816575c3-a558-4e03-9427-0e336f8f5fdf`.
The many-slide check verified 24 distinct equal-size captures and scrolling.
The lifecycle check passed three New/Open cycles using the original renderer
and schema-1 fixture (migrated in memory), with geometry, KaTeX/fonts and six
internal resource requests per load. The original renderer diagnostic passed
distinct previews, arrow navigation, 16:9 geometry and divider resizing.

The actual overwrite confirmation/file-dialog choices, installed-font dialogs,
physical typing/caret/paste and native formatting buttons remain user acceptance
items; automated checks cover the shared overwrite/CAS functions, font properties,
source operations and synthetic DOM/key events. No claim of physical input
coverage is made for this new inline implementation. Prior user success with the
old editor remains recorded above. See the six concrete tests in
`docs/VISUAL_EDITOR.md`. Milestone 3 remains pending this retest; stop before
Milestone 4. Existing projects open without rewriting; saving now uses schema 2
for font metadata, which older schema-1-only builds cannot read.

## 2026-11-21 — Final Milestone 3 object/inspector polish

The user requested whole-object copy/paste; immediate font-size +/- updates;
retaining inspector selection through a presentation-wide font change; clearer
“Default font” grouping; and future Add Object/code/task styling work. They also
requested optional snapping for visual centering and object alignment. Scope is
still Milestone 3, pending another user retest and approval before Milestone 4.

Changed `src/object_clipboard.rs`, `src/model.rs`, `src/lib.rs`,
`src/project_ui.rs`, `src/inspector.rs`, `src/stage.rs`, `src/verification.rs`,
`tests/object_clipboard.rs`, `docs/VISUAL_EDITOR.md`, `SPEC.md` and this log.
Private versioned clipboard JSON is capped at 1 MiB, validated before import,
and read asynchronously with a three-second timeout. No linked file is read.
Text, equations, diagrams and linked-figure metadata retain content/style and
receive fresh object IDs plus a visible, bounded offset. Paste imports required
asset metadata and equation macros atomically with the object, as one undo step.
Conflicting macro definitions reject the entire paste. Source/target changes
while awaiting clipboard data cancel the stale operation. Native fields and the
inline editor keep their normal text clipboard behavior; object actions also
appear in the presentation menu.

Same-project figure links are reused. Cross-project relative links become
absolute references to the source project; this is link metadata, not image-file
import. Inheriting text pasted into a different default font gets an explicit
source-family override. Project schema remains 2. Default font now has its own
frame and inheritance explanation; creation controls have a separate heading.
The selected object's inspector stays visible and its selection is restored
through shared-font preview regeneration. Numeric steppers immediately commit;
typed properties still wait for Enter/focus loss. In-place stage patches accept
successive steps while rendering the latest update, preventing lost rapid steps.

Future work is specified in SPEC.md section 18: an Add Object chooser with actual
Milestone 4/5 insertion tools, code/task-box style refinement, and optional
alignment/center snapping with visible guides, toggle and temporary bypass.
No software, dependencies or desktop integration were installed or changed.

Observed validation:
- `bash dev/cargo.sh test --locked`: all 36 Rust tests passed (31 existing and
  five focused clipboard tests). These cover content/style/identity, atomic
  history and save/reopen, links without file reads, font inheritance, full-slide
  and repeated bounded placement, malformed/oversized payloads, macros/conflicts,
  and rejection without target mutation.
- `bash dev/cargo.sh build --locked`: completed without warnings, using the
  existing offline rootless development container.
- The first separately approved native editor run exited zero with
  `EDITOR CHECK PASSED`, including real private-MIME clipboard transport,
  paste undo/redo, immediate repeated font-size step model updates, slow property
  typing, and existing editor/save/reopen regressions. Its fixture was
  `.cache/milestone3-check-2786f71f-5b77-4ee4-8c5f-8264b273fe98`.
  The selection regression was then tightened to assert retention without
  programmatic reselecting. Equation macro preservation was added and covered by
  the final 36-test suite above.
- Inspected the app-only `.cache/screenshots/milestone3.png`: Default font frame,
  helper, Create heading and selected-object properties were legible in dark
  mode, with the inspector scrolling as needed.

The four final-polish user tests are in `docs/VISUAL_EDITOR.md`: object paste
across slides plus undo/save/reopen, context-sensitive text clipboard, rapid
steppers versus slow numeric typing, and selection/font inheritance retention.
Physical keyboard delivery, actual font dialogs and clipboard interaction across
applications still need user testing. If a native check fails, retain its output
and ignored fixture, fix the cause, rebuild and rerun that check; do not alter
real projects or change sandbox settings. Milestone 3 is not marked accepted.

Final separately approved native batch (after the stricter selection check):

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern && G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
```

Both diagnostics exited zero with their PASSED reports and no GTK criticals,
D-Bus or preview warnings. The final editor fixture is
`.cache/milestone3-check-9702f2e0-6507-4828-ba69-e4d975be0edf`.
The stricter check retained both inheriting and overriding object selections
without reselecting them. The lifecycle check passed three New/Open cycles with
the same renderer, preserved 16:9 geometry and internal offline resources.
`git diff --check` passed. No physical keyboard/mouse coverage is claimed by
these native-control and synthetic-DOM diagnostics.

## 2026-11-21 — Milestone 3 acceptance and inspector closeout

The user reported all four final-polish manual tests passed and accepted
Milestone 3, asking for inspector headings and simple object stacking as closing
refinements. Their subsequent clarification specified exactly three main
headings: Defaults, Create and Edit. Implemented Defaults for the deck-wide font
(and future theme/template controls), Create for slide/object creation, and Edit
for every selected-object property/action. Arrange is a small subsection of Edit,
not an object/layer browser.

Changed `src/inspector.rs`, `src/project_ui.rs`, `src/model.rs`,
`assets/stage/stage.css`, `tests/editor.rs`, `src/verification.rs`, `AGENTS.md`,
`SPEC.md`, `docs/VISUAL_EDITOR.md` and this log. Added Backward/Forward one slot
and To Back/To Front controls for any selected object. The existing element array
is the authoritative back-to-front stack; a validated ReorderElement operation
changes only array order, preserving object IDs/content/geometry. Unavailable
directions disable at the ends. Undo/redo and saved JSON retain order without
changing schema 2. Each element has an isolated CSS stacking context so handles
and positioned descendants respect its saved order. Shared template decorations
remain separate. No dependencies, software or desktop integrations were added.

Observed commands:
- `bash dev/cargo.sh test --locked` passed all 37 Rust tests using the existing
  offline rootless container. The new meaningful stacking test checks order,
  rendered object sequence, exact object preservation, undo/redo, no-ops,
  invalid-operation atomicity and save/reopen. This run preceded only the user's
  final Edit-heading label addition; the subsequent build includes that label.
- `bash dev/cargo.sh build --locked` then completed without warnings and includes
  the final Defaults/Create/Edit layout. Success means an updated
  `target/debug/lectern`; if a build/test fails, retain its output, correct the
  cause and rerun, without downloading dependencies or changing host settings.

Milestone 3 acceptance is recorded in AGENTS.md and SPEC.md section 19. The user
will start a new chat for Milestone 4; no mathematics work was started here.
Snapping, Add Object expansion and code/task styling remain in the existing
future-work backlog. An optional closeout spot check is in the editor guide:
overlap objects and try all four controls, undo/redo and save/reopen; order should
change without movement or selection loss.

The first separately approved closeout diagnostic command was:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

All four Arrange controls, disabled ends, preserved selection, model/DOM order,
undo/redo, existing editor operations and fresh-process save/reopen passed, but
this first run exited 1 at the final app-widget screenshot: “The window has no
rendered content”. Fixture retained at
`.cache/milestone3-check-e313e54f-f52c-4197-adde-56bfa9362717`.
Added a bounded two-second frame wait to the editor's two captures, retrying only
that empty-snapshot state. Missing renderers, I/O failures and every behavior
assertion still fail immediately; no assertions were removed. Rebuilt offline
successfully without warnings before repeating the same approved diagnostic.

The repeated native closeout run exited zero with `EDITOR CHECK PASSED` and no
GTK criticals or preview warnings. It verified all four Arrange buttons and
disabled ends, retained selection, model-to-DOM ordering, undo/redo, existing
editor flows and fresh-process reopen. Its retained fixture is
`.cache/milestone3-check-6f62fe64-8eb0-4e2c-b793-9fb5afcb7b5c`.
Inspected `.cache/screenshots/milestone3.png`: Edit and its Arrange controls are
legible, with front actions correctly disabled for the frontmost selection;
the inspector scrolls normally. The frame retry resolved the capture failure.
`git diff --check` passed. Native checks use native controls plus synthetic DOM
events; the user supplied the preceding physical-input acceptance results.
Milestone 3 is complete under the user's stated acceptance, and work stops here.

## 2026-11-21 — Simplify the Defaults font chooser

At the user's request, removed the redundant Default font frame, padding box
and visible inheritance helper. The font chooser now sits directly under the
Defaults heading, with inheritance explained in its tooltip. Changed
`src/inspector.rs`, `docs/VISUAL_EDITOR.md`, `SPEC.md` and this log.
`bash dev/cargo.sh build --locked` completed without warnings in the existing
offline container; `git diff --check` passed. This is a layout-only simplification:
no new tests, desktop launch or visual inspection were performed. To spot-check,
launch the rebuilt app and confirm the font button sits directly below Defaults
and still opens its chooser. If the build fails on another machine, retain its
output and diagnose before changing dependencies. Milestone 3 remains accepted;
Milestone 4 was not started.

## 2026-11-21 — Final inspector layout and Milestone 4 handoff

The user confirmed the layer controls look good and requested three cosmetic
changes before a Milestone 4 handoff. Moved Arrange below all object properties
(including text font size/color), directly above Delete object. Delete now uses
Libadwaita's standard red `destructive-action` styling. Replaced the easily missed
centered type label with a bold, left-aligned “Selected: Text object/Equation/
Diagram/Figure” label in a padded card beneath Edit. The no-selection hint stays
in that card. Changed `src/inspector.rs`, `docs/VISUAL_EDITOR.md` and this log.

`bash dev/cargo.sh build --locked` completed without warnings in the existing
offline rootless container; `git diff --check` passed. No new tests or GUI launch
were run for this cosmetic change; the last full suite remains 37 passing tests
and the preceding native editor diagnostic passed. Optional spot check: select a
text object, confirm the prominent selection card, scroll past color to Arrange
then the red Delete button; select an equation and confirm the card type changes.
If a build fails elsewhere, retain the output and diagnose before changing any
dependencies. No installation or desktop integration was performed. Milestone 3
remains accepted; Milestone 4 is to begin only when the user submits the handoff
in a new chat. The handoff directs that chat to read AGENTS/SPEC/NOTES and the
editor guide, implement offline inline/display math with macros and useful
errors, preserve existing editor behavior, run appropriate checks, and stop for
user acceptance before Milestone 5. Existing future-work deferrals still apply.

## 2026-11-21 — Concise bounds error and off-slide placement backlog

The user noted that objects cannot extend beyond the slide, requested allowing
this if straightforward, and accepted a concise error as the smaller option.
Inspection found deliberate bounds enforcement in Rust geometry validation,
GTK numeric ranges and JavaScript drag/resize clamping. Full off-slide editing
also needs recoverable selection outside the clipped paper and consistent
clipboard, saved-model and future export behavior. Kept the accepted bounds
policy for this closeout; recorded that larger canvas follow-up in SPEC.md.

Changed `src/model.rs` to report only “Cannot place object out of bounds” instead
of an internal element ID and verbose geometry description. Updated SPEC.md,
`docs/VISUAL_EDITOR.md` and this log. No geometry rules, schema or dependencies
changed. `bash dev/cargo.sh test --locked` passed all 37 existing Rust tests,
including invalid-operation rejection without mutation and persistence checks.
`bash dev/cargo.sh build --locked` completed without warnings in the existing
offline rootless container. `git diff --check` passed. No GUI launch or appearance
check was performed for this string change. If a command fails elsewhere, retain
its output and diagnose before changing dependencies or sandbox settings.

Manual spot check: on a standard slide, enter Width 9999 for a selected object
and press Enter. Expect only the concise bounds error, with the actual object
unchanged. Restore a valid width and press Enter to clear the error. Off-slide
positioning remains deferred alongside canvas snapping, outside Milestone 4
math scope. Milestone 3 remains accepted; the prior handoff prompt is still valid
and the next chat should read this updated backlog.

## 2026-11-21 — Optional proportional canvas resizing

The user requested aspect-ratio preservation while resizing, either now or
later. Implemented a small optional canvas interaction: hold Shift while dragging
the existing lower-right resize handle. The ratio always comes from gesture
start; the top-left anchor stays fixed. Both dimensions share one bounded scale
so slide-edge and minimum-size clamping preserve proportions. Releasing Shift
returns to free resizing. The handle's tooltip/accessibility label explains the
shortcut. This changes box geometry, not text font size. Inspector Width/Height
remain independent; no persistent ratio-lock metadata or schema change was added.

Changed `assets/stage/stage.js`, `src/verification.rs`, SPEC.md,
`docs/VISUAL_EDITOR.md` and this log. Extended the native diagnostic with scaled
horizontal/vertical constrained resizing, enlargement to slide bounds, shrinkage
to minimum size, preserved starting anchor/ratio, exact undo/redo, applying Shift
mid-gesture and cancellation. Existing unconstrained resizing remains covered.
No dependencies or software were installed; Milestone 4 was not started.

Observed: `node --check assets/stage/stage.js` and `git diff --check` passed.
`bash dev/cargo.sh build --locked` completed without warnings using the existing
offline rootless container. Expected success is the rebuilt app plus the native
check's PASSED report; if validation fails, retain its output/fixture and correct
the cause before rerunning, without changing host settings or downloading tools.

Separately approved native command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Exited zero with `EDITOR CHECK PASSED`, including the new constrained-resize
checks and existing clipboard, Arrange, inspector, direct-text, history,
thumbnail and fresh-process save/reopen regressions. No GTK criticals or preview
warnings were observed. Retained fixture:
`.cache/milestone3-check-6bcd3e32-7ca7-406b-bde9-f33cf3e15fe9`.
These are native-control/synthetic-pointer checks; actual Shift/mouse interaction
still merits a user spot check: hold Shift while dragging a resize handle mostly
horizontally, then mostly vertically; the same starting proportions should hold.
Release Shift and drag to resize freely. Undo should restore the exact starting
size in one step. Text reflows within its box; its font size stays unchanged.
Milestone 3 remains accepted, and the Milestone 4 handoff remains valid with this
additional accepted-editor behavior to preserve.


## 2026-11-21 — Milestone 4 mathematics authorized and implemented

The user explicitly authorized Milestone 4 from checkpoint `3004bbe` on main
and superseded the older wait-for-new-chat restriction. Initial working tree
was clean. Updated AGENTS.md and SPEC.md current authorization. Stop for user
testing/approval before Milestone 5; focused commits and normal pushes remain
authorized. Installation, dependency downloads and desktop integration still
require manual approval.

Intended files were explained before editing. Changes cover authorization/spec
and editor documentation; src/model.rs, render.rs, inspector.rs, project_ui.rs,
stage.rs and verification.rs; stage HTML/JS/CSS and inline-editor.js; new bundled
assets/stage/math.js; tests/mathematics.rs, dev/tests/math.test.cjs and inline
editor tests. No Cargo/schema/vendor/dependency changes or software installation.
No cleanup-list change is needed because no host tool was introduced.

Add Object now offers functional Text and Equation choices. Equation inspector
controls edit LaTeX source, caption, panel, font size/color and geometry; shared
font inheritance and Markdown controls remain text-specific. Defaults retains
the font directly under its heading and adds a macro dialog. Macro drafts
validate while typing; malformed/duplicate definitions disable Apply and show
a concise error. Apply is one validated Rust SetMathMacros/history operation
that regenerates every slide preview and retains selection. Existing validated
Replace/Add operations handle equation properties/insertion atomically.

The existing schema-2 LaTeX/macro fields remain authoritative and persist through
save/reopen and clipboard; no HTML is saved. Inline math supports single-dollar
spans on one line, literal escaped dollars, code protection and Markdown nesting.
The mapped inline editor exposes only active math source and typesets inactive
spans. Dedicated equations use display mode without dollar delimiters. The
bundled renderer isolates macros per expression, disables trust and bounds
expansion/size. A syntax error is retained source with local feedback, not a
structurally invalid deck or failed renderer. Other equations and editor actions
remain usable. KaTeX syntax messages omit the verbose underlined source excerpt.

Observed interim validation:
- Default-sandbox container attempts encountered the known read-only Podman
  runtime restriction. Retried through the narrow manual execution mechanism;
  containers continued offline with existing mounts/capabilities/network policy.
- First compile found a moved AlertDialog in a retry loop. Replaced the retry
  flow with live validation and a single dialog response. Subsequent Rust suite
  passed all 40 tests (37 previous plus three mathematics tests).
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed.
  The files contain five token/format tests and three bundled-KaTeX tests. A new
  token test initially had the wrong expected string length; corrected it.
- Offline `bash dev/cargo.sh build --locked` completed without warnings.
- JavaScript syntax checks and `git diff --check` passed.

Native checks received separate manual desktop execution approval. The first
run passed the prior Milestone 3 checks then exposed a borrow held by the new
diagnostic across Add Slide. Cloned the test button before emitting its signal;
this was diagnostic setup, not a normal UI failure. The next run again passed
Milestone 3 and rendered the intended invalid equation with Ready status, but
its error assertion expected uppercase “Expected”; KaTeX returned lowercase.
Corrected the case-insensitive assertion and inspected the app-only failure
capture. Shortened error excerpts and fixed the equation error font so it fits
better inside the selected box. No critical/warning suppression or desktop
settings change was used. Final native results follow below.

Commands and expected success:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
node --check assets/stage/math.js
node --check assets/stage/inline-editor.js
node --check assets/stage/stage.js
git diff --check
```

Tests should pass, build should finish without warnings, syntax/whitespace
checks should exit zero. Retain output/fixtures on failure and diagnose before
rerunning; do not fetch dependencies, weaken isolation or change host settings.
The approved native editor command uses diagnostic clipboard objects and writes
only unique ignored test fixtures plus app-only screenshots:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Expected: MATH CHECK PASSED, EDITOR CHECK PASSED, exit zero. These native-control
and synthetic-DOM checks supplement physical user input and do not disconnect
host networking. The explicit disconnect/save/restart/reopen acceptance test
and other manual exercises are in docs/VISUAL_EDITOR.md.


### Native mathematics and fresh-process rendering verification

After correcting a JavaScript source assertion that had an unescaped backslash,
the combined native run exited zero with MATH CHECK PASSED and EDITOR CHECK
PASSED, without GTK criticals or preview warnings. It exercised the actual macro
dialog, malformed-draft rejection/recovery, equation insertion/source editing,
local syntax errors with Ready status, recovery through undo/redo, native object
clipboard transport, active/inactive inline math spans, live source editing and
exact history, macro updates, atomic save/load and fresh-process data validation.
The original Milestone 3 diagnostic checks also passed, including Shift-resize
at bounds, defaults/overrides, selection, inspector commits, stacking and ordering.

Retained valid fixture:
`.cache/milestone4-check-d7a9b3ae-220f-4438-aebf-831627ab7998`.
Retained invalid-source fixture:
`.cache/milestone4-invalid-4df7323e-1d0b-4349-8db8-9fb42505ab73`.
Reviewed `.cache/screenshots/milestone4.png` with the image tool: dedicated macro
equation, inline math beside bold text/literal code, selected-object card and
updated thumbnail render correctly. The inspector scrolls as expected.

Extended the renderer diagnostic to visit the final slide after the second
slide (the original three-slide samples keep the same coverage), so it verifies
the new custom-macro slide in a fresh process. Separately approved command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PROJECT=.cache/milestone4-check-d7a9b3ae-220f-4438-aebf-831627ab7998 ./target/debug/lectern
```

Exited zero with WORKSPACE CHECK PASSED: four distinct populated thumbnails,
model geometry, divider resizing and 16:9 fit; last slide had two saved objects,
three typeset equations (one display, two inline), four loaded KaTeX fonts and
seven internal-only resource requests. No host network disconnection was made.

Final review retained detection of actual requested-font failures while
permitting empty, spacing-only and invalid-equation slides to remain editable;
forced font-use layout precedes the font wait. Requiring at least one loaded
font would incorrectly fail an otherwise valid empty/spacing-only equation. Macro dialogs now suspend document
actions while their draft is open. The final 40-test suite passed before those
small renderer/dialog guards; the guards are covered by the final build/native
rerun recorded below. Eight JavaScript checks and whitespace checks also passed.
Manual testing remains pending; Milestone 4 is not marked accepted.


One subsequent final native attempt stopped in the pre-existing Milestone 3
app-only snapshot helper with “The window has no rendered content after waiting
for frames”, before reaching math. Retained the failure; no capture guards were
weakened. Added an explicit empty-equation editing/undo check during the final
math readiness review. The final offline build completed without warnings;
JavaScript tests/syntax and whitespace checks passed again. Final native rerun
results are recorded below.


### Final Milestone 4 checkpoint verification

The final separately approved combined native command (editor diagnostic followed
by the fresh-process renderer command above) exited zero. Observed MATH CHECK
PASSED, EDITOR CHECK PASSED and WORKSPACE CHECK PASSED, with no GTK criticals,
preview or D-Bus warnings. This final run includes empty-source editing and
undo, the actual requested-font failure guard and modal macro-draft protection.
The fresh reopened custom-macro slide again rendered all three equations using
four bundled fonts with seven internal-only requests. All four thumbnails were
populated/distinct, and model geometry, navigation and resizing passed.

Final native fixtures:
- `.cache/milestone4-check-991ef760-0719-4b14-967f-dc24d715c750`
- `.cache/milestone4-invalid-44b12c16-3e65-4cfb-8443-54263c62edf6`

The full Rust suite passed 40 tests, eight JavaScript tests passed, the final
offline build completed without warnings and JS syntax/`git diff --check` passed.
Checked all 18 changed/new files for final newlines, trailing whitespace and
unexpected control characters. No dependencies, vendor assets, schema, software,
system settings or desktop integrations were installed/changed. Native testing
used separately approved host launches, preserving WebKit's sandbox; container
build isolation does not narrow this desktop chat's read visibility.

Ready for user testing, not milestone acceptance. See the seven concrete tests
in docs/VISUAL_EDITOR.md, particularly disconnected fresh reopen with a custom
macro and error/correction behavior. Launch from the repository with
`./target/debug/lectern` after closing older instances; expected success is the
normal editor with Defaults → Math macros and Create → Add Object. If a manual
test fails, retain source/example, observed behavior and terminal warnings;
correct the cause within Milestone 4 before rerunning. Do not begin Milestone 5.

Prepared a focused checkpoint covering mathematics, tests and documentation for
the existing authorized normal push to origin/main.


## 2026-11-21 — Milestone 4 accepted; arrow navigation and Background follow-up

The user reported all manual tests passed, including disconnected custom-macro
save/reopen, and explicitly approved Milestone 4. They authorized Milestone 5
linked figures under the existing workflow/approval requirements. Updated
AGENTS.md and SPEC.md; stop for approval before Milestone 6.

The user identified one remaining inline math issue: clicking exposed editable
source correctly, but arrows skipped the entire rendered expression. KaTeX
previews are noneditable browser atoms. Added source-coordinate Left/Right
navigation at/within math boundaries, including Shift extension; other Markdown
caret behavior remains native. Renamed Equation panel to Background. The user
withdrew the suggested background-color picker, so its color remains theme-owned.

Explained intended files before editing. Changed inline-editor.js, inspector.rs,
verification.rs, inline-editor tests and authorization/editor docs. Observed:
`node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
(nine contained tests); `bash dev/cargo.sh test --locked` passed all 40 Rust
tests; `bash dev/cargo.sh build --locked` completed without warnings using the
existing offline rootless container. Separately approved native command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Exited zero with MATH CHECK PASSED and EDITOR CHECK PASSED; the math diagnostic
now sends actual ArrowRight/ArrowLeft key events to the handler from both ends
instead of only programmatically putting the caret inside math. All prior
editor/Shift-resize/clipboard/history/save/reopen checks passed. Retained fixture
`.cache/milestone4-check-4d409e5f-029e-47eb-ba10-71f81b29143e`.
No GTK criticals or preview warnings appeared. Physical arrow-key delivery still
merits the documented user spot check. No dependencies, installation or desktop
settings changed. If a check fails, retain output/fixtures and diagnose before
rerunning; do not weaken isolation or download tools.

Milestone 5 planning uses existing GTK image decoders and Gio directory monitors;
no dependency download is planned. Source changes update decoded preview state,
not deck geometry/history. SVG previews will be rasterized without a base URI
before entering WebKit. Upstream rationale: librsvg does not execute scripts and
rejects external file references without a base file:
https://gnome.pages.gitlab.gnome.org/librsvg/doc/rsvg/
The linked-figure implementation and its verification will be recorded separately.


## 2026-11-21 — Milestone 5 linked figures implementation

Continued under the explicit Milestone 5 authorization recorded above. Explained
intended code/tests/documentation before editing. Files include new
src/figures.rs and src/figure_links.rs; model/render/stage/inspector/controller
and main/lib wiring; editor history rebasing for Save As; native verification
and assets/stage stage/verify/CSS; tests/figures.rs; SPEC.md, the project-format
and visual-editor guides, and new docs/LINKED_FIGURES.md. No schema, Cargo,
vendor-asset, dependency or host software change was needed.

Implemented Add Object → Figure with local PNG/JPEG/SVG filtering, validated
AddFigure and RelinkFigure operations, and source/status/Relink inspector fields.
New figures start centered/fitted within 60% of the slide; image changes never
change saved geometry. Contain fitting preserves the full image inside its box.
Relink retains selected identity, rectangle and stacking; shared source metadata
is preserved for other figures. Insertion/relink each take one history step.
Existing whole-object clipboard carries linked metadata across slides/projects.

Image input is bounded (32 MiB, 64 megapixels, 32768 pixels per axis) and decoded
on the Gio worker pool using existing GTK-reexported GdkPixbuf libraries. PNG
and JPEG decode directly; SVG rasterizes without a filename/base URI. Only
derived PNG previews reach WebKit through validated internal asset-ID/revision
URLs; the stage never receives raw SVG DOM or arbitrary filesystem routes. The
existing CSP, native navigation/resource allowlists and WebKit sandbox remain.
SVG external file references without a base URI are intentionally unavailable;
self-contained/embedded-image SVGs are the supported input. Previews fit within
2048 pixels per axis and a 128 MiB session PNG-data cache. Original sources are
not modified, copied or persisted as rendered data.

Gio parent-directory monitors watch relevant names, including atomic replacement.
750 ms metadata reconciliation also handles deletion/restoration and absent
parent directories. Relevant events force rereads; stale async generations are
discarded. Missing, corrupt or unreadable files replace only the preview with
a useful placeholder and retain the link/rectangle for recovery. Changes queue
while text editing/inspector drafts or preview regeneration are active, then
refresh derived thumbnails across all slides while preserving selection and
workspace. No deck/history mutation occurs on external file change.

Relative links are used when a chosen source lies below the saved project's
assets/ directory. Other selections stay absolute. Opening a chosen project
follows its validated local image links. Save As converts relative live links
(and undo/redo snapshots) to absolute links to the original files rather than
retargeting into the new folder. Rename-and-Save retains relative links as
the project folder moves. Native development access remains ordinary host
filesystem access, not the future Flatpak/portal sandbox.

Observed validation:
- Initial compile found an ambiguous String conversion in the source-file error
  mapper, then a worker-panic payload that required Debug formatting. Corrected
  both; no dependencies were fetched.
- All 45 Rust tests passed: the original 40 plus five figure tests for all image
  formats, bounded PNG-only stage output, blocked external SVG file references,
  overwrite/atomic replacement/missing/corrupt files, source/symlink/path limits,
  validated insertion/relink, shared links, clipboard/history, save/reopen and
  Save As history rebasing without file reads/copies.
- The first linked build reported unused diagnostic helpers before the native
  figure check was wired in. Final `bash dev/cargo.sh build --locked` completed
  without warnings in the existing offline rootless container.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  all nine contained tests; JavaScript syntax and `git diff --check` passed.

Separately approved native figure command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern
```

Exited zero with FIGURES CHECK PASSED. It observed eight actual Gio watch events;
verified overwrite/atomic replacement with changed aspect ratios, exact deck
equality before/after image changes, updated current and other-slide thumbnails,
missing/corrupt placeholders and restoration, native object clipboard, insertion
and relink history/geometry/selection, PNG/JPEG/SVG rendering, rejected invalid
insertion without mutation, save/reopen and fresh-process data validation. It
uses only generated files and synthetic DOM/native-control actions; actual
native file-dialog choices remain a manual check. Fixture:
`.cache/milestone5-check-38f41978-cc66-4b61-8b1b-40e19b9e0b10/Linked figure project`.

Reviewed app-only `.cache/screenshots/milestone5.png`: rasterized SVG inside the
retained rectangle, source/status/Relink inspector, selected Figure card, Arrange
below its properties and updated thumbnails are legible. Full path wraps within
the inspector; remaining controls scroll normally. No GTK criticals, D-Bus or
preview warnings appeared.

Final review applied the PNG cache budget to insertion/relink seeding, released
obsolete metadata cache entries and prefixed image URL path segments so even
valid dot-only imported IDs cannot be interpreted as parent-path segments. The
45-test suite, JavaScript checks, final warning-free build and whitespace checks
passed again. Final native batch results are recorded below. No installations,
downloads, host settings or integration permissions were changed.


### Final figure checks and editor capture retry

The final figure diagnostic after the cache/URL review again exited zero with
FIGURES CHECK PASSED and eight native watch events. New retained fixture:
`.cache/milestone5-check-e8416bce-3524-40a8-997c-728074999463/Linked figure project`.
A separate fresh process opened the earlier saved fixture using:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES_REOPEN=1 LECTERN_VERIFY_PROJECT='.cache/milestone5-check-38f41978-cc66-4b61-8b1b-40e19b9e0b10/Linked figure project' ./target/debug/lectern
```

It exited zero with FIGURES CHECK PASSED. All linked sources loaded; the final
SVG figure rendered with its saved rectangle and eight internal-only resource
requests. Reviewed the app-only milestone5-reopened.png capture: restored SVG,
matching thumbnail, and normal inspector/workspace are visible. No host network
disconnection was performed; manual disconnected reopen is still requested.

The following editor run in the same batch stopped before editing because an
initial thumbnail capture had no rendered content. An independent rerun passed
clipboard, fonts/selection, Arrange, property commits and scaled/Shift geometry,
then its app-only live-edit capture likewise had no rendered node. These are
recorded failures, not passing full editor runs. The same transient capture
condition was observed during Milestone 4. No assertions or render checks were
suppressed. Changed only the diagnostic snapshot helper to re-present Lectern
on its first missing-frame retry, allow a bounded five seconds, and include
visible/mapped/active state if it still cannot capture actual rendered content.
The diagnostic-only offline rebuild completed without warnings; rerun results
follow below. `git diff --check` and all 20 changed/new files' newline, trailing
whitespace and control-character checks passed.


### Final editor regression recovery and Milestone 5 readiness

The visibility report established that the snapshot failure occurred with a
visible, mapped but inactive window. The longer retry alone progressed through
all Milestone 3 functional assertions and save/reopen, then still lacked a
toplevel render node at the review capture. Added a diagnostic-only fallback
that captures the actual native content subtree (the existing ToolbarView and
workspace) when the toplevel lacks its cached node. It still requires a real
render node and writes an actual app-only PNG; it does not skip screenshots,
model/DOM checks or assertions. No product input/focus settings were changed.

The ensuing separately approved editor command exited zero with EDITOR CHECK
PASSED and MATH CHECK PASSED. It includes both directional math arrow-entry
events, active-span Markdown/math, fonts, macro dialog/errors, clipboard,
inspector commit semantics, exact geometry/Shift bounds, Arrange/slide ordering,
selection, history, thumbnails and save/fresh-process validation. Reviewed the
new milestone4.png: a readable dedicated macro equation and inline math/code,
normal inspector selection and thumbnails are present in the rendered capture.
Retained final editor fixture:
`.cache/milestone4-check-00a27c07-ac45-49eb-b648-f8a405419f6e`.
No GTK criticals, D-Bus or preview warnings appeared in the successful run.

Final state: 45 passing Rust tests, nine passing JavaScript checks, a warning-free
offline build, passing native figure/real-watch checks, passing fresh-process
figure rendering with internal-only resources, and passing full editor/math
regressions. The last source changes after the 45-test suite were confined to
the diagnostic capture helper and were compiled and exercised by that final
native run. Documentation records actual limitations and commands.

Ready for user testing, not Milestone 5 acceptance. Follow
docs/LINKED_FIGURES.md: native file chooser insertion of each format, source
overwrite/atomic replacement without movement, missing-file restoration/Relink,
undo/redo/clipboard, Save As relative-link behavior, and disconnected fresh
reopen. Recheck arrow entry and the Background label. If a test fails, retain
its source/example and terminal output; diagnose within Milestone 5. Do not
install software, download dependencies or weaken settings to work around it.
Stop for user approval before Milestone 6.

Preparing the focused Milestone 5 code/tests/documentation checkpoint for the
existing authorized normal push to origin/main; no release publishing.


## 2026-11-21 — Milestone 5 accepted; PDF/macros/sidebar/bounds refinements

The user reported all manual figure tests passed, including refresh, relink and
offline save/reopen. They requested linked PDF figures, deck-specific macros
with saved definitions visible, GNOME sidebar colors continuing through the
header, and accurate figure bounds after canvas resizing. They explicitly chose
single-page PDFs only. Milestone 6 remains unauthorized.

Explained intended code, tests, documentation and container recipe before
editing. Inspection reproduced \R with an empty macro table: KaTeX has this
standard command built in. Custom deck definitions already live in Deck data
and the dialog preloads that map. Found a separate overbroad clipboard behavior:
ordinary copied text carried every source macro. Now capture only macros used
by the object's math, recursively including aliases, skipping code/literal text.
The first suite after this refinement failed its obsolete assertion requiring
an unused macro to travel; updated it to assert only used definitions transfer.
New regressions cover unrelated text, aliases and a unique custom command.

Implemented pane-specific ToolbarViews/HeaderBars using Libadwaita's named
sidebar surfaces and backdrop colors. Retained GtkPaned dividers and editor
control groupings. References:
https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.9/css-variables.html#sidebar-colors
https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.OverlaySplitView.html

The figure issue was confirmed by the user as canvas resizing. The old free
frame resize with contain fitting introduced empty space. Canvas figure resize
now follows visible image proportions by default; text/equation Shift behavior
stays intact. Added a conditional Fit box to image action to remove existing
padding without moving the visible pixels, as one validated geometry/history
operation. File refresh/relink still preserves saved geometry.

PDF dependency preparation (read-only observations, no installation yet):
- Host has /usr/bin/pdfinfo, pdftoppm and pdftocairo and the existing
  libpoppler-glib.so.8 runtime owned by libpoppler-glib8t64:amd64. Do not add
  that pre-existing finished-app runtime to the host cleanup removal list.
- The offline development image has neither Poppler GLib nor PDF CLI tools.
  Its inspection shell lacked rg; used the file/tool absence results and APT
  simulations instead.
- Simulating libpoppler-glib-dev proposed 55 new container packages. A smaller
  runtime-only libpoppler-glib8t64 plan proposes 18 new packages, zero upgrades
  or removals. The wrapper uses the stable GLib/Cairo ABI and installed SONAME,
  avoiding extra Rust downloads or development-header dependencies.
- Prepared dev/Pdf.Containerfile based on the existing local Milestone 1 image,
  with only that runtime package as its explicit install. New image tag:
  localhost/lectern-dev:milestone5-pdf, role development-pdf. Updated build/verify
  wrappers and future cleanup image ordering. Host package removal list is
  unchanged. Focused cleanup tests use mocked package/sudo/Podman commands only.
- Prepared src/pdf_figure.rs with owned GLib document/page references, bounded
  Cairo rasterization and exact one-page validation, plus MediaType::Pdf and
  the native file filter. Generated reproducible ReportLab PDF fixtures for
  single-page portrait rendering and multipage rejection, using bundled tools.
  No scripts, URLs or raw PDF enter WebKit. API reference:
  https://poppler.freedesktop.org/api/glib/PopplerDocument.html

Proposed manually approved container build (downloads/install stay in the new
image, no host installation; only dev/ is the build context):

```bash
podman build --pull=never --network=slirp4netns:allow_host_loopback=false --tag localhost/lectern-dev:milestone5-pdf --file dev/Pdf.Containerfile dev
```

Expected: successful labelled image build; then existing cargo test/build
commands run with --network=none. On failure, retain output and diagnose; do not
weaken permissions, mount personal data or add host packages. This installation
still needs manual approval under AGENTS.md and the user's standing requirement.


### Approved PDF image, verification and first native refinement checks

Through the manual software command-approval mechanism, the prepared PDF image
build completed successfully. It fetched 2.019 MB of package-index updates and
5.762 MB of archives, installing 18 packages inside the new image (15.9 MB
reported additional image space), zero upgrades/removals. No host package or
Rust dependency was installed. Image ID:
`766b2d9498ddce8a42385c7437717c3b4e4d8ae23aad69aebefd19c6a6daa214`.
The host's pre-existing libpoppler-glib8t64 version is 26.01.0-2ubuntu0.3; it
remains excluded from cleanup. Future removal code adds only the labelled PDF
image before its WebKit parent; all 16 mocked cleanup tests passed, including
PDF/WebKit/agent/base ordering. Real cleanup removal mode was not run.

`bash dev/verify-container.sh` passed for the new image. Reviewed full mounts:
only /workspace (project, writable) and /workspace/.git (read-only) are host
user-data mounts. Container UID/GID 10001, zero effective/bounding capabilities,
no-new-privileges, no default route and only loopback; personal host paths,
engine sockets and host runtime directories absent. Installed library versions:
GTK 4.22.4, Libadwaita 1.9.1, WebKitGTK 2.52.6 and Poppler GLib
26.01.0-2ubuntu0.3. This verifies builds, not project-only reads for the desktop
chat or the future Flatpak sandbox.

The offline Rust suite passed all 48 tests: 45 preceding checks plus PDF
render/reject/persistence, tight portrait geometry/history and selective macro
clipboard dependency checks. Ten JavaScript checks passed, including built-in
R versus a unique presentation-specific custom command. The first native build
warned about a test variable shadowing the saved geometry; renamed it, restoring
a warning-free build. A new resize diagnostic initially assumed redo reselects
a restored object and hit a null selector; it now targets the restored figure
and enters selection via the pointer handler. This was diagnostic setup, not
a figure sizing failure.

The successful native figure rerun exited zero with FIGURES CHECK PASSED: PDF
portrait renders, multipage PDF rejects with its page count without mutation,
portrait canvas resize stays proportional without Shift, padded-box fitting
and exact undo work, while existing file-watch, clipboard, relink, geometry and
save/reopen checks continue passing. Fixture:
`.cache/milestone5-check-079224f4-e720-4dc6-80f5-e6bfbc7722c4/Linked figure project`.
Reviewed milestone5.png: PDF chart is readable and its selected frame is tight.

Dark/light 24-slide diagnostics also passed all equal-thumbnail, scrolling and
full-height pane/header layout assertions. Pixel samples confirmed sidebar
header/body colors match exactly: RGB 46/46/50 in dark and 235/235/237 in light,
the Libadwaita sidebar palette. A background-window light capture briefly showed
a not-yet-painted stage; strengthened only the appearance diagnostic to request
a real WebKit snapshot before its app capture, also retaining that stage image.
Subsequent final captures are reviewed below.

Used the PDF skill for reproducible ReportLab fixtures and Poppler visual QA.
The first bundled pdftoppm invocation warned about a read-only Fontconfig cache;
a system-tool rerender with process-local font configuration and a project-local
cache completed quietly. Reviewed the portrait and second-page PNGs: text, chart
and labels are legible and uncropped. Multipage fixture reports exactly 2 pages.
These are generated test sources, not user document changes or final artifacts.

The user then requested single pane borders and a bold Lectern header. Switched
to narrow GtkPaned separators, explicitly removed their double border/shadow,
and applied the native heading class to Lectern. Dividers remain draggable.
The final build passed without warnings; final native batch results follow.


### Final refinement verification and review

The final separately approved native batch exited zero with EDITOR CHECK PASSED,
MATH CHECK PASSED, SWITCH CHECK PASSED, FIGURES CHECK PASSED, and both dark/light
MANY SLIDES CHECK PASSED reports. The editor check explicitly reopened the macro
dialog and found its saved R/vect definitions prefilled; unique-command and
clipboard regressions establish deck scoping without confusing KaTeX's built-in
R. Three New/Open cycles reused both renderer and pane header controls without
GTK criticals. The fresh process reopened the PDF-containing figure fixture and
rendered both saved figures with nine internal-only resource requests.
Final math fixture:
`.cache/milestone4-check-c4ce5bce-f6d3-4e3e-8b0e-fc8cc02ebe94`.

Reviewed final dark/light native chrome captures: continuous GNOME sidebar/header
surfaces, bold Lectern heading, readable controls, and exactly one visible divider
pixel at x=244 and x=989 in the 1280-pixel capture. Sidebar header/body colors
match in each appearance. The 24 thumbnails retain 102-pixel height and a 3600
pixel scroll range. In the background GTK light capture some WebKit layers are
not included; the separately captured real WebKit stage image contains the full
heading, description, diagram and typeset equation. Used that image for stage
render QA and the GTK image for native color/header QA; no assertion was skipped.
The user has already reported the pane direction looks good and requested the
single-line/bold refinements now included. Physical divider dragging and light/
dark behavior remain part of the short final user retest.

All 48 Rust tests and ten JavaScript tests passed. All 16 mocked cleanup tests
passed. The final build completed offline without warnings; host ldd resolves
both Poppler libraries. Container isolation and installed runtime versions were
verified above. After the full Rust run, remaining code changes were the native
diagnostic selector/variable fixes, saved-dialog assertion, single-border/bold
polish and capture/layout checks; these compiled and passed the final native
batch. No Rust dependencies, host packages, host settings, GUI sockets in build
containers or desktop launchers were added.

The refinements are ready for user testing, not authorization to begin
Milestone 6. See docs/LINKED_FIGURES.md final refinement retest: single-page PDF
insert/refresh/relink/offline reopen and multipage error; portrait canvas resize
without Shift, edge placement and Fit box/undo; unique macro saved/prefilled in
its deck with an empty new-deck custom list; continuous sidebars, single borders,
bold Lectern and draggable dividers in light/dark modes. Retain source/examples
and terminal output if a manual check fails. Do not weaken isolation, install
host tools or start Milestone 6 while diagnosing.

Preparing two focused authorized checkpoints: the verified PDF development-image
workflow, then the app refinements and tests/docs. Normal push to origin/main;
no release publishing.

Git initially classified the small PDF fixtures as text, reporting whitespace
inside valid PDF tables during the staged check. Marked PDF files binary in
`.gitattributes` so reviews and whitespace checks handle them correctly; fixture
bytes are unchanged.

## 2026-11-21 — Milestone 6 authorization and implementation

User accepted all Milestones 0–5 refinements and their manual tests and explicitly
authorized Milestone 6, superseding prior stop instructions. Clean initial tree
on main at d88685b, preceded by 188555b, verified with git status/log. Updated
AGENTS.md and SPEC.md section 23 accordingly. Milestone 7 remains unauthorized.

Read AGENTS.md, SPEC.md, NOTES.md, docs/VISUAL_EDITOR.md, PROJECT_FORMAT.md and
LINKED_FIGURES.md and relevant model/editor/render/image code. Explained scope
and intended files before editing. Added no dependencies, downloads, packages,
container mounts, host settings or desktop integrations.

Implemented native draft dialogs under Defaults for Blank/Academic and shared
branding, ordered section creation/rename/reorder/removal, and Create → Slide
section assignment. Apply uses validated atomic Rust operations and bounded
history. Cancel keeps the document unchanged. Existing schema-2 fields suffice.
Removing sections clears only affected assignments, and undo restores both.
Shared logo links reuse bounded native decoding, internal PNG routes and watching;
all affected stage/thumbnails refresh. Replacing/removing a logo prunes its old
asset only if no slide figure still references it. Blank retains branding settings
and hides decorations. No per-slide branding elements or rendered HTML stored.

Academic roadmaps derive past/current/future states from section order and stable
assignments. Template decorations use theme colors; they do not move existing
objects. Long branding/section labels ellipsize, and many sections can become
cramped. Existing objects may overlap decorations; the dialog and guide explain
leaving header/footer room. These limits are deliberate for this milestone.

Commands executed and observed so far:
- `bash dev/cargo.sh test --locked` initially failed before compiling because
  /run/user/1000/libpod is read-only in the command sandbox. Retried via the
  approved command exception using unchanged rootless/offline container flags.
- First offline suite passed the preceding 48 Rust tests; build passed cleanly.
- Expanded suite initially failed compiling diagnostic-only API calls: AlertDialog
  uses its response signal rather than GtkDialog.response; WebKit snapshots
  return a Texture with save_to_png. Corrected those diagnostic calls.
- Expanded `bash dev/cargo.sh test --locked` passed 51 tests; the following
  `bash dev/cargo.sh build --locked` passed without warnings. Additional shared
  logo cleanup/history coverage added afterward; final results recorded below.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` exited
  zero (this host's runner groups the ten checks into two passing file suites).
- `git diff --check` passed.
- Attempted native diagnostic command below was rejected by automatic approval
  review before process creation: desktop integration requires manual approval,
  and the reviewer found no specific approval in this session. Requested user
  permission; no workaround attempted. Native appearance/input checks are not
  claimed as passed. Existing diagnostics replace clipboard contents.

Prepared native diagnostic (pending desktop approval):
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_TEMPLATES=1 ./target/debug/lectern`
It exercises actual template/section/assignment dialogs, prefilled drafts, Cancel,
section row rebuilding, stage roadmap, thumbnail presence and history. Writes
only an app-stage capture to .cache/screenshots/milestone6-stage.png. Existing
editor/figure diagnostics are suitable accepted-behavior regressions after approval.

Manual acceptance is documented in docs/TEMPLATES.md: shared logo changes on all
slides, Blank/Academic switch and Cancel, section reorder/remove/undo, logo
watch/missing/relink/errors, offline fresh save/reopen, and accepted editor spot
checks. Expected: all six exercises pass. Retain failed fixtures/output and
diagnose without installing tools or broadening integrations. Stop for user
acceptance before Milestone 7.

### Final headless verification checkpoint

Final `bash dev/cargo.sh test --locked` passed all 52 Rust tests (four new template
regressions plus the preceding 48). Final `bash dev/cargo.sh build --locked`
passed offline without warnings. JavaScript checks passed as above. No container
workflow/cleanup changes were made, so their preceding verification remains the
handoff evidence rather than a newly claimed check. Native diagnostic/manual
appearance, file chooser and physical-input acceptance remain pending desktop
approval and user testing. Preparing a focused implementation checkpoint and
normal push under existing authorization; Milestone 6 is not yet accepted.

Git checkpoint observed: `git add` of the 15 intended files, staged
`git diff --cached --check`, and `git commit -m 'Add shared Academic branding and section roadmaps'`
succeeded as 99929ee. `git push origin main` succeeded normally, advancing origin
from d88685b to 99929ee. `git status --short` was empty afterward. Native launch
approval remains pending; no GUI diagnostic or appearance result is asserted.

## 2026-11-21 — Approved native Milestone 6 verification

The user explicitly approved the native template diagnostic and existing editor/
figure regressions, including desktop access, app-only captures and clipboard
replacement. This resolves the preceding native-launch approval rejection; no
container mounts or host settings were changed. Initial working tree was clean.
Only NOTES.md is intended to change for this verification record unless a test
reveals a defect requiring a focused fix.

### Templates and roadmap

Executed through the approved desktop command exception:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_TEMPLATES=1 ./target/debug/lectern
```

Observed exit zero and `TEMPLATES CHECK PASSED`, with no warnings or GTK criticals.
The diagnostic exercises real native dialogs: Apply branding without changing
slide objects, saved values prefilled, Cancel discards a draft, section add/rename/
reorder with row rebuilding, assignment and rendered current-section highlight,
assignment undo/redo, and thumbnail presence. Reviewed app-stage capture
.cache/screenshots/milestone6-stage.png: institution and department are readable,
all five section labels appear in reordered sequence, Six first is highlighted,
and sample text, diagram and equation remain intact. This diagnostic uses the
default mark, not a chosen shared-logo file; physical file-chooser/shared-logo
acceptance and the full manual guide remain user checks.

### Editor and mathematics regressions

Executed:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern
```

Observed exit zero, `EDITOR CHECK PASSED` and `MATH CHECK PASSED`, without
warnings/GTK criticals. Reported checks passed for clipboard atomicity/history,
all four Arrange controls and boundaries, constrained resizing at slide bounds,
modifier changes/cancellation, inspector/scaled drag/resize, slide selection and
preview refresh, direct text, literal HTML, stale-message rejection, math errors/
recovery, inline active spans, prefilled macros and fresh-process validation.
Reviewed milestone3-live.png and milestone4.png: native pane/header surfaces and
bold Lectern remain intact; active task source, rendered text/math and roadmap
are visible. Inspector is intentionally scrolled in these captures.
Retained generated fixtures:
- .cache/milestone3-check-07b5be12-5b08-4d9e-97c8-23ea71ac8bcb
- .cache/milestone4-check-35853fec-a731-4817-8f3d-68a2af396906
- .cache/milestone4-invalid-b53c03ca-733e-4691-8575-ca79de0b9d71

### Linked figures and fresh-process reopen regressions

Executed:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES_REOPEN=1 LECTERN_VERIFY_PROJECT='/home/sawyer-greaves/repos/Lectern/.cache/milestone5-check-4cf2b54f-d2ab-4c78-afcf-e38445c55dd8/Linked figure project' ./target/debug/lectern
```

Both exited zero with `FIGURES CHECK PASSED`, no warnings or GTK criticals.
The initial run observed eight native watch events. Existing checks cover source
in-place overwrite and atomic replacement, refresh of off-slide thumbnails,
missing/corrupt source recovery, PNG/JPEG/SVG linking, relink identity/geometry,
clipboard/history, proportional portrait canvas resize, Fit box and exact undo,
single-page PDF rendering and atomic multipage rejection, save/load and a fresh
headless project validation. The second native process reopened the generated
PDF-containing project and rendered its saved images. Both renderer checks
reported 16:9, two preserved object rectangles and nine internal resource requests.
Reviewed milestone5.png and milestone5-reopened.png: the PDF chart is readable,
its selection frame is tight, both images render, thumbnails are populated, and
Defaults/Create/Edit plus the new template controls retain the GNOME pane layout.
Retained fixture:
.cache/milestone5-check-4cf2b54f-d2ab-4c78-afcf-e38445c55dd8/Linked figure project

All requested native diagnostics passed; no app code changed and no rebuild was
needed after the previously passing 52-test/offline build checkpoint. These
native controls/synthetic DOM tests and captures supplement physical input and
file-dialog testing. Host networking was not disconnected; the stage used its
internal resources. Milestone 6 still awaits user manual acceptance from
[docs/TEMPLATES.md](docs/TEMPLATES.md); do not begin Milestone 7.

`git diff --check` passed before committing this verification record. Commit and
normal push use the standing authorization; no release or force push.


## 2026-11-21 — Milestone 6 accepted; positioning refinements

The user reported all Milestone 6 manual tests passed and approved Milestone 6.
They requested compact slide reorder buttons beside Slides, fractional top/left
rulers, fractional position fields, and selected-object edge/center projections.
They clarified center-based X/Y for this pass; choosing corners or edge midpoints
is future work. Milestone 7 remains unauthorized. Recorded acceptance and scope
in AGENTS.md and SPEC.md section 24. Initial tree was clean at 1176b96.

Explained intended files before editing. Changes cover src/workspace.rs,
src/inspector.rs, src/editor.rs, src/project_ui.rs, assets/ui.css, stage CSS/JS,
focused tests/native diagnostics, docs/VISUAL_EDITOR.md and authorization/notes.
No dependency, schema, container, installation or host-setting changes.

Slide reorder buttons now sit adjacent to the heading in a compact centered row,
with flat native icon buttons. Stage draws viewport-only rulers from 0 to 1 with
adaptive major labels and 0.05 ticks. Four solid edge guides and two dashed center
projections follow selection and pointer geometry to rulers. An SVG overlay
outside the paper uses screen-space pixels and no input handling; it hides during
thumbnail capture and printing. Future exports must exclude editor chrome.

Inspector Center X/Y use fractions of slide width/height, step 0.01 and five
visible decimal places. Width/Height keep independent slide-unit sizes and the
accepted top-left resizing anchor. Changed-field tracking retains exact untouched
geometry despite display rounding. Rust validates converted operations and bounds
as before; save/load retains its existing top-left coordinate format. Center 0/1
for a positive-size object is still rejected by the on-slide policy. User-selectable
anchors, snapping and off-slide recovery remain future work.

### Offline checks

Executed `bash dev/cargo.sh test --locked` through the established rootless
container command exception: both runs passed all 53 Rust tests. New regression
covers exact unchanged geometry, center conversion, resize anchor independence
and atomic rejection with the concise bounds error. Existing 52 tests pass.
`bash dev/cargo.sh build --locked` passed offline without warnings.
`node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
(two file suites grouping the existing ten JavaScript checks). `git diff --check`
passed so far. Native editor diagnostic now covers center commits/steppers/history,
compact reorder heights, ruler alignment, guide positions/deselection and capture
exclusion in addition to existing editing regressions. Native results follow.

### Native positioning diagnostic investigation

Ran the existing approved command:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern`.
The first run timed out after the new center-position exercise. Added timeout
state reporting: stage ready/prepared, no busy task, but pending inspector bounds
error. Found the scripted step used an explicit 1.0 increment (one whole slide);
corrected the diagnostic to request 0.01, matching the configured UI step.
The next run passed center placement, deferred typing, immediate 0.01 step and
exact undo; a later scripted field edit still failed bounds validation. Added
diagnostic-only rejected-rectangle logging and observed attempted (-240,-80)
with a 480×160 box, i.e. zero center values. Updated scripted fractional inputs
to the widget's five-decimal precision instead of long raw f64 strings. Also
reinstall the diagnostic guide-assertion helper after structural page refreshes.
These failed runs are retained as failures, not counted as acceptance passes.
All diagnostic rebuilds used `bash dev/cargo.sh build --locked` offline and
passed without warnings. Final native results follow.

### Native editor and visual review — final passing run

One intervening launch failed initial thumbnail preparation with `Slide has no
rendered content`, before editor tests. Retried unchanged; the final run exited
zero with EDITOR CHECK PASSED and MATH CHECK PASSED. It reported the new LAYOUT
CHECK passed for center fractions, deferred typing, immediate 0.01 step and exact
undo, plus existing clipboard, stacking, fonts, Shift resize/bounds/cancellation,
scaled drag/resize, direct text, stale messages, slide history, macro error/
recovery and fresh-process validation checks. Diagnostic assertions also passed
for compact adjacent reorder controls, ruler geometry, six guide positions while
dragging/resizing, deselection and hidden overlays during capture. No assertions
were skipped. No warnings or GTK criticals occurred in the final run.

Reviewed .cache/screenshots/milestone3-live.png and milestone4.png: compact flat
up/down controls are beside Slides, top/left fractional rulers fit the paper,
solid edges and dashed center projections align with selected bounds, Center X/Y
show fractions, and thumbnails contain no guide lines/rulers. Accepted native
pane/header styling, text/math and Academic roadmap remain intact. The small
thumbnail/capture exclusion is by editor chrome, not a saved-data change.
Retained fixtures from the passing run:
- .cache/milestone3-check-ad6f964a-f891-4da5-ac0f-1aabca68c365
- .cache/milestone4-check-5a31907b-813a-4431-9607-54fdf3818740
- .cache/milestone4-invalid-e593ce0a-c851-4856-bbde-717a8e8fd892

`node --check assets/stage/stage.js` and `git diff --check` passed. The five
positioning refinement acceptance exercises are in docs/VISUAL_EDITOR.md; native
synthetic checks supplement those physical-input/window/pane checks. Milestone 6
is accepted; these subsequent refinements still await the user's manual testing.

### Native figure regression and final checkpoint checks

Executed the approved existing diagnostic:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern`.
It exited zero with FIGURES CHECK PASSED, eight native watch events, 16:9 paper,
two preserved rectangles and nine internal-only resource requests. Independent
numeric Width/Height, proportional figure resizing, Fit box/exact undo, source
refresh/relink/missing recovery, PDF rendering/multipage rejection, clipboard,
history and save/load/fresh-process validation all passed. Reviewed milestone5.png:
the selected portrait PDF has a tight frame, Center X/Y read 0.50000, all six
projections reach their rulers and the four thumbnails have no editor guides.
Fixture: .cache/milestone5-check-7827bc8d-74fe-4119-a972-633d7cdccd9d/Linked figure project.

Final `bash dev/cargo.sh test --locked` passed all 53 tests. The final source had
already built offline without warnings; native editor/math/figure checks passed
against that binary. No software installed/downloaded, no host settings changed,
no added container integrations, and no Milestone 7 implementation. Existing
cleanup/isolation results were not rerun because their workflow did not change.
`git diff --check` passed. Preparing a focused checkpoint and normal push to
origin/main under standing authorization. Stop for the five user acceptance
exercises under “Positioning refinement acceptance” in docs/VISUAL_EDITOR.md.


## 2026-11-21 — Slide organization, alignment and ruler appearance

User accepted the positioning refinements and requested background-colored rulers
in light/dark mode, drag thumbnail reordering, thumbnail right-click Duplicate /
Delete, and Left/Center/Right text/equation alignment. Milestone 7 remains on hold;
the user has one more feature to request. Clean starting tree at 7b3a0f9.
Recorded scope in AGENTS.md and SPEC.md section 25. Explained intended code/tests/
docs before editing. Main implementation adds src/slide_controls.rs; edits model,
workspace/controller/inspector, editor bridge, stage/render assets and diagnostics.
A later focused thumbnail-capture fix also touches src/thumbnails.rs and stage.rs,
explained before that edit. No dependencies, installs or container changes.

### Ruler appearance

Stage listens to Libadwaita's app appearance, applies it on load and on live
changes, and sets editor-only color tokens. Dark ruler background is #242424,
close to the stage surround; light is #f6f5f4. Contrasting labels/ticks and existing
projection guides remain. Slide theme/content is unchanged. Native diagnostic
forces each app-local appearance, asserts computed colors and captures only the
app and WebKit stage, without changing system settings.

### Thumbnail organization

New local GTK DragSource/DropTarget controllers transfer only workspace-scoped
slide IDs. Before/after insertion feedback, a thumbnail drag icon and edge
scrolling support longer decks. Drops from other workspaces/apps are rejected.
Right-click opens Duplicate slide / Delete slide. Duplicate inserts/selects a
copy after the source, with fresh slide/object IDs and retained section, content,
styles and links. Footer/overview numbers are derived. Delete retains section and
source metadata/files and selects a neighbor if necessary. Last-slide deletion
is disabled and rejected by the model. All operations are validated atomically,
support history and save/load, and reinstall row gestures after list rebuilding.

### Text and equation alignment

Inspector offers Left/Center/Right for text and math. Text uses its existing
alignment metadata. Math adds an optional align field, defaulting legacy equations
to center; centered values are omitted from saves. Non-center math alignment is a
schema-2 extension that old builds safely reject. Equations/captions align inside
the existing box/padding. Source, fonts and geometry stay independent. In-place
text now offers alignment alongside Done/Cancel. Validated alignment joins the
text session's single undo step, and Escape restores both source and alignment.

### Verification so far and failures retained

- First `bash dev/cargo.sh test --locked` failed to compile two existing clipboard
  fixtures missing the new math alignment initializer. Updated those fixtures to
  explicit Center. The next suite passed the preceding 53 tests.
- Added three regressions for duplicate/delete identity/content/history/numbering,
  drop boundary conversion and text/math alignment roundtrip/legacy defaults.
  `bash dev/cargo.sh test --locked` passed all 56 tests.
- One native diagnostic build failed its generic controller lookup type bound;
  cast through GtkEventController before the concrete controller. Rebuilt with
  `bash dev/cargo.sh build --locked` successfully offline, without warnings.
- `node --check assets/stage/stage.js` and
  `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  (two file suites grouping the ten existing JavaScript checks).
- Initial expanded approved native command:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 ./target/debug/lectern`.
  The real GTK menu, local prepare/drop handlers, derived numbers, text alignment
  and exact undo produced SLIDE CHECK PASSED. The run also repeatedly reported
  no cached GTK render node during preview regeneration and ended with exit 143;
  it is not counted as a complete editor pass. Reviewed initial dark/light
  captures: ruler colors blend correctly; the GTK light capture omitted WebKit's
  paper content, consistent with the existing cached-surface limitation.
- Added a narrow real-WebKit snapshot fallback when GTK has no cached stage node,
  using the same crop/normalization and session/epoch checks. Both initial and
  edited previews use it; edited captures still hide guides. Also allow a painted
  frame between synthetic popup opening and action activation. Native color QA
  now retains direct stage captures as well as GTK app images. Rebuilds passed
  offline without warnings. Final results follow.


### User ruler styling correction — 2026-11-21

While verification continued, the user requested no border, an exact background
match, and bolder labels/graduations. Updated the planned ruler palette to no
fill/stroke on the ruler background rectangles, letting the native stage surround
show through. Labels are now 600 weight / 10px and ticks 1.25px, with appearance-
appropriate contrast. No approximation of the background color is needed.
Updated CSS, native appearance assertions, SPEC.md and the editor guide. Earlier
filled-ruler captures are superseded and will be replaced by the final captures.

### Bounded native checks and final ruler appearance

The second combined native run passed slide management and existing editor checks
through source save/reopen, then ended with SIGTERM/143 before the math portion;
it was not counted as a full pass. Split the new slide/appearance checks into
`LECTERN_VERIFY_SLIDES=1` within the existing editor diagnostic, leaving the
longer legacy editor/math regression independent. A first bounded run passed all
behavior checks but could not obtain a final cached GTK capture. Added an actual
GTK child snapshot fallback to the diagnostic capture helper (no desktop-wide
capture or assertion skip). The final bounded command:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_SLIDES=1 ./target/debug/lectern
```

Exited zero with SLIDE CHECK PASSED and EDITOR CHECK PASSED. No warnings, GTK
criticals or thumbnail failures occurred. It exercises the real GTK prepare/drop
callbacks, right-click popover actions, fresh identity/derived numbering, exact
undo and inspector/in-place text alignment. It also asserts both appearance
modes use no ruler fill/border and semibold labels. Reviewed rulers-dark.png,
rulers-light.png and slide-controls.png: borders/fills are gone, ticks/labels
are stronger and the native stage surround shows through. Dark full-app capture
shows content; as previously observed, some light GTK captures omit WebKit's
paper content. The companion direct WebKit captures rulers-stage-dark.png and
rulers-stage-light.png establish the stage content and ruler rendering. These
are separate stage/chrome captures, not edited composites.

Final build after the ruler correction passed offline without warnings.
The 56-test Rust suite passed after the linked-figure duplication regression and
snapshot fallback changes; the final borderless CSS/native assertion correction
was then compiled and passed the bounded native diagnostic. JavaScript syntax
and existing ten checks passed. Remaining editor/math and figure results follow.

### Independent mathematics regression

The legacy combined regression was again terminated with SIGTERM/143 after its
text save/reopen checks; it also printed a broken socket warning while shutting
down. Added diagnostic-only `LECTERN_VERIFY_EDITOR_ONLY` and `LECTERN_VERIFY_MATH`
selectors so the same assertion blocks run independently rather than claiming
an interrupted combined run passed. No product checks were removed.

Executed:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_MATH=1 ./target/debug/lectern`.
Observed exit zero, MATH CHECK PASSED and EDITOR CHECK PASSED, without warnings or
GTK criticals. This includes left-aligned dedicated KaTeX output verified through
the inspector/computed styles, restoration to center via undo, macro dialog draft
validation and prefill, local errors/recovery, inline active spans/arrow entry,
clipboard, history and project/fresh-process save validation. Reviewed the final
milestone4.png: readable math/text, new Alignment dropdown, borderless contrasting
rulers, guides, thumbnails and native panels remain intact.
Fixtures:
- .cache/milestone4-check-efc7f386-0254-404e-a957-33854864fcb2
- .cache/milestone4-invalid-bcdeda4d-63b0-4d90-88ad-067f2f48b81c

### Independent native editor regression

Executed:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.
Observed exit zero and EDITOR CHECK PASSED without warnings or GTK criticals.
All legacy editor assertions ran: native clipboard, font inheritance/overrides,
stacking, fractional fields, immediate/deferred commits, constrained resizing,
cancellation, drag/resize, Markdown active spans, literal HTML, stale bridge
messages, live editing, selection, history and fresh-process persistence. The
final model-to-DOM geometry check and app capture also completed. Fixture:
.cache/milestone3-check-72a2103a-4f86-4f81-b822-bd7ee004e96b.
Together with the separate math and slide-management modes, this covers all
assertions from the interrupted combined diagnostic without bypassing checks.

### Native figures and final verification

Executed:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern`.
Observed exit zero, FIGURES CHECK PASSED, eight native watch events, preserved
16:9/two-object geometry and nine internal resource requests, without warnings
or GTK criticals. Refresh/replacement, missing/corrupt sources, thumbnails,
relink, clipboard/history, independent inspector sizes, proportional resizing,
Fit box/exact undo, PDF rendering/multipage rejection and save validation passed.
Reviewed milestone5.png: readable portrait PDF, tight frame, populated thumbnails,
center fractions/guides and the final borderless bold ruler styling. Fixture:
.cache/milestone5-check-add10325-daaf-4e6b-9658-2afd320b0e3a/Linked figure project.

Final `bash dev/cargo.sh test --locked` passed all 56 tests. The final binary
built offline without warnings; independent native slide/appearance, editor,
math and figure groups all passed. JS syntax and the existing JavaScript checks
passed. `git diff --check` passed. Updated the editor guide with all five manual
acceptance exercises and separately runnable native modes. Physical drag/cancel,
edge scrolling, right-click behavior and offline manual save/reopen remain user
acceptance checks; synthetic diagnostics are not claimed as physical input.

No software/dependency downloads, host settings, container integrations, cleanup
removals, export work or Milestone 7 changes. Existing Git authorization covers a
focused commit and normal push to origin/main. Stop for the user's testing and
remaining requested feature before moving on.


## 2026-11-21 — Refinements accepted; video object discussion

The user reported all five manual tests passed, approved the thumbnail/alignment/
ruler refinements and said the rulers look better. They requested discussion of
a final feature before Milestone 7: video objects with MP4 and animated GIF at
minimum, with additional sensible formats allowed. Updated AGENTS.md and SPEC.md
section 26 to record acceptance and the discussion boundary. Initial tree clean
at e9d315a. No media code, dependencies or export work started.

Read current spec/authorization/notes and media settings. Inspection command:
`rg -n 'enable_media|media|video|gif|PDF export|frozen|Export' src/stage.rs SPEC.md Cargo.toml dev/Containerfile dev/WebKit.Containerfile`.
Observed stage playback is explicitly disabled (enable_media false), with capture/
streaming also disabled. Video was earlier future scope; export still requires
self-contained offline HTML and static PDF using frozen assets. These need an
explicit agreed video design before implementation. Consulted official GStreamer
playbin documentation on decoder discovery/playback; decoder/runtime support must
be verified rather than inferred from a filename. No packages installed, native
launch performed, files imported or tests rerun for this documentation-only update.


## 2026-11-21 — Video implementation authorized

The user immediately authorized implementing video import, ending the discussion
boundary. The earlier acceptance-only docs checkpoint 2f5bc7c was pushed normally
to origin/main. Implementing linked MP4/M4V, animated GIF and WebM before Milestone
7, as explained in commentary; recorded scope in SPEC.md section 27/AGENTS.md.
Files include src/video.rs, model/render/stage/editor/controller/inspector/link/
clipboard code, stage assets, fixtures/tests, docs and optional dev image recipe.
No software downloads or host changes have occurred.

Read-only inspection of the existing rootless PDF image (no host data mounts,
network disabled, cap-drop all/no-new-privileges/non-root) found GStreamer core,
pbutils/app, playback, VP8/WebM, MP4 demuxing and GIF loaders, but no libav/H.264
decoder or CLI ffmpeg/gst-launch tools. Host paths show pre-existing libav and
OpenH264 plugins. These host runtime packages are excluded from future cleanup.
APT simulation inside the image:
`apt-get --simulate --no-install-recommends install gstreamer1.0-libav`
proposed 61 new container packages, zero upgrades/removals. Prepared the reviewable
optional dev/Media.Containerfile and exact build command in dev/README.md. Its
package download/install still requires explicit manual approval. The current
PDF build image is unchanged so GIF/WebM and other checks can continue offline.

Implemented bounded native poster decoding using the already installed stable
GStreamer GLib ABI, plus size/frame-budget-validated GIF decoding, source revision
identity, media range parsing, native resource streaming and an explicit preview
lifecycle. No new Rust dependencies. Generated tiny red/blue animated GIF, VP8
WebM and H.264 MP4 fixtures using dev/tests/make_video_fixtures.py with existing
host GStreamer encoders only: 89, 9520 and 9737 bytes respectively. No downloaded
media/tools/scripts were used. Official native API references consulted:
https://gstreamer.freedesktop.org/documentation/pbutils/gstdiscoverer.html
https://gstreamer.freedesktop.org/documentation/app/appsink.html

Observed checks so far:
- Initial cargo check during wiring failed because the new previewing field had
  not yet been added to Stage; completed that wiring.
- `bash dev/cargo.sh test --locked` passed all existing 56 tests offline.
- New video tests initially used the wrong clipboard test API signature; corrected
  to the existing capture/prepare interface.
- `bash dev/cargo.sh test --locked --test video -- --nocapture` passed four tests:
  real GIF/WebM posters, useful corrupt/mismatched-file failures, MP4 decoding or
  explicit missing-decoder feedback, bounded range parsing, and validated video
  state/history/relink/clipboard/serialization. MP4 decoding is NOT yet claimed
  in the PDF container: its allowed missing-decoder branch passed. The new image
  will require a strict MP4 decoding run, not silently accept that branch.
- Native preview/streaming, fresh-process reopen and codec image checks remain.
The optional new image and muted native video diagnostic will be requested through
manual approval; all unaffected implementation work continues meanwhile.

## 2026-11-21 — Approved codec image and native video verification

The user explicitly approved both pending requests: the exact container-only
codec build below, and the muted native video diagnostic with generated local
media, app-only captures and clipboard replacement. No sound-output, camera or
microphone check was authorized or performed. AGENTS.md records those approvals.

Executed:
`podman build --pull=never --network=slirp4netns:allow_host_loopback=false --tag localhost/lectern-dev:video --file dev/Media.Containerfile dev`
Succeeded: image a0181483db3709d501b5ab936b88a518c40440d0a5fa5ec20f7e80c27d54217f,
61 new container packages, zero upgrades/removals, 57.1 MB downloaded/157 MB
installed in the image only. gstreamer1.0-libav 1.28.2-1; retained Poppler
26.01.0-2ubuntu0.3, GTK 4.22.4, Libadwaita 1.9.1 and WebKitGTK 2.52.6. The PDF
image remains intact. No host package or Cargo dependency was added.

`bash dev/verify-container.sh` passed for the media image. Reviewed full mount
output: project /workspace rw and .git ro are the only host user-data mounts;
UID/GID 10001, CapEff/CapBnd zero, NoNewPrivs 1, loopback only/no default route;
host home/runtime and engine sockets absent. Overlay backing paths refer to
Podman's storage, not a mounted home. This verifies the container, not this chat's
read visibility. Updated cargo/verification defaults to the approved video image.
Cleanup lists the labelled media image before PDF/WebKit parents and keeps host
runtime packages excluded. No real cleanup removal was run.

Observed automated checks:
- `bash dev/cargo.sh test --locked`: 62 Rust tests passed offline, including all
  six video tests. LECTERN_REQUIRE_MP4=1 in the wrapper requires actual H.264
  decoding; the earlier missing-decoder allowance cannot silently pass here.
- `bash dev/cargo.sh build --locked`: warning-free offline build passed.
- `node --check assets/stage/stage.js`: passed.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs`: passed
  both file suites (10 individual assertions/tests).
- `python3 dev/tests/test_cleanup.py`: all 17 mocked cleanup tests passed.
- `git diff --check`: passed.

Native diagnostic development exposed and corrected these failures:
- Host launch could not resolve compile-time /workspace fixture paths: use the
  current repository directory and unique disposable .cache source copies.
- Drawing an animated GIF to canvas correctly draws its default/first frame
  under the HTML standard, so this was an invalid animation test. Replaced it
  with actual rendered snapshot pixel changes; GIF animation passed.
- A fixed-delay MP4 seek assertion raced the seek completion. Wait for seeked
  with a bounded timeout and assert the requested position instead.
- Redo restores a pasted object without selecting it, as in the existing editor.
  Explicitly select that restored video before testing Relink.
- Full state/playback-time checks then passed, including rapid preview
  cancellation, source refresh/missing recovery, clipboard/history, relink and
  save/load. A fresh process reopened four retained video posters and advanced
  muted MP4 playback from the saved project. Those initial checks did not yet
  establish decoded visible video pixels; strengthened the diagnostic below.

First successful final-state fixture:
.cache/video-check-a7ece282-a278-4127-abf5-dee7e8f44feb/Video project
Native command: `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_VIDEO=1 ./target/debug/lectern`
Fresh process: add `LECTERN_VERIFY_VIDEO_REOPEN=1` and
`LECTERN_VERIFY_PROJECT='/home/sawyer-greaves/repos/Lectern/.cache/video-check-a7ece282-a278-4127-abf5-dee7e8f44feb/Video project'`.
Both exited zero. Sources remain available in that disposable fixture directory.

Image review found blank WebKit video pictures despite advancing playback time.
Added real decoded-frame pixel assertions and a native app-widget capture, which
correctly failed with transparent WebM frames. This was a real rendering failure,
not accepted as a screenshot limitation. A process-local
WEBKIT_DISABLE_DMABUF_RENDERER=1 run passed actual GIF/MP4/WebM pixels, seeking and
all state checks; native capture video-native-preview.png showed the fixture's
white moving ball. One GLib-GIO warning about an already-closed sandboxed WebProcess
D-Bus connection appeared during teardown after exit-zero success. A narrower
WEBKIT_GST_DMABUF_SINK_DISABLED=1 run passed WebM but still failed MP4 frame pixels;
that narrower switch alone is insufficient. Continuing with video-sink-specific
compatibility checks before finalizing, preserving stage acceleration if possible.
Primary references consulted for these diagnostics:
https://html.spec.whatwg.org/multipage/canvas.html
https://docs.webkit.org/Ports/WebKitGTK%20and%20WPE%20WebKit/Graphics.html
https://github.com/WebKit/WebKit/blob/main/Source/WebCore/platform/graphics/gstreamer/MediaPlayerPrivateGStreamer.cpp
https://github.com/WebKit/WebKit/blob/main/Source/WebCore/platform/graphics/gstreamer/WebKitWebSourceGStreamer.cpp

Existing editor-only native regression passed with exit zero:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.
Observed clipboard/history, Add, all Arrange actions, center fractions/deferred
properties/steppers, Shift resize at bounds/modifier switching/cancellation,
scaled gesture commits, cross-slide undo, in-place text/literal HTML/stale bridge
rejection and fresh-process reopen all passed. Fixture:
.cache/milestone3-check-3b2e83f4-afe5-4d85-915a-f80fd00d1ebe.

Final video rendering result: WEBKIT_GST_DISABLE_GL_SINK=1 plus the earlier
DMA-BUF sink switch passed. Removed the insufficient DMA-BUF switch and kept
only WEBKIT_GST_DISABLE_GL_SINK=1, set before GTK/WebKit initialization and only
when the user has not supplied an explicit value. This disables the problematic
GL video sink for this process; it does not disable the stage renderer or change
system settings. The final plain diagnostic command (no environment workaround
supplied by the caller) passed actual WebM/MP4 frame contrast, GIF rendered
animation, MP4 seeking/loop/mute, rapid cancellation/reopen, refresh/missing
recovery, clipboard/history/relink and save/load, exit zero without warnings.
Final fixture: .cache/video-check-a0ed177f-46c5-461a-988c-4710e362d69a/Video project.
Reviewed video-native-preview.png and video-webm-preview.png: real white ball
fixture pictures, native controls and Close button are visible. Preview disables
editing/navigation; the accepted inspector placement and native pane styling
remain visible. Also reviewed the static poster/selection/ruler capture.

Repeated `bash dev/cargo.sh test --locked`: all 62 tests passed, including strict
MP4 decoding. Final offline build passed warning-free. `bash -n dev/cargo.sh
dev/verify-container.sh dev/cleanup-development.sh` and `git diff --check` passed.

Fresh process with the final default sink and final fixture passed (exit zero):
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_VIDEO=1 LECTERN_VERIFY_VIDEO_REOPEN=1 LECTERN_VERIFY_PROJECT='/home/sawyer-greaves/repos/Lectern/.cache/video-check-a0ed177f-46c5-461a-988c-4710e362d69a/Video project' ./target/debug/lectern`.
It verified four posters plus actual decoded MP4 pixels and muted advancing
playback. No host network disconnection was performed; physical offline restart
and sound-output testing remain explicit manual acceptance exercises in docs/VIDEO.md.

Math regression command:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_MATH=1 ./target/debug/lectern`.
Observed MATH CHECK PASSED and EDITOR CHECK PASSED: equation insertion/editing,
inline active spans, errors/recovery, macros, clipboard, history and save/reopen.
Fixtures .cache/milestone4-check-fc4c4a12-feff-44a1-8e97-b8b7f83fa6bd and
.cache/milestone4-invalid-dd06cd36-70a2-41fe-ba8a-23edb24b4d54.

Final native figure regression:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES=1 ./target/debug/lectern`
passed with exit zero. Observed 16:9 slide, two preserved object rectangles,
nine internal resource requests, eight native watch events, FIGURES CHECK PASSED.
Fixture .cache/milestone5-check-7fd40145-6c53-45f5-823f-198046551265/Linked figure project.
Manual video acceptance remains pending. docs/VIDEO.md has six specific exercises
covering local format imports/geometry, playback/settings, preview lifecycle,
refresh/relink/errors, history/save/offline reopen, and accepted editor regressions.
Milestone 7/export implementation has not begun; stop for user testing/approval.

Figure cold reopen command also passed exit zero:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FIGURES_REOPEN=1 LECTERN_VERIFY_PROJECT='/home/sawyer-greaves/repos/Lectern/.cache/milestone5-check-7fd40145-6c53-45f5-823f-198046551265/Linked figure project' ./target/debug/lectern`.
Observed FIGURES CHECK PASSED, preserved two rectangles and internal-only resource
requests. Final code/docs checkpoint is ready for normal commit/push and user
manual testing; no release publishing or Milestone 7 work is authorized.

## 2026-11-21 — Video accepted; keyboard and sidebar refinements

The user reported all six video manual tests passed and approved the feature.
They authorized three final refinements before Milestone 7: selected-object arrow
movement, removing thumbnail captions, and focus-gated numeric wheel edits plus
removing the redundant Inspector heading. Updated AGENTS.md/SPEC.md authorization.
Initial working tree clean at b689eb5; no installation/download or new desktop
integration. Milestone 7 remains unauthorized.

Explained scope and intended files before edits. Implemented one-unit plain-arrow
nudges through typed editor requests and validated SetRect/history operations,
with bounded movement and selection retention. Native window and canvas routes
agree; edit-field/caret keys retain their handling. Page Up/Down retain slide
navigation. No saved format change or new model operation was needed. Removed
only visible thumbnail captions; saved titles/content remain intact, with numbered
row tooltips. Defaults now starts the inspector. Disabled each spin button's
existing wheel controller while focus is outside it; focus restores that handler's
original propagation phase. Inactive wheel events can propagate to panel scrolling
without synthesizing scroll deltas or consuming smooth/kinetic input. +/- and typed
commit behavior remain unchanged.

Files: src/editor.rs, navigation.rs, stage.rs, project_ui.rs, workspace.rs,
inspector.rs, assets/stage/stage.js, tests/editor.rs, src/verification.rs,
AGENTS.md, SPEC.md, docs/VISUAL_EDITOR.md and this log.

Observed so far:
- First `bash dev/cargo.sh test --locked` failed to compile because slide dimensions
  are u32 while object geometry is f64. Corrected explicit dimension conversion.
- Next offline Rust run passed the existing 62 tests; added a meaningful nudge
  test for fractional coordinates, all four bounds, history and JSON roundtrip,
  plus typed bridge direction validation. Final full run in progress.
- `bash dev/cargo.sh build --locked` passed warning-free after the focused native
  input diagnostic was added. No dependencies were added or fetched.
- `node --check assets/stage/stage.js` and
  `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  (two suites containing ten tests). `git diff --check` passed.
- Native planned/executing check under the existing editor diagnostic approval:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_INPUT=1 ./target/debug/lectern`.
  Exercises canvas/native nudge routes, history, deselected navigation, actual
  wheel-controller focus phases, caption/heading absence and app-only capture.
  Physical wheel/trackpad propagation remains a manual acceptance exercise.

Manual acceptance: four detailed exercises in docs/VISUAL_EDITOR.md under
Keyboard and sidebar refinements. Run ./target/debug/lectern using the approved
native launch workflow. Check all object types/bounds/history, caret/native field
arrows/video preview, inactive vs focused wheel behavior, and simplified sidebars.
Expect all four exercises to pass; retain failing project/output on failure.

Observed final initial verification:
- Full offline Rust suite passed all 63 tests (new nudge/history/bounds test included).
- Focused native INPUT CHECK PASSED and EDITOR CHECK PASSED, exit zero. All five
  numeric spin controllers were disabled outside focus and restored inside focus.
  Canvas/native nudges retained slide/selection and undo; deselected arrows navigated.
  Viewed .cache/screenshots/input-refinements.png: numbered thumbnails have no
  captions and the selected-object panel/layout remains intact. Native traversal
  also verified the redundant Inspector label is absent.
- Broader native editor-only regression passed exit zero, including clipboard,
  Arrange, fractional deferred typing/immediate steppers/exact undo, Shift resize
  at bounds/modifier switching/cancel, gesture commits, selection, cross-slide undo,
  direct text/literal HTML/stale requests and fresh-process reopen. Fixture:
  .cache/milestone3-check-621b6211-e4da-40b8-a72d-602d7aefbaa6.
  Command: `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.

Final review aligned native modifier filtering with existing navigation (Caps Lock
must not turn a selected-object arrow into slide navigation), added explicit native
preview/text-edit guards, and strengthened the focused diagnostic to include a
lock modifier. Rebuilding and repeating that focused native check before commit.

Final repeated checks passed: warning-free offline build; all 63 Rust tests;
INPUT CHECK PASSED / EDITOR CHECK PASSED with the lock modifier, exit zero;
`git diff --check` clean. No further code changes after these checks.
No cleanup/container isolation rerun was needed: tooling, mounts and dependencies
are unchanged. Existing isolation evidence and all prior accepted video behavior
remain recorded above. Ready to commit/push normally; manual acceptance of these
four new exercises remains pending before any Milestone 7 work.

## 2026-11-21 — Milestone 7 authorized; export implementation

The user passed all four keyboard/sidebar manual tests and accepted refinements.
They authorized Milestone 7 and requested inspector Escape/blank-area focus release.
Read AGENTS.md, SPEC.md, NOTES.md and relevant visual editor, project format,
template, figure and video documentation. Initial tree clean at 3c2a28c. Explained
scope/intended files before edits; updated authorization (SPEC section 29).
Milestone 8 remains unauthorized. Existing desktop-chat/rootless media image,
offline builds and focused commit/normal push workflow continue. No downloads,
dependencies, host installation or broader mounts introduced.

Implemented inspector root focus target and Escape/blank-hit handlers. Existing
focus-loss commits apply typed changes without losing selected-object identity;
interactive children retain clicks. Extended the approved INPUT diagnostic for
both actions and typed commits/undo.

Milestone 7 work in progress: shared renderer slide_body, frozen bounded asset
snapshot, original raster bytes, native Cairo-generated vector SVG from linked
SVG/single-page PDF (no imported DOM/scripts), portable installed font faces and
glyph fallbacks, embedded KaTeX assets, independent offline HTML viewer/runtime,
and native ephemeral WebKit Print to File with exact 16:9 pagination validation.
Separate HTML/PDF export menu actions; no schema or stored HTML change. Destination
revision checks and same-folder temporary writes preserve prior outputs on error.
Source/project paths are blocked as destinations. Sources do not enter HTML.
Own generated temporary files are cleaned, never user source files.

New intended files include src/export.rs, export_fonts.rs, export_vector.rs,
export_ui.rs, export_verification.rs, assets/export/export.css/js, tests/export.rs
and docs/EXPORT.md; existing renderer/controller/inspector/resources/tests/docs
updated as needed. Read PDF skill for render-and-inspect QA; existing bundled
Poppler pdfinfo/pdftoppm available, no installation required. This app's WebKit
printing is used for layout consistency, rather than drawing slide text separately.

Observed failures/fixes so far:
- Initial compile failed on ambiguous File.by_ref (Read and Write both imported);
  made Read::by_ref explicit. Corrected an export match arm to consume its Result.
- First export tests: 2 passed, 1 failed because replacing .woff names also matched
  the .woff2 prefix. Replaced whole url(fonts/name) tokens instead; all three focused
  export tests passed offline, including frozen-source independence, vector paths,
  font data, geometry, missing sources, output conflict and symlink rejection.
- Generated diagnostic SVG raw string ended at a hex fill color; fixed its raw
  delimiter. Removed unused diagnostic imports after observing compiler warnings.
- Warning-free offline builds passed before initial native export run. Added the
  explicit WebKit print-backgrounds setting during review; native PDF appearance
  still needs inspection before any success claim.
- `node --check assets/export/export.js` and `git diff --check` passed.

The user explicitly approved the prepared new native diagnostic:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EXPORT=1 ./target/debug/lectern`.
Approval covers existing desktop connection plus WebKit Print to File, generated
five-slide project/HTML/PDF under .cache/export-check-*, app-only captures and muted
exported-media checks. No physical printer, network disconnection, sound output,
camera or microphone. Recorded in AGENTS.md. Running that check now; no export
pagination, native output or appearance success claimed yet.
Primary API references consulted:
https://webkitgtk.org/reference/webkit2gtk/2.25.4/WebKitPrintOperation.html
https://gnome.pages.gitlab.gnome.org/librsvg/Rsvg-2.0/method.Handle.render_document.html
https://fontconfig.pages.freedesktop.org/fontconfig/fontconfig-devel/

Native export progress:
- First run stopped generating JPEG: the native encoder rejected RGBA8. Changed
  that generated fixture to RGB; this was diagnostic setup, not import/export I/O.
- Next native run passed HTML/PDF creation and independent Poppler pagination:
  five pages, each 960×540 points (16:9), unchanged deck. Fixture:
  .cache/export-check-77fc6c20-b09a-4663-be51-888e18a2b037.
- Ran `pdfinfo`, `pdffonts`, `pdftotext -layout` and
  `pdftoppm -scale-to 1400 -png` against its presentation.pdf. Observed 5 pages,
  correct dimensions, embedded subset fonts, searchable/extracted slide text,
  no PDF JavaScript. Poppler emitted repeated 'Bad bounding box in Type 3 glyph'
  warnings from WebKit/Skia's glyph output. Rendered all five pages and visually
  reviewed them: equations, vectors, raster figures, PDF figure, posters, branding,
  section highlighting and numbering present with no visible glyph defect.
  Retain this backend quirk in verification; do not call these commands warning-free.
- Extended native verification to reopen the actual file:// HTML in a fresh
  ephemeral view, check navigation, app-only captures, muted MP4/WebM decoded frame
  pixels and real GIF frame changes. It first failed its synthetic navigation
  because a dispatched document-target event has no Element.closest method.
  Hardened the viewer target check and dispatch from body as real keys do.
- Full offline suite passed 66 Rust tests. JS source syntax and existing ten
  JavaScript tests passed. Subsequent font/paper/source-alias refinements are
  being rebuilt/rechecked before the final result is recorded.

Native results after viewer correction:
- Extended export diagnostic passed exit zero. Fixture:
  .cache/export-check-8de19ea9-069f-44ef-aec4-fdfe3896910b.
  It reopened the actual standalone file:// HTML, checked navigation and absent
  editor DOM, captured slides 1/4/5, verified muted WebM/MP4 playback plus decoded
  bright fixture pixels, and verified real GIF rendered-frame changes and cleanup.
  Reviewed all three captures: frozen math/fonts, vector/raster figures, shared
  branding/roadmap and media posters present. Adjusted toolbar opacity to hide it
  until bottom-center hover or keyboard focus, keeping footers unobstructed.
- Copied presentation.html/pdf into .cache/export-portable-8de19ea9 and renamed
  only the generated fixture's sources/ to sources-away/. While original source
  paths were unavailable, fresh-process command passed exit zero:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EXPORT=1 LECTERN_VERIFY_EXPORT_REOPEN='/home/sawyer-greaves/repos/Lectern/.cache/export-portable-8de19ea9/presentation.html' ./target/debug/lectern`.
  This included frozen-media decoded pixels/GIF animation, navigation/fonts/math.
  Moved PDF still reports five 960×540pt pages and renders independently; Poppler
  glyph warnings persist as noted. Restored only that generated source directory
  afterward so the saved diagnostic project remains useful. No network setting
  was changed; explicit network-disconnected browser testing remains manual.
- Approved editor INPUT diagnostic passed exit zero with new Escape and blank-area
  callbacks. Both committed different typed center fractions, moved focus to the
  inspector root, retained selected identity and supported undo; existing native/
  canvas arrows, focus-only spin wheel phases and sidebar checks also passed.
- Added further native error checks for linked-PDF source destination aliases and
  invalid equations, plus a fourth Rust export test for unavailable fonts, literal
  untrusted titles and rendered glyph/font embedding coverage. Final checks follow.

Final review and regression results:
- Four export tests plus the previous suite: 67 Rust tests passed offline. Tests
  cover frozen source independence, original raster resolution, vector paths,
  fonts/glyphs and unavailable fonts, literal untrusted titles, media embedding,
  output conflicts/symlinks and preserving literal internal-looking URL text.
  Embedding now targets image src attributes, never rewrites arbitrary slide text.
- Final native export run passed all success and error checks, including resource
  auditing (only initial document/data/blob), invalid-math rejection, linked-PDF
  destination alias rejection and preserved prior PDF output. Fixture:
  .cache/export-check-e4329093-889f-4fea-a6c9-f82d2dc88331.
- Re-ran pdfinfo and rendered all five pages for that fixture. All five PNG hashes
  exactly match the previously visually reviewed page images. `pdfimages -list`
  lists only two original raster figures and three video/GIF stills; SVG/PDF
  figures and shared logos remain vector content, not rasterized slide pictures.
- Native editor-only regression passed exit zero after the shared-renderer change,
  including property commits/steppers, clipboard, Arrange/history, Shift gestures
  at bounds, selection, direct editing, bridge validation and fresh-process reopen.
  Fixture .cache/milestone3-check-f69f1f60-84f2-4bd1-ac8f-1b605d21b1a8.
- Native math regression passed exit zero: equation insert/edit, inline active
  spans, local errors/recovery, macros, clipboard/history and save/reopen. Fixtures
  .cache/milestone4-check-522d6126-988c-4ee2-a71a-6db155e0b6da and
  .cache/milestone4-invalid-c7b4bc93-932e-4849-b7c1-c02807b82847.
- Source-path errors now name the source file; invalid pending inspector drafts
  block export, and focusable/interactive inspector children retain clicks.
  PDF figures use the same native page appearance renderer as editor previews.
- Frozen snapshots expose read-only deck access. Combined encoded vector/media
  budget is 192 MiB, without retaining duplicate preview PNG buffers; documented
  alongside 128 MiB input / 64 MiB font CSS / 256 MiB final HTML limits.
- Existing native runtimes only: Fontconfig/librsvg/Cairo/Poppler were already
  present in the image and host. No installation, dependency, cleanup-removal
  list, mount or network-policy change. Future packaging declarations remain M8.

Building the final attribute-embedding revision and repeating approved focused
export/input checks before commit. Manual Milestone 7 acceptance remains pending;
docs/EXPORT.md has seven detailed exercises including network-disconnected fresh
browser/PDF viewing. Do not begin Milestone 8 without user approval.

Final build/checkpoint verification completed:
- `bash dev/cargo.sh test --locked`: all 67 tests passed on final source.
- `bash dev/cargo.sh build --locked`: warning-free offline build passed.
- Final approved export diagnostic passed exit zero; final fixture:
  .cache/export-check-22c83e18-19e2-4d18-9597-6c1013077e83.
  Includes actual file reopening, navigation, no external resource requests,
  muted frozen WebM/MP4 frames, GIF animation, cleanup and error checks.
- Repeated native INPUT check on final build passed exit zero, including Escape/
  blank-area commits/undo, focus and selected-object retention, numeric wheel
  gating and native/canvas arrow behavior. Both focus release modes were observed.
- Repeated `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs`
  passed its ten tests/two file suites. JS syntax and `git diff --check` passed.
- Final PDF again has five 960×540pt pages. Final page PNGs 1/2/3/5 match prior
  reviewed images exactly. Page 4 changed after aligning linked-PDF appearance
  rendering with the editor; viewed that final page separately and confirmed
  its raster/SVG/portrait PDF figures and branding are correct. Viewed final HTML
  slide 1 capture: portable font/math layout and unobstructed footer are correct.
  Poppler's documented Type 3 glyph-box warnings remain, without an observed
  visual glyph defect. Physical viewer/offline acceptance remains for the user.

All Milestone 7 implementation work is ready for manual testing. Seven acceptance
exercises are in docs/EXPORT.md; retain failed files/logs for diagnosis. Installation,
mount/network policies and cleanup tooling are unchanged, so no new isolation or
cleanup-removal changes were introduced. Stop before Milestone 8 packaging.

Focused inspector checkpoint committed as a87abf7. The remaining export feature,
regression evidence and authorization documentation are being committed as the
Milestone 7 checkpoint, followed by a normal origin/main push. No releases.

## 2026-11-21 — Milestone 7 accepted; polish and authoring guides

The user passed all seven export manual checks and approved Milestone 7. They
requested retaining inspector scroll when leaving fields, custom theme/template
starters and AI guidance, Linux packaging advice, and modern code/task styling.
Clarifications: starters/guides only, importer later; theme means color palette,
while templates own positioning/default sizes; future personal machines may be
current Fedora/Arch as well as Debian/Ubuntu. Updated AGENTS.md/SPEC.md section 30.
Milestone 8 remains discussion only. Initial tree clean at 0b3711e. Explained
scope and intended files before editing. No installation, dependencies or mounts
changed; retain offline rootless media image and normal commit/push workflow.

Focus bug cause: grabbing the inspector container as a focus target asks GTK's
scroller to reveal its top edge. Clear GtkRoot field focus instead, without a new
scroll target; focus-loss commit and selected identity remain. Native INPUT check
passed with added lower-panel scroll assertions: Escape and blank-click leave
focus empty and retain the adjustment value after settling. Existing arrow,
property commit/undo and wheel-gating checks also passed, exit zero.
Command: `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_INPUT=1 ./target/debug/lectern`.

Code styling now shares rounded/padded chips with subtle background/border in
static and live text. Task boxes use rounded CSS geometry and drawn checkmarks,
retaining disabled checkbox roles and the original glyph/source offset mappings.
Task prefixes remain visible only on active lines; no clickable inputs, fenced
syntax or saved-format changes were introduced. Native style/live/export checks
are in progress with generated text and disposable outputs.

Created examples/customization/palette.starter.json and template.starter.json,
clearly marked lectern-authoring-draft. docs/CUSTOMIZATION.md explains every color
role, fractional top-left coordinates versus inspector centers, default sizes,
shared bindings/content separation, override/migration concerns, bounds, validation,
and copy-paste AI prompts. No file is advertised as importable today. A Python
standard-library check parsed both files, validated hex colors, palette references,
all fractional bounds and absence of literal colors in the template; passed.

Packaging research/recommendation recorded in docs/PACKAGING_OPTIONS.md: retain
Flatpak as a private cross-distro option for current Ubuntu/Fedora/Arch, with
actual portal/watch/restart/codec/export tests still required in Milestone 8.
Private bundles require no public Flathub listing; runtimes are separate and need
availability on each machine. .deb/local build are reasonable for a controlled
host set; AppImage also needs deliberate ABI/library/plugin compatibility work.
No packaging/install command executed. Sources consulted:
https://docs.flatpak.org/en/latest/basic-concepts.html
https://docs.flatpak.org/en/latest/single-file-bundles.html
https://www.debian.org/doc/debian-policy/ch-binary.html
https://docs.appimage.org/reference/best-practices.html
Authoring contrast target checked against primary W3C guidance:
https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html

Observed checks so far:
- `bash dev/cargo.sh test --locked`: all 67 Rust tests passed offline.
- `bash dev/cargo.sh build --locked`: warning-free offline builds passed.
- `node --check assets/stage/inline-editor.js`, existing ten JS tests/two suites
  via `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs`, and
  `git diff --check` passed.
- Host development-header search found no GTK headers at that path; used existing
  cached GTK bindings (GtkRoot.set_focus), with no host installation needed.
- New style diagnostic was reviewed before execution: use focused numeric fields
  for actual focus-loss commits, the editor value API, and root-targeted Escape
  so cancellation is exercised rather than merely dispatching a document event.

Native style check passed exit zero:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_POLISH=1 ./target/debug/lectern`.
Observed rounded code and both task states, noninteractive markup, matching live
styles, unchanged source after real editor Escape/cancel, light/dark app captures,
and valid disposable HTML/PDF exports. Output fixture:
.cache/text-polish-0de93f40-efad-4a29-92a4-33c2358cda30.
Viewed text-polish-light.png, text-polish-dark.png and text-polish-editing.png:
code chips and rounded boxes align with surrounding text and preserve the accepted
sidebar/guide layout. Ran `pdftoppm -f 4 -l 4 -scale-to 1500 -png` on polish.pdf,
then viewed page-4.png: rounded background, empty/checked boxes, text/math and
Academic branding/roadmap match. No visual defect observed. Existing backend
glyph warnings are logged in the generated render.log, as documented in M7.

Starter JSON standard-library validation, code source syntax, ten JS tests and
whitespace checks passed. Full offline Rust tests are being repeated on the final
source, followed by the existing editor-only native regression for task/caret
editing and history. Four manual polish exercises are documented in
VISUAL_EDITOR.md. Packaging discussion is in PACKAGING_OPTIONS.md; no packaging
work or installation was performed.

Final offline Rust run passed all 67 tests. Existing native editor-only regression
also passed exit zero, including direct text/task-line source/caret handling,
clipboard/history, Arrange, property commits/steppers, scaled/Shift gestures and
fresh-process reopen. Fixture:
.cache/milestone3-check-2ab37dcd-f246-423f-b805-9d9b07c68d6d.
Command: `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.

Strengthened the lower-inspector focus regression once more to type and commit
a changed font value (then undo), not just clear an unchanged field. Rebuilt
warning-free offline and repeating that focused check before commit. No product
code changes after the passed styling/export/editor regressions.


Final strengthened INPUT check passed exit zero: both Escape and blank-click
committed a changed lower-panel font value, preserved its scroll adjustment,
cleared field focus and supported undo. Final code build was warning-free;
all 67 Rust tests and ten JavaScript tests passed, and source/JSON/whitespace
checks passed. No further product changes after these checks. Manual polish
acceptance is pending (four exercises in VISUAL_EDITOR.md). The user must decide
when to proceed with Milestone 8; private Flatpak is recommended, not implemented.

Editor polish committed as 587b6cc. Committing the separate palette/layout
starters, AI authoring/packaging guides and updated acceptance/authorization
record next, then pushing both checkpoints normally to origin/main.

## 2026-11-21 — Palette/template importer authorization and implementation

The user explicitly authorized the importer, superseding the previous deferral.
Milestone 8 is still gated on subsequent explicit user approval after importer
acceptance. Packaging, installations, dependency downloads and new integrations
were not started. Latest prior polish has automatic/native verification; do not
state the user reported all four polish manual checks passed. Initial checkout
was clean on main at the reported checkpoint; existing work was preserved.

Explained scope/files before editing. Added a strict data-only lectern-design v1
contract, native draft import/selection under Defaults, embedded project-local
palette/template definitions, schema-3 saves with schema-1/2 in-memory migration,
explicit role: paint bindings and fixed hex overrides. No matching-color intent
inference. Existing objects/geometry/fonts remain unchanged by selection. Custom
new-object defaults affect later insertion only; media contain-fits its box.
Shared branding/numbering/roadmap stay derived. Editor/thumbnails/HTML/PDF use the
same resolved renderer, including custom logo freezing. Cross-deck paste freezes
object text/panel colors; same-deck paste retains roles. Shared decoration follows
the destination palette. Starters are now importable v1, with explicit equation
color_role and a header-fitting logo height; the guide explains draft conversion.

Validation: 64 KiB regular local files, no final symlinks/FIFOs; strict supported
fields, fixed bindings, exact twelve hex roles, role references, finite bounds,
size/font limits, reserved/duplicate design IDs, 32 designs per kind. Identical
reimport reuses an entry; a differing same-ID file is refused with a new-ID remedy.
Read/validation/conflict failures do not mutate the deck/history; Cancel discards
all draft definitions and selections. No imported CSS/HTML/JS/expressions/remote
resources are executed. No new dependencies or host tools were introduced.

Executed commands and intermediate observations:

- `bash dev/cargo.sh test --locked` initially could not initialize Podman in the
  parent write sandbox (`/run/user/1000/libpod` read-only). Used the already
  authorized narrowly scoped command exception; did not alter isolation/mounts.
- First compilation caught a captured dialog bool needing a move closure and an
  unused Rect import; corrected both. First new export test used unavailable
  container font Adwaita Sans; corrected its fixture to installed DejaVu Sans,
  following existing export-test practice. A duplicate-key test quoting typo was
  corrected. These were failed intermediate runs, not reported successes.
- Offline suite then passed all 72 Rust tests. Added a sixth importer test for
  actual bounded regular-file reads, symlink/missing/directory rejection, count
  limits, cross-kind ID conflicts and invalid embedded settings; the expanded
  suite passed (73 total). `.cache/importer-tests.log` contains results.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  both test files (ten individual source assertions); no JS source changed.
- `bash dev/cargo.sh build --locked` passed warning-free, using the existing
  localhost/lectern-dev:video offline/rootless wrapper. Build log:
  `.cache/importer-build.log`. No downloads or permission expansion.
- `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_CUSTOMIZATION=1 ./target/debug/lectern`
  passed IMPORTER CHECK and TEMPLATES CHECK, exit zero. This extends the approved
  native template/export diagnostic: native selectors, Cancel, history, geometry/
  font retention, new-object defaults, actual resolved WebKit colors, structured
  save/load equality, thumbnails, app-only stage capture and HTML/PDF export.
  First result: `.cache/importer-result-f0bd1b68-26ea-4cb8-bc65-efbef57a80b2`.
  Visual review correctly showed fixed legacy text colors against the new dark
  paper, and revealed poor contrast in the intentionally partial test palette.
  Improved only the diagnostic fixture to use a coherent dark role set and
  readable fixed overrides; new text is inserted on a new blank slide for
  unobscured visual checking. Final native run and regression checks follow.

Recovery: retain fixture/log, correct invalid design fields or use a new ID and
retry; Cancel keeps the current presentation. Do not install tools, broaden
mounts/integrations or weaken WebKit/Podman isolation to recover. Manual physical
chooser interactions, real offline restart and user PDF/browser review remain
acceptance checks in docs/CUSTOMIZATION.md. Passing automation does not approve
Milestone 8.

Final observations (2026-11-21):

- The diagnostic's revised Add slide callback initially held a Workspace RefCell
  borrow across a synchronous synthetic click, causing an abort. Cloning the
  button before emitting the callback fixed the harness; normal user clicks do
  not hold that diagnostic borrow. Corrected diagnostic then passed, including
  explicit selected-object retention across palette and template switching.
- Final diff review removed redundant unreachable match arms, made custom header
  section/past/future roadmap colors resolve their explicit roles, and preserved
  the established built-in unchecked-task background. No unrelated layout work.
- Final `bash dev/cargo.sh test --locked` passed **73 Rust tests**; final
  `bash dev/cargo.sh build --locked` passed warning-free offline. JSON syntax and
  `git diff --check` passed. Existing JavaScript files passed unchanged.
- Final native importer/template check passed exit zero; result project and
  four-page HTML/PDF/capture: `.cache/importer-result-70bb4075-3a98-4467-9cef-e1c5512c35ef`.
  All four PDF pages were rendered with existing `pdftoppm` and inspected: custom
  paper, shared components, roadmap, numbering and new role-bound content agree
  with the stage. Existing equation boxes remain fixed, so palette/template
  changes do not auto-fit clipped content/captions; sizing remains explicit.
- Existing editor-only regression passed exit zero, including Markdown/task/caret,
  properties, gestures, stacking, clipboard/history, add-slide selection and
  fresh-process reopen. Command:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.
  Log `.cache/importer-editor.log`; fixture
  `.cache/milestone3-check-10d89a16-94f2-4e63-82fb-14b091de5bb7`.
- Final fresh-process custom-project reopen diagnostic passed IMPORTER CHECK and
  TEMPLATES CHECK, exit zero, including the final header role assertion. Command:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_CUSTOMIZATION=1 LECTERN_VERIFY_PROJECT=/home/sawyer-greaves/repos/Lectern/.cache/importer-result-70bb4075-3a98-4467-9cef-e1c5512c35ef ./target/debug/lectern`.
  Reopened result: `.cache/importer-result-a4c97267-fc05-4de9-b581-29d6898efaff`.
  Log `.cache/importer-reopen.log`. The same Poppler Type 3 bounding-box warnings
  noted for Milestone 7 occurred during PDF PNG rendering; no glyph corruption
  was visible in reviewed pages. No physical printer/network disconnection,
  audio-output, camera or microphone test was run.

Remaining user acceptance: six specific exercises in docs/CUSTOMIZATION.md,
including physical file choosers, invalid inputs, role/override and new-object
semantics, source-file independence, real offline restart, and portable HTML/PDF
viewing. Latest polish manual acceptance is still not claimed. Importer is ready
for that testing after committing/pushing; **STOP before Milestone 8 until the
user explicitly approves moving on**. No packaging tools/integration were added;
the accepted native development app and existing cleanup tooling remain available.

Final reopened five-page PDF was also rendered page by page with `pdftoppm`
and visually inspected after the role refinements: correct 16:9 pages, final
page present, no extra blank page or editor chrome, consistent role colors and
no visible glyph corruption. The fixed original equation frames still clip
captions rather than being silently resized by changing templates.

Git checkpoint commands planned under existing authorization: explicitly stage
only importer files, `git commit -m "Import validated palettes and templates with offline persistence"`,
then `git push origin main`. Expected: focused commit and ordinary fast-forward
push. If protection/network rejects either, retain the commit/worktree, report
the exact failure, and do not bypass protection or force-push.

Observed Git result: importer commit `9a8b31b` was created successfully and
`git push origin main` succeeded (`923e306..9a8b31b`, no force). The subsequent
status was clean and HEAD...origin/main was 0/0. Recording that observed result
in this log-only follow-up checkpoint; importer acceptance remains pending.

## 2026-11-21 — Ready-made import examples

The user said the importer looks good and requested a theme and template to try.
This is an examples request, not explicit approval to begin Milestone 8; packaging
remains gated. Explained intended files before editing. Created:

- examples/customization/copper-ink.palette.json: warm paper/navy text/copper accents.
- examples/customization/seminar-top-roadmap.template.json: top roadmap under the
  shared header, 7% side margins, 32-unit new text and larger default boxes.
- docs/CUSTOMIZATION.md: links and specific trial instructions.

Validation executed: a disposable schema-3 deck embedding and selecting both
exact definitions was written under .cache/design-example-validation. Running
`./target/debug/lectern --check-project .cache/design-example-validation` passed:
“Valid project: schema 3; 1 slides; 0 elements”. This exercises authoritative
Rust definition, bounds, binding and role validation; no app source changed,
so no rebuild or new automated test was necessary. `git diff --check` passed.
Standard-library luminance calculation found ink/paper 12.13:1, muted/paper
5.80:1, ink/surface 10.73:1, ink/code_surface 10.15:1 and task mark/fill 6.05:1.
No GUI appearance check is claimed for these new examples.

User trial: start a new presentation; import each file through its corresponding
Defaults dialog and Apply. Add sections/assign a slide to see the top roadmap,
then insert new objects to exercise defaults. Existing geometry and fixed colors
are retained. If an import fails, retain the message and files; no dependency
installation or packaging step is needed. Commit/push under standing authorization.

## 2026-11-21 — Importer accepted; personal designs, text defaults and Help

The user confirmed both examples import and look good, explicitly accepting the
base importer. They requested (1) reusable designs across app restarts, (2) Lectern
Dark, (3) Help with saveable authoring templates/AI guide and (4) an editable demo.
They additionally requested theme-specific title/heading/body/etc. colors/fonts/
sizes, selectable per text object. This explicitly extends the earlier color-only
theme boundary. These follow-ups take priority; packaging remains on hold.
Explained scope and intended files before editing. Initial working tree was clean.

Findings and implementation:

- Prior imports persisted inside saved projects, but not in a global New-project
  catalog. Packaging would not fix that. Added a bounded, versioned personal
  library at GLib user-data/lectern/designs.json (XDG_DATA_HOME, normally
  ~/.local/share/lectern). Apply remembers imported/selected custom designs;
  Cancel does not. Atomic merge/replacement under an advisory lock, regular-file
  checks and useful conflict/corruption errors preserve previous data. Projects
  still embed their own definitions; unselected library designs are not copied
  into every project. Project definitions win catalog conflicts; no silent
  replacement. Undo is document history, not library uninstall. Existing projects
  can remember a design by selecting it and clicking Apply once.
- Built-in IDs lectern-default / lectern-dark are now labelled Lectern Light /
  Lectern Dark. Dark supplies all twelve contrasting role colors without changing
  native chrome. The authored built-in sample uses explicit role colors; no
  matching-value migration of real user objects occurs. Cross-project clipboard
  now freezes built-in Dark colors as well as custom themes correctly.
- Theme version 2 adds exactly four text_styles: title/heading/body/caption,
  with validated font_family (null inherits presentation font), font_size and
  color_role. Version-1 color palettes remain valid and use standard named text
  defaults. Template version 1 stays unchanged. Schema 4 saves explicit per-object
  preset bindings and property override flags; schemas 1–3 migrate in memory
  without guessing old intent. Text-style selection/reset/detachment supports
  history, clipboard and resolved editor/HTML/PDF fonts. Typography changes do
  not silently move or resize boxes. Manual changes pin only changed properties.
- Help submenu and F1 open a native offline guide with a Save authoring kit button.
  Each save creates a fresh folder with README.md and both complete JSON starters,
  never overwriting previous kits. Guide/starter bytes are compile-time bundled;
  no checkout, network, external browser or new integration is required.
- Help also opens a fresh editable ten-slide demo after normal unsaved-work
  confirmation. It demonstrates Markdown/tasks, inline/display math and a unique
  macro, positioning, style inheritance, sections/branding, linked SVG/PDF and
  muted GIF/MP4/WebM, persistence and exports. Bundled generated fixtures are
  materialized in app-owned data; a content-derived folder name preserves sources
  used by previously saved demos across updates. Existing unexpected/modified
  demo files are not overwritten. Sources are separate from the repo at runtime.

Executed verification so far:

- `bash dev/cargo.sh test --locked` first caught a missing explicit Vec type in
  the new native draft helper; corrected before proceeding. No installation,
  dependency download, broad mount or host setting change was used.
- Expanded offline suite passed 80 tests, then 81 after strengthening explicit
  legacy typography migration/guide-display coverage. Tests cover library reload,
  idempotence/conflicts/merge/corruption/symlinks, versioned theme/fonts/sizes,
  independent text overrides/reset, Dark and custom clipboard appearance,
  resolved export fonts, bundled kit preservation and offline demo source/model
  persistence. Latest output is .cache/followup-tests.log.
- `bash dev/cargo.sh build --locked` passed warning-free offline using the same
  verified rootless localhost/lectern-dev:video image. No cleanup-tool changes
  were necessary because no development tools changed.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  both existing files (ten source assertions); JavaScript was unchanged.
- `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HELP=1 ./target/debug/lectern`
  passed exit zero with HELP CHECK PASSED. It checks actual Help content, native
  theme and text-style controls, font/size overrides/reset, library availability
  in New, unsaved-work protection, all ten demo slides and HTML/PDF output.
  Result: .cache/help-check-1f5e0f6a-7aa7-4984-84bc-ebb8aef65a87.
- Repeated in a fresh process with LECTERN_VERIFY_HELP_REOPEN=1; passed without
  recreating the test library entry. Result:
  .cache/help-check-dee77160-dced-4ac9-add3-f12b33bc4f73.
  Diagnostics use only .cache/verification-design-library, never the real user
  library. They do not establish actual installed Flatpak storage behavior.
- Rendered all ten exported PDF pages with existing pdftoppm and reviewed them.
  Text/colors/code/tasks/math/branding/page counts were sound. Review caught the
  demo curve's reliance on external stage CSS when used as a standalone linked
  SVG: it appeared black. Replaced it with a self-contained styled SVG; no product
  renderer broadening. Native guide display now uses tagged native headings and
  joined prose, while the saved guide retains exact Markdown/syntax examples.
  Repeating native checks/visual review after these fixes. The known Poppler
  Type 3 bounding-box warnings remain, without visible glyph corruption.

Native extension command (existing editor/template/export integration only):
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HELP=1 LECTERN_VERIFY_HELP_REOPEN=1 ./target/debug/lectern`.
Expected: HELP CHECK PASSED and exit zero; retain the printed fixture/log on
failure. Physical chooser interaction, user library/restart and user media
preview checks remain manual. No physical printer, sound-output, camera, mic,
network disconnection or actual installed-package check was performed. Follow-up
acceptance instructions are the six exercises in docs/CUSTOMIZATION.md.

Final follow-up verification (2026-11-21):

- Final offline suite passed **82 Rust tests**; final build warning-free. Added a
  busy-library preservation test, stronger dynamic export-font resolution coverage
  and rejection of duplicate text-style keys. Both unchanged JavaScript test files
  passed. JSON syntax and git diff --check passed. Logs: followup-tests.log and
  followup-build.log under .cache.
- Dark contrast calculations: ink/paper 13.13:1, muted/paper 8.43:1,
  ink/surface 10.22:1, ink/code background 8.79:1, accent/surface 6.75:1.
- Final normal-backend Help check passed exit zero, including native color/font/
  size override flags, independent inheritance across theme changes, reset,
  detachment, undo/redo, New, protected Demo opening, source validation and both
  exports. Log .cache/help-complete.log; result:
  .cache/help-check-7a15e653-88cf-4ab8-9044-a8eae5b4a4c8.
  Synthetic programmatic focus changes emitted GtkText focus-out warnings; these
  are recorded rather than hidden and need physical-input acceptance.
- Earlier final-SVG/guide run also passed in a fresh process using the persisted
  test library: .cache/help-check-c6e4f8d1-e501-49f1-b92f-17a4f3598f63.
  Reviewed the native Help dialog and text-style selector captures, all ten demo
  PDF pages, then rerendered/reviewed the two corrected SVG pages. The figure is
  now self-contained, legible on a light panel in either theme; captions, math,
  task boxes, derived branding/numbering and page count render correctly.
  Captures: .cache/screenshots/help-dialog.png and theme-text-style.png.
- Base importer regression passed IMPORTER CHECK and TEMPLATES CHECK, exit zero,
  with schema-4/version-2 starter and personal catalog integration. It exercised
  project-local selections remembered into the catalog as well as retained
  geometry, selection, history, save/reopen and export. Log:
  .cache/help-importer-regression.log; result:
  .cache/importer-result-86463841-a32e-4ae7-b86f-fe82c2c0854c.
- Existing editor-only regression on the normal backend failed its document-focus
  assertion (documentFocus=false). An isolated repeat could not snapshot the
  inactive window (mapped=true, active=false); no focus/system policy was changed.
  These are NOT recorded as passing default-backend editor runs. Logs:
  .cache/help-editor.log and help-editor-repeat.log.
- The same accepted diagnostic on the existing X11 backend passed every assertion
  and parent exit zero, including clipboard, Arrange, typed/step properties,
  Shift gestures, direct editing, history, add-slide selection and fresh reopen:
  `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.
  Fixture .cache/milestone3-check-349f2961-628d-43f6-8ddd-b603d4526f86;
  log .cache/help-editor-x11.log. The native runtime emitted
  “corrupted double-linked list” during teardown after EDITOR CHECK PASSED;
  this is not a clean-runtime claim. No XTest input injection, new integration,
  package installation or permission weakening was used. Retest normal native
  inline focus, focus-out and close/reopen during user acceptance.

Ready for the six manual follow-up exercises in docs/CUSTOMIZATION.md. In
particular, physically test saving the kit, importing to the real personal
library and restarting, inline text focus and named-property overrides. Actual
installed-app/XDG sandbox migration remains future packaging acceptance, not an
observed result. Existing default-library data was not touched by diagnostics.
Milestone 8 remains on hold. Planned checkpoint: focused commit and normal push
of these validated follow-ups, retaining all logs/captures under ignored .cache.

Observed checkpoint: commit a239a4f was created and `git push origin main`
succeeded normally (1572246..a239a4f). Subsequent status was clean and
HEAD...origin/main was 0/0. Recording this delivery result in a log-only follow-up;
user testing of the new features and native focus/teardown warnings is pending.

## 2026-11-21 — Feature 1: private notes and native presenter mode

User accepted the preceding design/library/text-style/Help/demo changes and
requested presenter mode before any next feature or packaging. Escape must end
the entire mode from either window, including media. Updated AGENTS/SPEC to
record that authorization; Milestone 8 remains on hold.

Implemented optional bounded plain slide notes in schema 5 (32 KiB each / 1 MiB
combined), validated atomic operation/history, native Apply/Cancel editing,
duplicate/save/reopen and legacy schemas 1–4 migration. Added Present/F5,
Shift+F5/current slide, setup with separate audience/private output choices,
external-output preference and one-screen windowed rehearsal. Native console
shows private scrollable notes, next-slide still preview and a monotonic
Start/Pause/Resume/Reset stopwatch, automatically started by first forward move.
The editor navigation controller is suspended during a session and restored on
return. Audience uses the existing frozen offline renderer, with session-only
keyboard/media handling; Esc, End and window close stop playback and restore
editor state. Monitor/layout changes end the session. No OS display settings,
permissions, packages, dependencies, cleanup tooling or export pipeline changed.
Help/demo, format/export/editor docs and docs/PRESENTER.md cover use and manual
acceptance. Notes are not encrypted and are intentionally absent from audience,
preview, thumbnails, copied objects and exported HTML/PDF.

Observed verification and corrections:
- `bash dev/cargo.sh test --locked` passed 90 Rust tests; final build via
  `bash dev/cargo.sh build --locked` succeeded without warnings, offline using
  localhost/lectern-dev:video. Logs .cache/presenter-tests.log and
  .cache/presenter-build.log. Eight presenter tests cover notes budgets/atomicity,
  history/disk/migration, exact byte equality of HTML/PDF render inputs with and
  without notes, clipboard exclusion, timer/bounds and monitor-pair policy,
  including editor-on-projector and high-resolution built-in displays.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs` passed
  all 10 tests using the existing host runtime (.cache/presenter-js.log). An
  initial restricted-runtime invocation reported only two file-level results;
  repeated outside that shim to observe all ten actual assertions.
- Native diagnostic command:
  `G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`.
  Prior repeated windowed runs passed native note Apply/Cancel, invalid input
  recovery, Undo/Redo, save/load, Rust audience navigation/timer, private DOM,
  preview index/posters, Escape from console/audience during muted MP4 playback,
  audience close, editing-state/history preservation and HTML/PDF creation.
  Latest pre-keyboard-isolation pass: .cache/presenter-check-0fb8ad36-fea8-45ae-8553-e8c7b92e1f4d.
  Final run additionally checks editor navigation suspension/restoration.
- Reviewed app-only presenter-console capture: notes literal script text stays
  plain native text, next slide fits its panel, controls/timer readable. Audience
  capture has slides only. Initial preview overdraw was fixed with native
  clipping/size requests and viewport refresh. An early navigation timing failure
  was investigated; mutation lifetime and single-owner key routing were tightened
  before repeated passes. Native inactive-window snapshots can emit Gtk allocation
  warnings; warmed-up captures were reviewed instead of claiming warning-free UI.
- Earlier compile errors (consuming dialog future, optional WebKit manager,
  GString body and ambiguous settings trait) were corrected before successful
  builds. A failed diagnostic initially hung on cleanup; allow_close now takes
  precedence in the close handler. That failed process ended 143; later passes
  exited zero. A WebKit child shutdown GIO name-release warning was also observed
  after one successful parent exit; no packages/settings were changed to hide it.
- Extracted PDF text and inspected three rendered pages from
  .cache/presenter-check-1df988d9-f2b7-4be3-87fa-2e416b62a5d7/notes-private.pdf.
  No private sentinel/second-slide notes in PDF text or exported HTML. PDF remains
  three 960×540 pt pages; diagrams, math, branding and still poster visible.
  The deliberately overlaid diagnostic video occupies part of slide one's math
  panel. Known Poppler Type 3 glyph-bounds warnings occurred; no visible glyph
  defect. Logs .cache/presenter-pdf-text.log and presenter-pdf-render.log.

Remaining acceptance: docs/PRESENTER.md lists eight exact exercises with expected
results/recovery. Actual two-physical-output placement, focus/clicker behavior,
scaling, starting editor on projector, hotplug/layout change, and user editing
regressions remain manual checks; synthetic monitor policy tests cannot establish
these. No physical display disconnection, sound/camera/mic or printer test was
performed. Stop for Feature 1 testing; no next feature or packaging started.
Unrelated untracked assets/icons/ appeared during work and is preserved, excluded
from this feature's commits.

Final observed results: final presenter diagnostic passed and exited zero,
including editor keyboard suspension/restoration; log .cache/presenter-final.log,
fixture .cache/presenter-check-1353a6e1-a8df-4c8b-a831-f3ba73d50430.
The existing Help/demo regression also passed and exited zero:
`G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HELP=1 LECTERN_VERIFY_HELP_REOPEN=1 ./target/debug/lectern`;
log .cache/presenter-help.log, fixture
.cache/help-check-f9308202-a085-4e38-ac30-28fa583c9718. Inactive-window GTK
allocation warnings were observed in both logs; neither parent failed.
`git diff --check` passed. Preparing focused commit and normal origin/main push.

## App icon selection — 2026-11-21

The user selected the speaker-facing oak podium with a centered microphone as
the current app icon and requested retaining the blue-papers alternative. The
editable SVGs are `assets/icons/candidates/podium-refined-microphone.svg` and
`assets/icons/candidates/podium-blue-papers.svg`. Other exploration candidates
were removed at the user's request. Both designs were rendered with
`rsvg-convert` and compared visually at 32, 64 and large preview sizes; no app
installation or packaging integration was performed. A symbolic icon and the
final application-ID-based installation name remain packaging work.

### Final icon refinement — 2026-11-21

The user selected `assets/icons/candidates/podium-contrasting-edge.svg` as the
current app icon, superseding the earlier microphone candidate: its darker
support contrasts with both the base and the lighter front edge of the speaking
platform. The selected SVG
remains a design asset pending packaging and symbolic-icon integration.
The user later requested the same support and edge treatment for the blue-papers
alternative, then removal of its earlier version. The retained alternative is
`assets/icons/candidates/podium-blue-papers-shaded.svg`.

## 2026-11-21 — Presenter access, About and README follow-ups

User approved presenter mode and requested bottom-bar notes access, a GUI Present
control/options, an honest succinct About dialog with GitHub link, and a simple
repository README before the next large feature. Prior presenter commit 9fae821
was normally pushed to origin/main (7ecdc14..9fae821). Existing unstaged icon
selection notes/SPEC section 34 and assets/icons/ were present at the start and
are preserved separately from this work.

Changes: bottom Presenter notes button opens the same bounded Apply/Cancel editor;
prominent suggested-action Present split button starts from first slide, dropdown
also offers current slide. Existing setup/shortcuts remain. Native About Lectern
shows purpose/version, 100% AI-generated application code/documentation with human
direction/testing and explicit third-party library distinction, and the exact
GitHub URL. It opens no network resource until the user follows the link. Added
short README with purpose/features, AI disclosure, development status and links
to guides; this new user request authorizes creating README despite the historical
initial-deletion preservation note. Updated Help/presenter docs and authorization.
Extended existing presenter native diagnostic to use the bottom button and both
header routes, verify current-slide setup/session, About disclosure/link and no
document mutation, while retaining prior privacy/timer/media/Escape checks.

Planned validation: offline `bash dev/cargo.sh test --locked` and
`bash dev/cargo.sh build --locked`, existing JS tests, extended windowed native
presenter diagnostic with muted media/app captures/generated exports. Success is
zero exits and PRESENTER CHECK PASSED; inspect captures for controls/About layout.
If failures occur, retain logs and fix without downloads or isolation changes.

Observed initial checks: 90 Rust tests and all 10 JS tests passed, offline build
succeeded without warnings. Logs .cache/followups-tests.log,
.cache/followups-js.log and .cache/followups-build.log. First native run failed
with 'Presenter dialog missing': emitting AdwSplitButton's notification signal
alone does not simulate activating its internal GtkButton action. Changed the
diagnostic to click that primary action button; no app action change required.
First capture also showed standard AdwAboutDialog hides comments under Details;
replaced it with a succinct native AlertDialog so purpose/disclosure/GitHub link
are visible on opening. Added animation settling before captures. Failed log was
.cache/followups-native.log (will retain separate repeat log for final results).

Final default-backend native repeat passed and exited zero with the actual
primary button and current-slide menu route; fixture
.cache/presenter-check-dae8dd7b-7d89-4643-b93e-b9fb440b6f29, log
.cache/followups-native-repeat.log. The known inactive-window Gtk allocation
warning recurred. Its About capture omitted the dialog despite native content
assertions passing, so it is not claimed as a visual pass. Repeated using the
already approved X11 backend to obtain the actual popup capture. Reviewed
.cache/screenshots/about-lectern.png: purpose, AI disclosure, version, repository
link and Close are immediately visible and legible. Reviewed bottom notes and
prominent Present/dropdown in presenter-editor-controls.png. No external browser
was opened. Final offline build succeeded without warnings after these changes.

X11 repeat command:
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`
passed with parent exit zero, no teardown failure observed. Log
.cache/followups-native-x11.log; fixture
.cache/presenter-check-8105b434-c63b-49b1-86a0-a285a3c81bcd. It also verified
properly allocated next-slide preview, timer, notes privacy, history/save/load,
muted video Escape cleanup and HTML/PDF generation. The repository link's URI
was checked against the configured origin without opening it. No software,
permissions, mounts, integrations or cleanup tool changes.

Manual acceptance: launch `./target/debug/lectern` after the successful offline
build. (1) Click bottom Presenter notes on two slides; try Apply/Cancel/Undo/Redo
and reopen after Save. (2) Click Present, then its dropdown From current slide on
a later selected slide; confirm starting position, then Escape returns to editor.
(3) Menu → About Lectern must show purpose/disclosure/version/GitHub link on the
first page and close without changing the deck. Following the link may require
GitHub access while private; no browser/link launch was performed automatically.
(4) Review root README as the short GitHub introduction. Expected: all four work;
report the item/log if not. Broader hardware-specific presenter checks remain in
docs/PRESENTER.md. Stop for testing before the next large feature; no packaging.

Final Rust rerun on the completed popup/diagnostic source also passed all 90 tests
and doc-tests, without compiler warnings. `git diff --check` passed. Preparing
focused commit and normal origin/main push with icon changes excluded.

## 2026-11-21 — Feature 2: self-contained interactive HTML figures

User accepted the small presenter/About/README changes and clarified that HTML
figures should use browser-side zoom/pan/tooltips (mpld3/Plotly), not Python-backed
callbacks/kernels/servers. Implementing a general linked HTML object with a linked
authored static companion, explicit isolated interaction, and frozen offline HTML
export. Update AGENTS/SPEC authorization; packaging remains gated. Existing icon
assets and their unstaged NOTES/SPEC refinements are preserved separately.

Explained files/scope before edits. Changes cover schema 6 typed HTML/companion
references, atomic pair relink, history/clipboard v2 for the pair, existing linked
source monitoring, proportional static editing, native Add Object chooser pair
and Interact window, shared static rendering, sandboxed HTML export/audience
interaction and static PDF/next-preview. Imported source is never executed during
link/reopen/thumbnail/PDF/export preparation. It never enters the privileged
editor DOM/bridge; presenter native bridge moved into an isolated script world.
The iframe has allow-scripts only, opaque origin, restrictive pre-source CSP and
no parent data access. Existing settings disable file/media-stream/clipboard/
WebRTC/WebGL/fullscreen permissions; an offline WebKit filter additionally blocks
HTTP/WebSocket/FTP. Static companion remains independently authored, preserving
vector SVG/PDF export. Missing/external dependencies are blocked, not fetched;
size/encoding validation does not prove all dynamic JS dependencies are embedded.

Test preparation: no plotting libraries existed in the host Python environment.
Prepared dev/fixtures/interactive-libraries.json, then requested approval because
AGENTS explicitly requires manual approval for dependency downloads. The user
approved the three exact bounded/versioned JS inputs and isolated execution.
Downloaded only into .cache/interactive-libraries (no installation):
- Plotly 4.1.1, cdn.plot.ly/plotly-4.1.1.min.js, 4,815,814 bytes,
  SHA-256 3b6e15d45dbb7fca5bd2094291e961ddc5472cd887009e6009a56dab668d721f.
- mpld3 0.5.12, mpld3.github.io/js/mpld3.v0.5.12.js, 64,176 bytes,
  SHA-256 7a5a6ab63301a98aa5aafc280e11be1a17b36875d532645f9dad5dfe65bbc96d.
- D3 5.16.0, cdn.jsdelivr.net/npm/d3@5.16.0/dist/d3.min.js, 248,314 bytes,
  SHA-256 5dbe924b3847df010f0b8572dd6ef42ea87d6370eeff72b13ea236247412a53c.
The manifest records hashes; dev/prepare-html-fixtures.py verifies cached inputs
and constructs test pages offline, without executing libraries or downloading.
Real JS runtime/spec compatibility fixtures, not a Python Matplotlib conversion
claim. These libraries are test inputs, not app/runtime dependencies. No tools,
packages, permissions, mounts or desktop integrations added; cleanup tools stay
unchanged. Added authored curve.html/SVG example requiring no third-party input.

Observed early results/fixes:
- Initial compile succeeded with unused-import warnings, subsequently removed.
- First Rust run found the clipboard rejection test still used version 2 as an
  unsupported version. Version 2 is now supported for two-link objects; changed
  rejection case to 99 and added pair-specific tests. Offline suite then passed
  95 Rust tests, including five new input/model/migration/clipboard/export tests.
  Logs .cache/interactive-tests.log / interactive-build.log.
- First native HTML diagnostic failed before source execution because WebKit's
  filter regex subset rejects disjunction ('|'). Split it into three simple rules.
  Log .cache/interactive-native.log. Its error dialog left that failed diagnostic
  alive; stopped only the process with LECTERN_VERIFY_HTML=1 (not ordinary app
  instances) and added visible-dialog cleanup on diagnostic failure. Repeat
  results will be recorded below. No filter/isolation requirement was relaxed.

Planned completion checks: final offline Rust tests/build, existing JS suite,
windowed X11 HTML diagnostic with approved Plotly/mpld3 inputs, presenter native
regression, app-only capture review and PDF still inspection. Commands/expected
results/manual exercises are in docs/INTERACTIVE_HTML.md. No physical output,
sound/camera/microphone or physical printer testing is involved. User-specific
exported figures and real input/two-screen behavior remain manual acceptance.

Observed completion checks:
- First successful native HTML run exited zero, including genuine Plotly/mpld3
  rendering and API zoom/hover checks, parent/bridge/storage/network/file/popup
  denial, history, relink failure atomicity, source replacement, save/reopen,
  HTML/PDF creation and audience/next-preview isolation. Fixture
  .cache/interactive-check-0f9c730d-b152-4b90-ba0b-06be483baac8;
  log .cache/interactive-native-repeat.log. Reviewed plotly.png, mpld3.png and
  interactive-editor.png app captures: plots draw, Plotly hover label visible,
  static companion and Interact button present, no editor markup in the figure.
- Extended compatibility checks also passed both libraries in frozen exports,
  navigation cleanup and exported-file reopen. Fixture
  .cache/interactive-check-c4f35533-5bbc-4ff9-a603-7959be7e2557;
  log .cache/interactive-native-final.log.
- Review caught a JavaScript exponent syntax error in the authored curve example,
  which source-only Rust validation correctly does not execute. Fixed it and
  added actual sample zoom/pan/hover/reset plus static-companion watcher tests to
  native diagnostics, and two JS parser checks (no execution of downloaded JS).
- Final `bash dev/cargo.sh test --locked` passed 95 Rust tests, no warnings;
  `bash dev/cargo.sh build --locked` succeeded warning-free/offline. Final JS:
  `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs dev/tests/interactive.test.cjs`
  passed all 12. Logs .cache/interactive-tests.log, interactive-build.log and
  interactive-js.log. `git diff --check` passed.
- Final full HTML command:
  `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_HTML=1 LECTERN_VERIFY_HTML_LIBRARIES=1 ./target/debug/lectern`
  passed with exit zero. Log .cache/interactive-native-complete.log; fixture
  .cache/interactive-check-c500e386-066d-4e26-89d7-6436fe33829d. It includes the
  corrected sample's synthetic wheel/pointer/hover/reset controls, independent
  companion source watcher refresh without geometry edits, both real libraries
  in native and frozen export viewers, file-based portable HTML, PDF creation,
  security fixture and whole-session native Escape during HTML interaction.
- Existing presenter regression:
  `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`
  passed, parent exit zero (.cache/interactive-presenter-regression.log), fixture
  .cache/presenter-check-16a95cea-ee37-4523-b938-667200ea2ae7. Covers notes editor,
  bottom notes/Present choices/About, first/current, isolated-world audience
  keyboard navigation, stopwatch, muted video playback/Escape and exports.
- Inspected generated interactive.pdf with existing pdfinfo/pdftoppm, reviewed
  .cache/interactive-pdf-review.png: three 960×540 pt pages, no PDF JavaScript,
  authored SVG companion renders clearly, no live HTML or interaction controls.
  Fixture deliberately overlays the added object on existing sample objects;
  this is not an app positioning defect. Render log .cache/interactive-pdf-render.log.

Manual acceptance remains the six exercises in docs/INTERACTIVE_HTML.md: actual
native file chooser cancellation, your exported plots/versions and interactions,
source missing/restore/relink, save/reopen/Save As/rename, real mouse/keyboard and
physical dual-display privacy/focus, portable HTML in your browser and static PDF
appearance. API/synthetic input checks do not establish every plot/library/browser
or physical-device behavior. Native WebGL/3D/network/server-dependent plots and
plot toolbar file downloads are deliberately outside current support. No Python
or new app dependencies, installs, packaging or broader integration were added.

Existing editor regression also passed with parent exit zero and no teardown
failure observed:
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`.
It exercised the already approved test clipboard replacement, Arrange, native
Add, fractional/deferred properties, steppers, Shift gestures at bounds, scaled
drag/resize, selection, direct text/literal HTML/stale messages, history and fresh
reopen. Log .cache/interactive-editor-regression.log; fixture
.cache/milestone3-check-380923c4-90ce-439f-803f-bfd1743d78a7.
Prior UI checkpoint e35ac3e was normally pushed (9fae821..e35ac3e); this feature
will receive its own focused commit/push. Pre-existing icon work remains excluded.

Delivery observed: feature commit 0ddbe4d was created and `git push origin main`
succeeded normally (e35ac3e..0ddbe4d). HEAD...origin/main was 0/0. The only
remaining working-tree changes were pre-existing icon assets and their NOTES/
SPEC decisions. Recording this result in a log-only checkpoint. Interactive HTML
is ready for user acceptance; passing diagnostics are not packaging approval.


## 2026-11-21 — Flatpak tools preparation only (parallel chat)

User requested readiness for later Flatpak packaging while another chat finishes
features; explicitly no packaging yet. Read AGENTS.md, SPEC.md and relevant
NOTES history. Existing active source/icon/SPEC/NOTES changes were preserved.
Added only docs/FLATPAK_PREPARATION.md, dev/check-flatpak-tools.sh and this log.
No manifest, source edits, app build/install/launch, desktop integration or
release action. Milestone 8 remains gated on final feature acceptance.

Observed read-only commands: /etc/os-release, command -v, dpkg-query,
flatpak --version, flatpak remotes --show-details, flatpak list,
flatpak info --show-metadata org.gnome.Platform//51, apt-cache policy
flatpak-builder, apt-get --simulate --no-install-recommends install
flatpak-builder, df -h. Ubuntu 26.04.1 x86_64; Flatpak 1.16.6 and GNOME
Platform 50/51 pre-existing. AppStream/desktop validation and portal backends
pre-existing. Builder/SDK/Rust extension missing. APT simulation: seven new
packages, no upgrades/removals (exact names in preparation guide). Approximately
118 GiB free. Cleanup removal list unchanged until actual verified provenance.

Initial flatpak remote-info queries failed DNS inside the command sandbox.
Narrow require_escalated flatpak remote-info queries then succeeded for GNOME
SDK 51 (876.3 MB / 2.5 GB installed) and Rust extension 26.08 (557.1 MB /
2.0 GB installed, Rust 1.98.0). No software installed. GNOME Platform metadata
confirms Freedesktop 26.08 extensions; candidate versions, not a build pass.
Consulted official Flatpak build/Cargo tooling documentation (links in guide).

Executed bash -n dev/check-flatpak-tools.sh: passed. Local inventory reported
Builder, SDK and Rust extension missing, as expected, exit 1 (verified separately
below); no downloads/builds/launches. git diff --check for new files passed.
Requested manual approval for exact tool installations via the chat question;
permission is pending. Guide contains proposed commands, expected results,
recovery, cleanup provenance requirements and future sandbox/portal acceptance.
No SDK-library/codec compatibility or installed-app behavior claimed.


### Flatpak tools approval and attempted installation — 2026-11-21

The user replied “I approve” to the exact Builder/GNOME SDK/Rust installation
request. Reran APT simulation: same seven new packages, zero upgrades/removals;
dpkg-query confirmed all seven absent before the attempt. Executed approved
`sudo -n apt-get install --no-install-recommends flatpak-builder` with narrow
command escalation: exit 1, sudo refused because this process has NoNewPrivs.
No APT installation occurred. No settings or privilege restrictions changed.

Executed `flatpak install --system --noninteractive flathub org.gnome.Sdk//51
org.freedesktop.Sdk.Extension.rust-stable//26.08` with narrow escalation. It
attempted Rust first, then exited 1: fusermount3 mount/unmount of revokefs-fuse
staging under /var/tmp was denied. Neither requested ref was installed; cache
downloads may remain. No deletion/repair or privilege workaround attempted.
This is a process-environment restriction, not an automatic approval rejection.

Updated docs/FLATPAK_PREPARATION.md with approval, exact observed failures and
the two installation commands to run in a normal terminal, followed by the
read-only checker. Cleanup removal list unchanged: no host package was installed.
SDK probes cannot run until installation completes. No app packaging, app build,
app launch, desktop testing or publication performed; other chat edits preserved.


## 2026-11-21 — Flatpak tool installation verified; packaging still on hold

User reported running the approved commands and requested readiness verification,
explicitly no packaging. User also asked what remains after feature completion.
`bash dev/check-flatpak-tools.sh` now exits 0: Flatpak 1.16.6, Builder 1.4.8,
AppStream/desktop validation tools, Platform/SDK 51 and Rust extension 26.08.
SDK commit 7e690e58a3e96e81e1344139ef8906cee3cc28e56578a895e7bae91e37098020;
Rust commit 14774cebefeaa23a41f088a9f8ad61e98c1a32f605a3aee655744d59fe414ebc.

APT history transaction 2026-11-21 22:12:01–22:12:03 (APT-recorded timestamps)
confirms seven NEW packages from the recorded absent baseline, exact command
apt-get install --no-install-recommends flatpak-builder. Flatpak history confirms
Rust, SDK Locale and SDK deployments. Updated cleanup's tracked package list from
23 to 30 with provenance, preserving pre-existing Flatpak/portal/runtime tools;
added focused mocked coverage. No cleanup removal executed.

Headless probe command used flatpak run --sandbox --unshare=network --unshare=ipc
--nodevice=all --nofilesystem=host --nofilesystem=home --no-session-bus
--no-a11y-bus --no-documents-portal --env=FLATPAK_ENABLE_SDK_EXT=rust-stable
--command=sh org.gnome.Sdk//51, sourcing the installed Rust enable.sh and querying
versions/pkg-config only. Initial restricted execution failed namespace creation;
same headless check with narrow command escalation succeeded. Rust/Cargo 1.98.0,
GCC 16.2.0, GTK 4.24.1, Adwaita 1.10.0, WebKitGTK 2.54.3, librsvg 2.63.2,
GStreamer core/app/pbutils/video 1.28.6. make/pkg-config/python3 and resource
compiler present. First library probe exited 1 at missing poppler-glib; separate
remaining-library probe passed exit 0.

Known future packaging requirement: SDK AND runtime lack libpoppler-glib.so.8;
read-only deployed-file inspection confirms absence. Lectern needs it for PDF
figures/export, so future manifest must bundle a source-built Poppler GLib module
and required dependencies. No new source downloads or builds performed. Other
required Cairo/librsvg/WebKit/GStreamer SONAMEs and playback/app/libav/VPx/MP4
plugin files were found in both deployments; no playback behavior claim.

Updated docs/FLATPAK_PREPARATION.md with verified versions, provenance and missing
app dependency. Remaining after final feature acceptance: stable app ID/license,
desktop/AppStream/icon metadata, manifest and locked vendor inputs, Poppler
bundling, offline SDK build, narrowly authorized installed portal/watch/restart/
media/export/presenter tests, then private distribution after user acceptance.
No Lectern build, app Flatpak creation/install/launch, downloads, system settings,
permissions, display access or other chat source changes in this verification.

Final tool-preparation validation: bash syntax checks passed; all 18 mocked
cleanup safety tests passed in 18.125 s. Real cleanup --dry-run exited zero and
previewed exactly the 30 recorded development packages, no additions/collateral
removals and no actual removal. git diff --check passed. Preparing a focused
checkpoint of the four preparation/cleanup files only; shared NOTES and other
chat feature edits remain in the working tree.

Preparation checkpoint c52ce6d committed the four scoped tooling/docs files and
normal git push origin main succeeded (a5cc5a5..c52ce6d), HEAD/origin 0/0. Initial
Git write attempts hit the protected read-only metadata mount; existing narrow
Git exceptions succeeded. Other chat source/docs/icon changes were preserved
unstaged. Shared NOTES entries remain for its later coordinated checkpoint.


## 2026-11-21 — Packaging recipe and offline inputs authorized, no app build/tests

User authorized everything except app builds/tests while final features continue.
Explicit decisions: io.github.sawyer_greaves.Lectern, GPL-3.0-or-later original
application code/docs/art, CC0-1.0 descriptive metadata. Approved downloading
only Poppler 26.11.0 and poppler-data 0.4.12 official source archives for cache/
inspection, not execution/build. Existing installation/integration limits remain.

Explained new packaging/flatpak files and guide/log changes before edits. Added
LICENSE (existing system GPL-3 text), LICENSING.md and Cargo.toml license metadata;
no Cargo.lock/dependency change. Added desktop/AppStream files, symbolic icon,
manifest with narrow proposed permissions and source hashes, source-preparation
script and detailed no-build handoff. Permanent ID is substituted only in copied
source; live src/main.rs and other chat feature/icon bytes remain untouched.

Downloaded in the existing rootless Podman image, host user mapping, no caps,
NoNewPrivs, only repository + read-only .git binds, slirp4netns without host
loopback. No desktop/home/socket mounts or installs. Exact approved HTTPS inputs:
- poppler-26.11.0.tar.xz: 2059960 bytes, SHA-256
  41c32680160addf5a8dd7a830e4869c01e9f6bee1abb91e44fabd1ba9d7828fb.
- poppler-data-0.4.12.tar.gz: 4504754 bytes, SHA-256
  c835b640a40ce357e1b83666aabd95edffa24ddddd49b8daff63adb851cdab74.
Only tar members were read, not executed/extracted as programs. Poppler's actual
CMake confirms GLib SOVERSION 8 and options used by recipe. SDK installed .pc
files cover selected font/image/Cairo dependencies; no configure/compile claim.
Upstream HTTPS/hash provenance, not detached-signature verification. Sources:
https://poppler.freedesktop.org/ and official Flatpak conventions/build docs.

Initial metadata-only checks: desktop-file-validate passed; appstreamcli validate
--no-net passed (initial developer-info advisory addressed); Python ast and JSON
parsed; flatpak-builder --show-manifest parsed recipe without building. Manifest
contains no network/host/home/broad D-Bus grants. Wayland/X11 fallback/IPC/DRI/
PulseAudio are proposed finish permissions, not installed overrides. App source
PDF/HTML/media privacy and sandboxing unchanged. All app builds/tests/install/
launch, Poppler compilation and distributable creation remain unexecuted.

## 2026-11-21 — Final v1 position/inspector/chrome polish

User approved interactive HTML and requested the final pre-packaging polish:
variable position reference with X/Y labels, obvious notes button, matching
central title/stage background in light/dark, basic-feature suggestions, simple
LaTeX label, concise linked-object status, and selected podium icon. They then
specified a graphical nine-point rectangle instead of dropdown, centered above
X/Y in the inspection panel. No clarification is needed; no packaging authorized.

Explained scope/files before edits. Added pure Rust nine-point conversions while
retaining top-left saved geometry and existing center wrappers. Inspector-only
reference state updates X/Y without history/model writes, retains selection
across document switches, and commits pending values using the old reference;
invalid drafts block switching. Width/Height keep independent top-left behavior.
Added a centered rectangle with named/keyboard-focusable points, normal bottom
notes button, shared view background token for central header/canvas, LaTeX label,
and collapsed Source details with Linked/Loading/Source unavailable states for
figures/video/HTML. Paths and detailed errors remain selectable in the popover;
no new file-manager integration. Selected SVG is used as a bundled About picture.
No project schema, content renderer, export format or imported-script permissions
changed. Updated user guides and authorization; suggestions remain suggestions.

The pre-existing icon assets and icon decision notes/SPEC were present at start.
The user now explicitly selected podium-contrasting-edge.svg, so preserve/commit
these existing design assets and their decision record (including the retained
blue-papers-shaded alternative), without editing SVG bytes. Recorded hashes:
- podium-contrasting-edge.svg:
  54494f006dc86e8c1382bdd323cfc399a8e54795540429f10a45db613fed7b48.
- podium-blue-papers-shaded.svg:
  192f93c3e305fed9fcb2ba7acd394eccbf2958b853b05d51b35255f55ef2c436.
No desktop icon installation or integration is done in this work.

Initial offline Rust tests/build passed. First native polish run caught an exact
undo discrepancy after rejecting an out-of-bounds draft and switching reference;
not accepted as passing. Log .cache/final-polish-native.log. Added diagnostic
expected/actual element output for investigation; repeat results below. Keep all
accepted focus/scroll/typing/stepper behavior and concise bounds error. Planned
checks are offline tests/build, native app-only light/dark pixel/capture review,
editor regression and presenter checks; no installation/download/new integrations.

Investigation: the repeat (.cache/final-polish-native-repeat.log) showed the
apparent undo failure followed a failed correction, not a spurious reference
history step. Updating every GtkSpinButton parsed an untouched Y field's rounded
text after an invalid X draft, introducing a tiny out-of-bounds Y value on the
next attempt. Inspector now parses only explicitly changed rectangle fields;
untouched numeric precision survives failed attempts. Added a native assertion
for valid correction before testing undo. The selector is horizontally centered
as requested; footer font sizing now applies to labels only so the notes button
uses the same normal native font/style as other buttons.

Native repeat passed the reference/precision/history/source and color checks:
.cache/final-polish-native-complete.log, fixture
.cache/final-polish-1fef0c34-3955-40dc-a819-388bd05c17a3. Exact sampled RGB:
light [255,255,255], dark [29,29,32]. Reviewed captures: nine points lie on the
rectangle's corners/midpoints/center and the rectangle is centered in the panel.
Notes is a normal distinct native button. Found the About Picture expanded too
large, so replaced it with a fixed-size native Image; source popup capture now
scrolls its button into view, and stage captures warm a WebKit frame after theme
changes. Added selectable-label clipboard routing so Ctrl+C in Source details
copies text instead of the selected object; approved diagnostic checks path copy.
The final visual repeat passed (.cache/final-polish-native-final.log), fixture
.cache/final-polish-50f17ff1-d209-42f8-a5c1-21b0ae2bd96b.

User then requested Math macros and Sections in Create, and Slide section in Edit.
Moved those existing widgets without changing behavior or selection requirements;
added a native grouping assertion and updated the guide. Rebuild/captures follow.

The user additionally requested moving bounds feedback next to position fields.
Added a bounds-only inline label immediately above X/Y; the existing validation
label still handles other errors near appearance fields. Both use the same
validated error text and pending-value behavior. Native checks assert placement
and capture the visible warning. A temporary GString borrow in the binding failed
compilation with E0716, corrected by retaining the returned message for the call.
The final compile/tests below passed. No failed build is claimed as successful.

Final observed checks (stable binary, no concurrent rebuild):
- `bash dev/cargo.sh test --locked`: 96 Rust tests passed, no warnings, including
  all nine reference conversions, precise no-ops, combined position/size changes,
  edge placement, atomic bounds rejection and existing persistence/history tests.
  `bash dev/cargo.sh build --locked`: passed warning-free/offline using the
  existing localhost/lectern-dev:video image. Logs .cache/final-polish-tests.log
  and final-polish-build.log.
- `node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs dev/tests/interactive.test.cjs`:
  all 12 passed (.cache/final-polish-js.log).
- `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_FINAL_POLISH=1 ./target/debug/lectern`:
  passed, parent exit zero. Log .cache/final-polish-bounds.log; fixture
  .cache/final-polish-18bca7e1-2ff4-4e14-8693-18b379f95341. Covers grouping,
  nine reference choices without model/history edits, corner bounds, invalid
  draft blocking, correction/exact Undo/Redo, document-switch retention, source
  details/error/restore and approved test clipboard path-copy, theme pixel match,
  selected icon and directly captured source popover (separate native surface).
- Exact sampled central header/surround RGB: light [255,255,255], dark [29,29,32].
  Reviewed final-polish-light/dark.png (figure visible after warming the frame),
  polish-about-icon.png (80px icon), polish-source-popover.png (full selectable
  path/status), and polish-bounds-warning.png (concise red error directly above
  X/Y). All captures are app-only under .cache/screenshots.
- Earlier editor check (.cache/final-polish-editor.log) stalled at prepared=false
  during thumbnail preparation. The repeat (.cache/final-polish-editor-repeat.log)
  passed clipboard/Arrange/properties/gestures/add-slide but failed with OS error
  2 during later checks. Rebuilds were occurring while those diagnostics ran;
  replacing a running binary can invalidate its current_exe fresh-reopen path.
  Those are failures, not accepted clean runs. Repeated sequentially after all
  rebuilds completed to avoid that confounder; no production preview code changed.
- `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_EDITOR_ONLY=1 ./target/debug/lectern`:
  passed in the final sequential run, parent exit zero, including clipboard,
  typed/step properties, gestures, Arrange, direct text/task editing, add-slide,
  cross-slide history, thumbnail refresh and fresh-process reopen. Log
  .cache/final-polish-editor-clean.log; fixture
  .cache/milestone3-check-cf871724-218b-4b50-ae41-455d8ba41166.
- `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`:
  passed, parent exit zero (.cache/final-polish-presenter.log); fixture
  .cache/presenter-check-3ffb65dd-b505-4284-acf5-e83dc4ad2e55. Covers bottom notes,
  Present routes, notes privacy/history, timer, next preview, muted video Escape,
  audience close and HTML/PDF generation. No physical printer/audio/camera/mic.

Basic-feature review: Left/Center/Right alignment already exists for Text and
Equation. Suggested small optional follow-ups are Ctrl+D duplicate object and
align-selected-object-to-slide edge/center buttons (move the entire object,
not its text). The user asked what those mean; explained in chat. These remain
suggestions, not implementations/authorization. Numeric reference positioning
already permits exact edge/center placement.

Manual acceptance: five final exercises in docs/VISUAL_EDITOR.md cover real
mouse/keyboard reference and pending-field behavior, notes/LaTeX/grouping,
light/dark active/backdrop colors, all linked-source types/details/relink and the
chosen icon. Confirm bounds messages are visible while editing X/Y. Automated
checks do not establish all physical input/display behavior. Stop for user testing
before packaging; the parallel tools-preparation work is preserved in its own
checkpoint c52ce6d and was not performed by this polish task. No installs,
downloads, app packaging, desktop icon installation or cleanup removal here.


### Final polish delivery — 2026-11-21

Observed: commit c2c1369 was created and normal `git push origin main` succeeded
(c52ce6d..c2c1369). HEAD...origin/main was 0/0. Remaining working-tree changes
belong to the concurrent licensing/packaging preparation task and are preserved
unstaged by this task. Recording delivery in a log-only checkpoint; final polish
awaits user testing/approval. No optional suggested feature was implemented.


## 2026-11-21 — Packaging preparation completion (no application build/tests)

Offline preparation succeeded with 77 cached Rust crates using existing
`bash dev/cargo.sh vendor --locked --versioned-dirs ...` (wrapper enforces
--offline/network=none). No crate build scripts/app tests executed. First source
snapshot 88a6488bc007 was superseded after license/provenance improvements;
intermediate 63098759aaf3 also retained. Latest complete inputs:
.cache/flatpak/prepared-baba064e269c. All archives and manifest source paths are
local; source snapshot changes ID only in its own src/main.rs. Main working
source stays org.example.Lectern.Devel. Feature chat's final polish changes were
committed concurrently; preparation snapshots explicitly include current bytes,
Git base, file checksums and SDK/runtime/Rust commits. Refresh after any further
feature/lockfile changes. No app binary/distributable was produced.

All 77 crates supply SPDX metadata. Four cached MIT crate packages lacked notice
files: webkit6 0.6.1, webkit6-sys/javascriptcore6/javascriptcore6-sys 0.6.0.
Retrieved license DOCUMENTS ONLY from exact GNOME upstream commits recorded in
.cargo_vcs_info.json: 16c6035a19f747322b1814b02ca482e12e23f5fd and
33ddd822d2665546ee9d69ae006b5ad7541ef8a1. Both documents are identical MIT
notice text, Copyright (c) 2023 World / Rust. Added unchanged text plus URL/commit/
hash mappings under packaging/flatpak/upstream-notices*. Preparation includes
them in the aggregate notices and stops if new notice gaps appear. No additional
software/dependency code was downloaded, installed or executed.

Executed metadata/input checks, not app tests:
- desktop-file-validate: exit 0. appstreamcli validate --no-net: exit 0,
  no errors/warnings; nonfatal pedantic count 1.
- Python ast/JSON syntax checks: passed. flatpak-builder --show-manifest on
  generated local manifest: exit 0, no build invocation.
- prepare.py --check .cache/flatpak/prepared-baba064e269c: exit 0; full generated
  file hashes, current source and environment commits match.
- All local manifest paths exist; 77/77 crates have notice text or exact-commit
  supplemental notices. ID substitution confined to source copy.
- rsvg-convert rendered new symbolic SVG; reviewed standalone icon capture,
  podium silhouette visible. Selected color/alternative SVG hashes match prior
  recorded bytes. No app appearance test or desktop installation.
- SDK tool-only offline/headless queries: CMake 4.4.4; pkg-config versions for
  Freetype/fontconfig/Cairo/GLib/LCMS/OpenJPEG/Brotli/HarfBuzz found. These are
  recipe dependency inventory, not Poppler configure/compile success.
- git diff --check passed.

Prepared source-cache helper restores only the same two approved size/hash-locked
PDF archives. It was syntax-inspected; archives already cached, no extra fetch
required. Packaging README includes exact preparation, recovery and deferred
build/acceptance/bundle commands, all latter commands explicitly unexecuted.
No remaining user decision needed for preparation. Next gate is final feature
acceptance and explicit app build/testing authorization; actual sandbox portal,
media, PDF and presenter behavior remains unproven.

## 2026-11-21 — Bundled designs and authorized private packaging

The user accepted final polish, supplied five JSON designs, and requested starting
packaging according to `packaging/flatpak/README.md`. Milestone 8 build work is now
authorized. New downloads, software installation and desktop integration still
require concrete manual approval; no public release/Flathub publishing.

Added `assets/designs/` copies: Adwaita Light/Dark, Adwaita Clean Layout, and
University Red Light/Dark (renamed Utah Crimson IDs/names/descriptions). A Python
structural comparison confirmed all supplied color, text-style and geometry
values unchanged. Downloads originals untouched. The native selector merges
bundled entries behind project/personal definitions; no new reserved IDs reject
existing projects. Apply embeds selected definitions using normal validated
operations/library persistence, preserving defaults and portable rendering.

Executed `bash dev/cargo.sh test --locked` in the approved offline rootless image:
97 tests passed after correcting two new fixture assumptions (use installed
DejaVu Sans for export; distinct deck identity for cross-project clipboard).
`node --test dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
dev/tests/interactive.test.cjs`: 12 passed. `bash dev/cargo.sh build --locked`:
warning-free success. Logs `.cache/bundled-design-{tests,build,js}.log`.

Native `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1
LECTERN_VERIFY_CUSTOMIZATION=1 ./target/debug/lectern` first exercised all five
new options/history successfully, then the added diagnostic attempted a second
save to an occupied output directory; normal overwrite protection rejected it.
Corrected the diagnostic to use a fresh subdirectory and rebuilt; repeat pending
in `.cache/bundled-design-native-2.log`. No overwrite protection change.

`bash dev/check-flatpak-tools.sh`: all tools present. Runtime/SDK/Rust extension
commits exactly match preparation: runtime 2ec125d2f3248842418f8f25d95d9eb25409c9a932461fcb33bd18a331112663,
SDK 7e690e58a3e96e81e1344139ef8906cee3cc28e56578a895e7bae91e37098020,
Rust 14774cebefeaa23a41f088a9f8ad61e98c1a32f605a3aee655744d59fe414ebc.
Offline `python3 packaging/flatpak/prepare.py` and `--check` succeeded for
`.cache/flatpak/prepared-a55901cc1ebd` (77 cached crates and approved archives).
Earlier intermediate snapshot bef514920d03 retained, superseded by diagnostic fix.

Initial offline `flatpak-builder --sandbox --disable-download
--default-branch=stable --state-dir=.cache/flatpak/builder-state
--repo=.cache/flatpak/repo .cache/flatpak/build-a55901cc1ebd
.cache/flatpak/prepared-a55901cc1ebd/io.github.sawyer_greaves.Lectern.json`
failed before module compilation: `fusermount3: mount failed: Operation not
permitted` / failure spawning rofiles-fuse. Local `--help` confirms
`--disable-rofiles-fuse` skips this cache optimization. Retried in a NEW
`build-a55901cc1ebd-copy` with `--disable-rofiles-fuse --jobs=2`, retaining
`--sandbox --disable-download` and identical app permissions. This uses copies
rather than FUSE, does not disable WebKit/app sandboxing. Build pending; both
logs retained under `.cache/flatpak/`. No tool installation or downloads.

Native repeat 2 timed out waiting for editor readiness; no pass claimed. Added
per-choice progress and detailed readiness timeout output, rebuilt offline, and
repeat 3 passed (`.cache/bundled-design-native-3.log`, exit 0): importer, all five
bundled choices, exact history/geometry preservation, saved project reload,
HTML/PDF exports and screenshot. Output:
`.cache/importer-result-dbad1dd6-a94f-4964-8625-e669c0636cdf/`.
Reviewed `bundled-stage.png`: dark page, contrasting text, shared header,
roadmap/footer visible. `pdfinfo bundled.pdf`: 4 pages, 960×540 pt, unencrypted,
no JavaScript. This is observed development-app verification, not installed
Flatpak acceptance. New native diagnostics do not change normal app behavior.
Rendered PDF page 4 with `pdftoppm -f 4 -singlefile -scale-to 1000 -png` and
reviewed `bundled-pdf-page4.png`: branding, text, roadmap/footer match the stage,
without editor selection/rulers. Poppler emitted the known Type 3 glyph
bounding-box warning; no visible defect observed in this reviewed page.

## 2026-11-21 — Thumbnail header refinement during packaging

The user requested removing the Slides heading and centering the existing
reorder buttons, explicitly saying completed checks need not be rerun. Updated
`src/workspace.rs` (removed the now-unused heading helper; center-aligned the
compact header) and the existing native diagnostic expectation in
`src/verification.rs`. No new controls/behavior. `git diff --check` passed;
completed Rust/JS/native regressions are not being repeated for this small change.

The first Flatpak attempt compiled all 162 Poppler targets, then failed during
host-side debug symbol extraction: missing `eu-strip`; `eu-elfcompress` also
absent. No installation attempted. Local `flatpak-manifest(5)` documents
`build-options.strip: true` for stripping ELF files instead of generating a
separate debug extension. A tiny locally authored SDK C fixture with that option
built successfully (`.cache/flatpak/strip-probe.log`, exit 0), using existing
GNU strip. Updated the private recipe/guide to use this supported option; no
runtime permission changes or new tools. Original failed build preserved.
Prepared snapshot 6fd722837113 predates this small UI/recipe change and is retained
as historical input, not the final candidate.
Before retrying, bounded Rust compilation explicitly with
`CARGO_BUILD_JOBS=2` in the recipe (builder's `--jobs` is not Cargo's own setting).
This matches the established development-container Cargo concurrency; no new
resource access. The completed thumbnail/design checks are not repeated.

`bash dev/cargo.sh build --locked` compiled the thumbnail refinement successfully,
warning-free (`.cache/thumbnail-header-build.log`); no completed regression suites
rerun, per user request. Native development executable remains available.
Commits b5160b4 (bundled designs), 8d9113f (thumbnail controls), 1bed3ca (strip
mode) pushed normally. Final concurrency commit c509a6b prepared offline as
`.cache/flatpak/prepared-33a896e221a3`; `prepare.py --check` passed. Intermediate
97d455be0fd8 retained, superseded before build by bounded Cargo jobs.

Current build command:
`flatpak-builder --sandbox --disable-rofiles-fuse --disable-download --jobs=2
--default-branch=stable --state-dir=.cache/flatpak/builder-state
--repo=.cache/flatpak/repo .cache/flatpak/build-33a896e221a3
.cache/flatpak/prepared-33a896e221a3/io.github.sawyer_greaves.Lectern.json`
(log `.cache/flatpak/build-33a896e221a3.log`). Exact snapshot includes the latest
thumbnail refinement, diagnostic updates, stripping option and bounded Rust jobs.

Read-only `flatpak list --app`: no Lectern installation present. Local install
help confirms `--user --no-deps --no-related` for a user-scoped local candidate
without runtime/related-ref fetching. No install attempted. Concrete installation
and desktop integration approval remains required by AGENTS.md and the Flatpak
guide. Installed portal/persistent-link/restart/export/media/presenter acceptance
remains outstanding; development diagnostics are not a substitute.

## 2026-11-22 — Flatpak final-link adjustment

Build 33a896e221a3 compiled/stripped Poppler and compiled Rust dependencies, then
failed at final Lectern link: `unable to find library -l:libpoppler-glib.so.8`.
The library exists under the app's `/app/lib`; Rust direct FFI linking did not
search that prefix automatically. Added module-scoped
`RUSTFLAGS="-L native=/app/lib"` for Lectern only. No dependency/version changes,
new downloads, host installation or runtime permission changes. Poppler's cached
module can be reused. Original failure/log retained. No app runtime checks
claimed. New recipe documentation records the linker path explicitly.
Retry inputs `.cache/flatpak/prepared-6ec044f905cd` passed `prepare.py --check`;
retry uses new directory `build-6ec044f905cd` with the same offline/sandbox flags.
Contrary to the expected cache reuse above, builder logs show Poppler modules
recompiled on this retry; no cache-hit claim. `ls -l` independently confirmed
`libpoppler-glib.so.8 -> libpoppler-glib.so.8.31.0` in prior build's `files/lib`.

## 2026-11-22 — Private Flatpak candidate built; installation approval pending

`flatpak-builder --sandbox --disable-rofiles-fuse --disable-download --jobs=2
--default-branch=stable --state-dir=.cache/flatpak/builder-state
--repo=.cache/flatpak/repo .cache/flatpak/build-6ec044f905cd
.cache/flatpak/prepared-6ec044f905cd/io.github.sawyer_greaves.Lectern.json`
completed successfully (exit 0). Exact prepared source was based on ee5435a;
includes all bundled designs and centered thumbnail controls. Output commit:
`2edeced5ec70ab3474edc602213fdf82ea45ea352bb7da4256d90f5b41c912bf`.
Local repo `.cache/flatpak/repo`; log `.cache/flatpak/build-6ec044f905cd.log`.
Builder reported 26,165,529 content bytes written (26.2 MB). This is a private
0.1.0 test candidate, not a published/accepted v1.0 release or single-file bundle.

Post-build observed checks:
- `python3 packaging/flatpak/prepare.py --check .cache/flatpak/prepared-6ec044f905cd`
  passed, including source/checksums and unchanged runtime/SDK/Rust commits.
- `desktop-file-validate` on the installed desktop file passed.
- `appstreamcli validate --no-net` on installed metadata passed (pedantic: 1).
- `readelf -d` confirms direct runtime dependencies include libpoppler-glib.so.8,
  libwebkitgtk-6.0.so.4 and libadwaita-1.so.0. Bundled Poppler libraries exist.
- Packaged colored icon SHA-256 exactly matches selected source SVG:
  54494f006dc86e8c1382bdd323cfc399a8e54795540429f10a45db613fed7b48.
- Reviewed generated metadata: runtime GNOME 51 x86_64, stable app ID,
  shared IPC; Wayland/X11 fallback/PulseAudio sockets; DRI; no network or home/
  host filesystem permission, no unrestricted session/system bus policy.
  Flatpak represents fallback-X11 with both x11 and fallback-x11 metadata bits.
- No additional downloads, software installations, desktop integration or
  installed-app execution occurred. First-build failures (FUSE optimization,
  missing host debug-symbol utilities, explicit Rust /app/lib search path) were
  resolved through documented recipe options, without weakening isolation.

The user was asked for concrete user-account installation and muted app-only
Flatpak diagnostics approval, including launcher/icon registration and exact
permission scope. PulseAudio capture capability was disclosed; no sound-output,
physical printer, camera/microphone testing or display reconfiguration is
proposed. Approval is pending. Existing native development app remains available
under its different development ID. Do not substitute development passes for
installed acceptance. No single-file bundle/public distribution yet.

Proposed installation command — NOT EXECUTED, requires pending approval:
`flatpak install --user --no-deps --no-related
/home/sawyer-greaves/repos/Lectern/.cache/flatpak/repo
io.github.sawyer_greaves.Lectern//stable`
Expected: local candidate deployed for this user; existing GNOME runtime reused;
no runtime/related dependency fetching. If install hits the previously observed
host/agent FUSE or NoNewPrivs restriction, retain logs and use the normal user
terminal with this exact command; do not bypass isolation or broaden permissions.

Remaining installed-app/manual acceptance (after installation approval):
1. Launch `flatpak run io.github.sawyer_greaves.Lectern`; confirm selected icon,
   correct app identity, light/dark appearance and centered reorder buttons with
   no Slides heading. Keep the development app available.
2. Create a disposable project through the folder portal in a chosen test parent;
   save, quit completely, relaunch and reopen. Rename + Save and Save As to a
   second selected parent; confirm original preservation/overwrite confirmation.
3. In a new project select each Adwaita/University Red theme and Adwaita layout;
   confirm no existing object moves. Import a uniquely named custom design,
   Apply, quit/relaunch, and find it in another new project. Save/reopen verifies
   embedded definitions independently of source JSON availability.
4. Link disposable PNG/JPEG/SVG/single-page PDF, muted MP4/M4V/GIF/WebM and a
   self-contained interactive HTML/static-companion pair through actual portal
   pickers. Restart, verify durable access. Replace the source in place AND by
   atomic rename from the host; verify refresh/watch behavior and stable bounds.
   Remove a test source, verify useful unavailable status, then relink. Do not
   change originals or add blanket filesystem grants to make a failure disappear.
5. Verify default and selected font availability, equations and a UNIQUE saved
   macro, video preview cleanup/mute/loop, interactive pan/zoom/isolation, offline
   reopen and saved assets. App manifest has no network; no host disconnection.
6. Export self-contained HTML and PDF through portal-picked destinations. Check
   geometry, frozen fonts/math/figures, muted video playback/HTML interaction,
   16:9 PDF/posters and no private notes. No physical printer or sound test.
7. Add notes, start presenter from first/current slide, verify notes/upcoming
   slide/timer and Escape whole-mode exit. Do not reconfigure displays or test
   new hardware without separately scoped approval.

Document actual results/failures and any narrow portal fixes, then request user
acceptance before Milestone 8 completion or preparing the final private bundle.

## 2026-11-22 — User installation approved; installed renderer investigation

The user explicitly approved local installation and muted app-only checks.
Updated AGENTS/SPEC authorization accordingly. Executed
`flatpak install --user --no-deps --no-related -y /home/sawyer-greaves/repos/Lectern/.cache/flatpak/repo io.github.sawyer_greaves.Lectern//stable`:
exit 0, installation complete, 26.4 MB. Installed commit matches
2edeced5ec70ab3474edc602213fdf82ea45ea352bb7da4256d90f5b41c912bf.
Log `.cache/flatpak/install-local.log`. `flatpak info --user --show-permissions`
confirms reviewed permissions, no network or blanket filesystem access. A sandbox
probe can read bundled Poppler and cannot read the ungranted host Cargo.toml.

Staged only existing approved fixtures into app-private data using tar/stdin.
Created disposable `.cache/flatpak/portal-check-ap5c_3ai` and granted only that
directory through `flatpak document-export --app=io.github.sawyer_greaves.Lectern
--allow-read --allow-write`. Portal path
`/run/user/1000/doc/b9d59f40/portal-check-ap5c_3ai`; `document-info` reports read,
write for this app. A separate installed process read fixtures and wrote probe.txt
through the portal. This verifies the narrow persistent grant, NOT picker UI or
media watcher/rename acceptance. Paths recorded in portal-{host-root,path}.txt.

Installed customization run failed before readiness: busy=false figures=true
prepared=true stage=false, thumbnail timeout. Default workspace also timed out.
DMA-BUF-only and combined Cairo/software/disabled-compositing probes did not fix
it. X11 fallback (Wayland socket disabled for that run, no extra grants) also
timed out and exited 139 after child cleanup. No workaround promoted to recipe.
Native same-Wayland control passed workspace/fonts/math/thumbnails/navigation.
A separate `flatpak-spawn --sandbox --no-network /usr/bin/true` probe passed:
child sandbox launch is available. No sandbox disablement or new permissions.
Logs under `.cache/flatpak/installed-{designs,render-fallback,render-software,
render-x11,render-nojit,render-debug,blank-probe}.log`; native-wayland-control.log,
child-sandbox.log. Interpreter-only test also timed out; blank content still
stalled. Neither graphics nor document content isolated the fault.

Used existing host GDB, debuginfod disabled, to read/detach the owned WebKit
child's backtrace (no code/state mutation). Mount-aware symbols from
/proc/<owned PID>/root resolved the main thread to Fontconfig FcPatternGetString
called by SkFontMgr_fontconfig::GetFamilyNames. Logs webprocess-backtrace*.log.
Fontconfig inside runtime is 2.18.3; fc-list counts 290 families; fc-match chose
adwaita-sans-latin-500-italic.woff with unknown style. fc-list shows WOFF entries
with empty family alongside available Adwaita TTFs.
Upstream matching report: https://bugs.webkit.org/show_bug.cgi?id=326509
(in turn duplicate of 325185): WOFF-triggered Skia/Fontconfig startup hang,
not fixed by the same graphics flags. Tested a NEW additive app-only config
`$XDG_CONFIG_HOME/fontconfig/conf.d/99-lectern-woff-probe.conf` rejecting *.woff
and *.woff2 from system enumeration. Created with noclobber; no existing config
or host fonts changed. Normal WebKit sandbox retained; result pending in
installed-render-font-filter.log. CSS webfonts/math must still be verified.
The user-config filter changed parent fc-match to AdwaitaSans-Regular.ttf, but
workspace still timed out. Inspected ONLY owned processes' HOME/XDG_CONFIG_HOME/
FONTCONFIG_* and config-file visibility: WebKit child inherits XDG_CONFIG_HOME
but cannot see the file; main app can. A plain `flatpak enter` shell does not
inherit the target environment, so its initial fc-match output alone was not
used as proof. Added packaging/flatpak/fonts.conf, installed at the standard
/app/etc/fonts/local.conf included by runtime 50-flatpak.conf, visible inside
child sandbox. Rejects installed *.woff/*.woff2, preserves TTF/OTF. No permissions
changed. CSS webfont behavior remains to be checked. App-local probe file retained
for now, to be renamed aside (not deleted) before validating the bundled fix.

## 2026-11-22 — Installed feature passes; portal project locking fix

Font-data-only candidate 97f52f3afa7ece42d470d66f633bfd4a51c1b419515c615d7241476ff5e80d81
was exported from a COPY of the completed build with only /app/etc/fonts/local.conf
added (526 bytes). Original build/cache untouched. App binary SHA-256 unchanged:
fd65994b8d6f2a51e38c1d3c933cfd5de6355550f09d35ab32f56ad47c37c091;
metadata cmp identical. Local-origin update succeeded. Renamed the app-user config
probe to .conf.disabled (preserved); renderer then passed with normal settings:
installed-render-bundled-font-filter.log, exit 0, including math webfonts.

Normal recipe rebuild c9126c6771ae succeeded, export commit
aaf69bef072c7da0478349a8909c4ecc1a82f6d64636dc98cc8e06ed4de9c2c6.
Its binary, metadata and font config exactly match the tested data-only candidate.
Updated installed app to normal-recipe commit locally, no downloads/new grants.
All seven installed app-private suites passed, exit 0:
FIGURES, VIDEO, PRESENTER, HTML (approved cached Plotly/mpld3), CUSTOMIZATION,
EXPORT and HELP. See installed-private-summary.log and installed-*-private.log.
Fresh installed figure/video/frozen-HTML cold-reopen checks passed (three exit 0),
installed-{figures,video,export}-cold.log. These are actual installed checks, but
app-private data does not establish portal media/picker acceptance.

Initial portal-root batch failed: figures/video/HTML/export no-such-file;
presenter/customization fixture saves failed at lock acquisition (diagnostic
unwraps aborted); Help failed. All failures retained in installed-*-portal.log.
A small local C filesystem probe inside only the granted disposable folder
confirmed: getcwd works in C; flock returns ENOSYS; OFD fcntl lock succeeds;
file fsync succeeds; atomic mkdir succeeds. A held portal OFD lock blocked the
native host alias with EAGAIN; native flock alone did not conflict. Logs
portal-primitives*.log, portal-held-lock.log, native-versus-portal-lock.log.
No helper downloads or host installation; executable resides only in .cache and
app-private data. No host-wide settings or permissions changed.

Updated project locking to acquire OFD lock and preserve flock when supported;
only ENOSYS/EOPNOTSUPP are acceptable unsupported cases, and at least one lock
is required. All other errors/contention still block save. Explicitly release
both on Drop, including partial acquisition failure and inherited descriptors.
Uses the ALREADY locked/cached libc 0.2.191 crate directly (root manifest/lock
entry only; no new crate version, download or license input). Existing lockfile,
revision checks, atomic writes and save/rename semantics unchanged. Added tests
for exclusion, unrelated descriptor close and partial acquisition cleanup;
updated inherited-descriptor test. `bash dev/cargo.sh test --locked`: 98 passed;
`bash dev/cargo.sh build --locked`: warning-free success. Logs portal-lock-tests,
portal-lock-build. These new checks address filesystem changes, not a repeat of
unrelated small UI polish checks.

Added examples/portal-filesystem-check.rs and built with existing offline image.
Executed helper in installed sandbox via stdin/app-private storage, passing the
explicit portal parent. It passed create/save/reopen, stale revision rejection,
rename, Save As preserving original, collision rejection, confirmed overwrite
and a fresh /app/bin/lectern --check-project. Log portal-project-helper.log.
Repeat with cwd INSIDE portal printed std::env::current_dir() ENOENT but all
explicit-path operations still passed (portal-project-helper-cwd.log), isolating
the no-such-file failures to diagnostic cwd, not selected project paths.

Added LECTERN_VERIFY_DIRECTORY for diagnostic fixture roots; launch from private
cwd and supply absolute granted parent explicitly. Personal verification catalog
and app captures can remain private. Production I/O already uses explicit paths.
Documented locking and diagnostic scope. New native dev build uses both locks and
remains available; older flock-only builds should not simultaneously edit the
same project as Flatpak. Final SDK build and portal GUI diagnostics pending.
A fresh read-only document grant to ONE SVG outside the folder grant survived a
host atomic replacement. Fresh installed process hashes changed from
ca6d72db27f61b3dc026bc91785470b7025ea1c19be36a123e0cdc2fd83c2847 to
8357ce183111219ef8050361af79da9e95385d36455fec09ab894ab072de4933, matching
the new host contents at the same granted path. Paths/logs in single-file-*.txt/
.log. No extra source-folder grant needed for this observed replacement case.

Added focused LECTERN_VERIFY_PORTAL_WATCH / PORTAL_RELINK hooks to the existing
figure diagnostic. Host-controlled barriers test in-place overwrite, atomic
replacement, missing source, relink, unchanged deck geometry, and saved project
reopen using separately granted read-only files. SDK execution pending.
Diagnostic-root change initially failed compilation because an inner module doc
comment followed the new helper; moved the comment back to module start.
Subsequent offline native builds passed warning-free, including watch diagnostic
(portal-diagnostic-build.log, portal-watch-build.log).

The existing SDK contains /usr/bin/ccache (checked with flatpak build). The next
build enables builder --ccache to retain compiler results inside project-local
builder state. No host package/install/removal entry is introduced; existing
.cache cleanup scope already covers it. Never run cleanup removal mode.

PDF skill visual review: rendered all 5 installed export pages at 1280px using
existing pdfinfo/pdftoppm; 960x540pt pages, 5 total, no PDF JavaScript. Inspected
all five PNGs and installed milestone5 app capture. Captured UI shows no Slides
heading, centered arrows, native header/central colors and selected-object card.
The sample sum's lower limit and equation captions are cropped at their object
bounds. Compared page 2 to the latest prior native export (22c83e18-19e2-4d18-
9597-6c1013077e83): identical cropping. Record this existing sample-fit issue for
acceptance; do not claim every sample is visually defect-free. Other reviewed
figures/video posters/fonts/branding are present. Type 3 bounding-box warnings
remain. Review files `.cache/flatpak/pdf-review/`, originals retained.

Prepared host-controlled watch driver and a second read-only single-file grant
for relinking; no folder/broad access to these source files. Host edits target
only disposable copies under .cache/flatpak/file-only-k7lmxwro. Missing-source
step preserves the original by rename. Driver waits for explicit app barriers,
records inode/hash transitions and waits for the app's stable-geometry/save check.
Execution pending final installed binary with the new diagnostic hooks.

## 2026-11-22 — Opened-project parent grants and watcher assertion

Normal SDK candidate 849370a1522b built/exported successfully and was installed
from the existing local origin, same permissions. It includes project OFD locks,
explicit diagnostic directories and host-watch hooks. The host-driven installed
watch test observed both in-place overwrite and atomic replacement through the
same read-only SINGLE-FILE grant, with unchanged deck geometry. Missing source
was also detected. Relink assertion then failed because the diagnostic checked
the OLD asset ID; RelinkFigure correctly creates a new link identity. Corrected
the assertion to inspect the object's new asset ID, preserving object ID/rect.
No production relink change. Original failed log retained; rerun pending.

A separate disposable project folder exported ALONE with read/write access
cannot be renamed at the portal root: exact `gio move --no-copy-fallback` failed
Operation not permitted. It did not copy/delete or change the source. Host source
is `.cache/flatpak/opened-project-4b1bb4me/Opened project`; paths/logs retained.
This differs from creation under a granted parent, already passing the helper.

Added src/portal.rs and the just-in-time containing-folder picker in Rename and
Save for a root project grant. Root detection is narrowly scoped to document
mounts; no additional dialog for normal/native or parent-granted locations.
GetHostPaths is available to the installed sandbox (Documents portal version 5);
Info is correctly rejected inside a sandbox and is NOT used. No extra bus policy
or filesystem permissions. Resolve only own grant origins, verify exact host
parent, then load the project through the new selected-parent alias and compare
its exact saved revision before the existing atomic rename/save. Wrong selection,
external edits and picker cancellation do not commit changes. Documented flow.

`bash dev/cargo.sh test --locked`: 100 passed (two new portal path-validation
checks); helper and native builds succeeded without warnings. Extended the
filesystem helper to exercise the same asynchronous parent validation. Inside
the installed sandbox, a wrong parent returned exit 1 / 'Choose the folder
containing this project. Nothing was renamed.' Granting only the correct
containing disposable folder and retrying passed rename/reopen:
`/run/flatpak/doc/3bf9ae2/opened-project-4b1bb4me/Opened project renamed`.
Logs portal-{wrong,correct}-parent.log and portal-parent-{tests,helper-build,build}.
This tests actual grant validation and I/O; the interactive picker remains for
user acceptance. UI uses the existing modal cancellation pattern.

## 2026-11-22 — Release candidate preparation authorized

The user requested continued work and, once finished, a GitHub release with the
Flatpak or a walkthrough. Updated active authorization for GitHub release
preparation; no separate CLI login, force push or Flathub publication. Candidate
version is 1.0.0-rc.1 while interactive portal picker acceptance is outstanding.
Plan draft/prerelease assets plus matching sources/notices/checksums. Final v1.0
and Milestone 8 acceptance must not be claimed before that testing/acceptance.

A `gh auth status` / release-list access check was rejected because automatic
permission approval review did not finish before its deadline; the tool explicitly
says this timeout is not a finding that the action is unsafe. No command result
or GitHub authentication/publishing claim. Retry once later using only this
repository's release listing; if unavailable, provide manual upload steps. No
new CLI login attempted. Other local work continued.

Explicit-root portal batch on 849370a1522b: presenter, isolated HTML with both
cached libraries, export and Help/demo passed. Figures failed the fixed 1-second
in-place refresh assertion; host-controlled single-file test already observed
refresh through periodic reconciliation. Video failed native-window snapshot
allocation while inactive. Customization failed an Undo assertion after Adwaita
Dark. These are not counted as passes. Logs installed-*-portal.log and
installed-explicit-portal-summary.log supersede the original cwd-failure logs;
those initial errors are preserved in the earlier notes rather than claiming
all original log files survived the repeat.

Adjusted diagnostics only: bounded retries for nonmutating figure refresh
assertions, explicit acceptance of periodic reconciliation on document mounts
while retaining native event assertion elsewhere, wait for enabled Undo/Redo
before activating them, and request owned GTK layout/paint frames before snapshot
retry. Added failure deck snapshots for any remaining bundled Undo mismatch.
Production figure rendering/history/geometry unchanged by these harness changes.
The watcher relink assertion now follows the newly linked asset ID. Restored only
the preserved disposable SVG by rename so the next watcher run can start.

Release inventory review found Rust standard-library notices supplied by the
already installed pinned SDK (COPYRIGHT-library.html, 1,512,520 bytes). Preparation
now copies that exact notice into generated source/license inputs and records its
SHA-256, checking SDK deployment stability. Existing recipe's license install
includes it. No new source/library download or host installation. Documentation
records this addition; this is retained notice inventory, not a legal audit.

## 2026-11-22 — RC bundle and final control readiness

Prepared/built 32d914045d84 successfully from commit 3d86291. SDK export commit
ac17e7d19bdd04f1aa20772f600fad3c19a629cd7d18f26d442d22362fa29ed4.
Includes 1.0.0-rc.1 version, pinned standard-library notices and the parent-grant
workflow. Created dist/v1.0.0-rc.1/Lectern-1.0.0-rc.1-x86_64.flatpak (5.2 MiB).
Installed the actual bundle with --user --reinstall --no-deps --no-related -y:
exit 0. Data and development app retained. dist is git-ignored; cleanup script
actually preserves project/caches (correction to the earlier wording claiming
.cache cleanup coverage). No cleanup removal mode was run.

Host-driven installed watch rerun passed fully: in-place update, changed inode
atomic replacement, missing source detection, relink to separate read-only file
grant, unchanged object ID/geometry, project save/reopen. Logs rc-watch-controller,
installed-portal-watch, portal-watch-host-actions.json. Saved project:
/run/flatpak/doc/b9d59f40/portal-check-ap5c_3ai/Portal watched project 878d7903-11ca-47fe-b14e-d5510c8858c7.

Exact-bundle explicit-portal suite passed VIDEO (GIF/WebM/MP4/M4V/posters/seek),
PRESENTER, HTML (Plotly/mpld3), CUSTOMIZATION (all 5 built-ins/history/persistence),
EXPORT. FIGURES still failed after copy/paste at in-place assertion; HELP failed
at preset application. Logs rc-portal-summary.log and installed-*-rc-portal.log.
No pass claimed for those two. Inspection found their waits can return before
inspector controls are enabled after asynchronous thumbnail/selection restore.
Added actual inspector sensitivity to the affected waits (figures, Help and
template diagnostic); no production state/history/render changes. Native
Wayland + actual portal control then passed FIGURES (9 native events) and HELP,
logs native-portal-{figure,help}-readiness.log. Final native build warning-free
(rc-final-wording-build.log); pending SDK repeat of these two.

Improved root-portal rename confirmation to show human-readable folder names
instead of misleading virtual target paths; parent grant/validation unchanged.
User was given a disposable, NOT pre-granted manual-project-kit and a separate
manual-media-kit, opened the installed RC normally, and asked for actual picker
save/rename/cancel/Save As, design persistence, linked media and presenter/export
acceptance. No automated GUI tests while user is interacting. Manual app session
retained. Background compilation/release preparation continues.

Repository-only `gh release list --repo sawyer-greaves/Lectern --limit 3` retry
succeeded (exit 0, no existing releases). Existing GitHub access works; no separate
CLI login. GitHub draft creation/upload can proceed after artifacts/checks are
ready under user's release authorization. Consulted official GitHub release and
Flatpak single-file bundle docs; bundles do not contain GNOME runtime dependencies.

## 2026-11-22 — Manual acceptance caught host-picker hint bug

User reported Rename and Save failed with a popup unable to find
/run/flatpak/doc/e5852a38/Imported Project. No manual acceptance pass claimed for
this or the other checklist items. Read-only inspection confirmed original test
folder exists and saved title remains Imported Project; rename did not commit.

Both folder-picker initial-folder sites passed canonical /run/flatpak/doc paths
from the sandbox to the host chooser: the new parent picker and existing Open/
Save As helper. Fixed portal::chooser_hint to resolve the existing project grant
to its host origin first, then optionally take the host parent. Internal portal
paths are never returned as picker hints; unavailable translation omits the hint
so the picker can use its normal default. Hints do not grant app access. Clone
location before the await to avoid retaining a RefCell borrow. Export sets no
folder hint and needs no change. Existing explicit parent validation remains.
Extended developer helper with read-only --chooser-hint mode. Unit/build checks
running in chooser-hint-*.log. User advised to preserve unsaved edits by reverting
the pending title to Imported Project and saving before restart if needed.
Next candidate will be rc.2 to identify the fix clearly; rc.1 remains local only,
not published. No user project or grant changed by the fix itself.
Chooser-hint fix passed all 100 Rust tests and warning-free helper/native builds.
Read-only helper inside the installed sandbox queried the actual failing manual
project grant e5852a38 and returned:
HOST PICKER HINT: /home/sawyer-greaves/repos/Lectern/.cache/flatpak/manual-project-kit
(log manual-chooser-hint-check.log). This is host-visible and identifies the
correct containing folder; no project writes or new grants during this probe.
Version bumped to rc.2; native build succeeded. Retained rc.1 bundle and marked
it SUPERSEDED locally. No rc.1 GitHub release was created. Actual picker retry
still required; no manual pass inferred from the helper result.

## 2026-11-22 — Installed manual acceptance and final release UI

The user explicitly reported **all rc.2 kit checks passed**, including real-picker
rename/cancel/retry, Save As, restart persistence and presenter/HTML/PDF export.
They noticed intermittent drag-outline ghosting, then explicitly deferred it.
No ghosting fix or reproduction claimed. They requested finishing v1.0 with New
only in the menu, Open in menu and toolbar, one blank startup slide, Add Slide /
Assign Section labels, Undo/Redo icons and notes beside Present. Updated matching
Help/presenter/editor guidance, release metadata and authorization. Opt-in sample
diagnostics remain separate from normal blank startup. Added a bounded native
startup smoke check for the actual blank constructor and requested controls.
Final offline build, installed smoke/remaining SDK diagnostics and release
artifact verification follow; no new dependencies, downloads or permissions.

Executed `bash dev/cargo.sh test --locked` (v1-tests.log): all 100 Rust tests
passed. `bash dev/cargo.sh build --locked` (v1-native-build.log): successful,
warning-free offline build. No JavaScript changed; prior 12 passing JS tests
remain applicable. `git diff --check` passed. Earlier rc.2 release checksum
verification initially used the wrong working directory (missing SHA256SUMS);
rerunning in dist/v1.0.0-rc.2 verified every asset. No release published yet.

Remaining installed rc.2 explicit-portal diagnostics now passed: FIGURES (9
native watch events, source refresh/clipboard/history/reopen) and HELP (styles,
personal catalog/demo/export). Logs installed-{figures,help}-rc2-final-portal.log
and rc2-remaining-summary.log. Nonfatal GTK focus-out warnings appeared in Help;
no fatal critical or failed assertion. All seven installed feature suites have
now passed across the recorded candidate checks.

Final native `LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_STARTUP=1` smoke check
passed (v1-native-startup.log); app-only v1-startup.png reviewed: one empty slide,
New removed from toolbar, Open icon retained, icon history buttons, header notes
beside Present, renamed inspector controls. One transient GTK snapshot-allocation
warning preceded the successful bounded capture; no failure. Desktop/AppStream
validation succeeded (one nonfatal pedantic suggestion). Final source commit
989defb86789257f94440d53ee8dab90aca3ce56 was pushed normally. Prepared exact offline
snapshot 600539c23bf7 with 77 cached crates; --check passed. Final SDK build
running into build-600539c23bf7.log with unchanged permissions.

## 2026-11-22 — v1.0.0 published; user icon update

Final SDK build 600539c23bf7 succeeded: export/installed commit
f82402dce07f054c4f625f5409b03d4e8767b4d9aceef73a1554bae50e120b11.
`flatpak build-bundle` produced the final bundle; installing that actual bundle
with --user --reinstall --no-deps --no-related succeeded without downloads.
Installed STARTUP and PRESENTER suites passed (v1-smoke-summary.log), including
header notes/Present choices, notes history/privacy, timer/navigation/Escape and
HTML/PDF export. Nonfatal GTK allocation and child GIO socket-check warnings
appeared; no failed assertion/fatal critical. Native development app retained.

Exact prepared source/dependency archive verified every file hash and excluded
private preparation metadata. All five asset hashes in SHA256SUMS passed locally.
Created GitHub draft v1.0.0 targeting tested source 989defb; uploaded six explicit
assets, verified names/sizes and each GitHub SHA-256 digest against local bytes,
then published as Latest. Observed published, non-draft/non-prerelease at
https://github.com/sawyer-greaves/Lectern/releases/tag/v1.0.0
Remote tag verified at 989defb86789257f94440d53ee8dab90aca3ce56.
Bundle SHA256 e4d0c721b16e08fe9a0391e8a087151310911b4f62a89ee1477750104832ae04.
Commands: gh release create --draft --target <exact SHA> --notes-file <reviewed
file> <six assets>; gh api releases for digest verification; gh release edit
--draft=false --prerelease=false --latest; gh release view and git ls-remote.
No repository visibility change, new login, signing key, Flathub or force push.

Immediately afterward the user reported their updated podium-contrasting-edge.svg.
Working-tree SHA256 9c5010af1e9d1fb1f5307650072f91e2f55f6ca341efe697cf2d89968544021d
differs from v1.0.0's 54494f006dc86e8c1382bdd323cfc399a8e54795540429f10a45db613fed7b48.
Preserve the user's exact SVG bytes. Publish an icon-only 1.0.1 update, preserving
the already published immutable v1.0.0 tag/artifacts. Cargo/AppStream version
metadata updated; editing/render/persistence code unchanged. Repeat icon/native
build and installed startup smoke, not unrelated full feature suites.

Icon patch checks: XML parses with 128×128 viewBox; existing `rsvg-convert`
rendered .cache/flatpak/user-icon-1.0.1.png, reviewed successfully.
AppStream validation passed (same nonfatal pedantic suggestion); git diff --check
passed. Offline native build passed without warnings (v101-native-build.log).
Direct `gresource extract target/debug/lectern` failed because Rust embeds the
archive as bytes rather than an ELF resource section. Corrected the check to
extract from the generated lectern.gresource and verify that exact archive blob
occurs in the native executable; exact user SVG bytes/hash matched. No artwork
modified. Patch source 3f2bdd9ed32d0c322ffd749e5ffc6c3d0c52aa6d pushed normally.
Prepared c1204dc1d453 offline; source/checksum check passed. SDK build in
build-c1204dc1d453.log; dependency versions/permissions unchanged.

Icon-only SDK build passed, export/installed commit
22182b19f7a681dbd3edf01ce5076ba8dc9ef88d00714a8c50954b16ff287cdc.
Compared prepared source inputs with v1.0.0: only the exact user SVG, Cargo.toml,
Cargo.lock and AppStream release metadata changed. Manifest finish-args identical.
The packaged launcher SVG and SVG bytes embedded in the packaged executable both
matched the user hash exactly. `flatpak build-bundle` and actual-bundle reinstall
(--user --reinstall --no-deps --no-related) succeeded with no downloads; installed
version observed as 1.0.1. App-only installed STARTUP diagnostic passed
(installed-startup-v101.log); no unrelated feature suites repeated for icon-only
changes. Existing accepted native development app rebuilt and retained.

The initial v101 source-archive helper started before bundle completion and
failed FileNotFoundError; retained v101-source-archive.log. Rerunning after bundle
completion succeeded, fully verified exact source/vendor/archive inputs and
excluded private metadata (v101-source-archive-final.log). All local release
checksums passed. Bundle SHA256:
b25829ac465f5fc6bb2a765ef8323f28a68caa3e6dd9faf521011a34f21a5127.
Uploaded six explicit assets to draft v1.0.1 at exact source
3f2bdd9ed32d0c322ffd749e5ffc6c3d0c52aa6d; verified remote names, sizes, uploaded
state and SHA256 for each asset, then published Latest/non-prerelease.
Observed latest API and remote tags confirm:
https://github.com/sawyer-greaves/Lectern/releases/tag/v1.0.1
v1.0.0 retained at 989defb; v1.0.1 at 3f2bdd9. No visibility change/force push.
Full release assets retained in dist/v1.0.1 (matching source and install guide).
Milestone 8 installed/user acceptance and v1.0 release work complete. Known
deferred checks/limitations remain documented: intermittent drag-outline
ghosting, diagnostic sample equation-box clipping, upstream installed-WOFF font
enumeration workaround; no new physical audio/camera/mic/printer or display
reconfiguration tests. Future regressions should use a fresh disposable project
and existing approved diagnostic commands; do not broaden sandbox grants.

## 2026-11-22 — Future-version wishlist recorded, no implementation

User requested notes only for an evolved post-v1 vision: on-slide equation
editing; drag tearing/outline ghosting fix; optional snapping to other objects
using the selected reference point; ZIP export with packaged assets; unlinking
external assets into self-contained project-owned copies; GUI template maker;
GUI theme/palette maker; and named theme-color choices in the color picker.
Recorded all eight in SPEC.md section 45 as planning only, with no assigned
release/order or current implementation authorization. ZIP contents, asset
ownership workflow and color binding details remain for future design.

Only SPEC.md and NOTES.md changed. No application code, builds, installations
or release artifacts changed. Reviewed the documentation diff: all eight requests
are present. `git diff --check` passed. No runtime tests run for this notes-only
update.

## 2026-11-22 — Consolidated future release roadmap, planning only

User added fifteen future requests and explicitly asked for a roadmap and a
recommendation for the next version. Added SPEC.md section 46 and docs/ROADMAP.md,
linked from README.md. Preserved the earlier eight requests; all 23 have stable
IDs, proposed release grouping and design/acceptance considerations.

Recommend 1.1 for everyday editing polish (drag ghosting, responsive selector/
spacing, media controls, Save dropdown, named colors, README screenshots). Group
the nine related rich-text/math requests into 1.2 to avoid duplicate editor work;
then off-slide placement/snapping, owned assets/ZIP, GUI theme/template authoring,
and limited animation in separate proposed releases. Version numbers/order are
recommendations, not dates or implementation approval. ZIP contents, animation
effects and rich-text migration require later design review. No feature code,
new screenshots, dependencies, builds, installations or release artifacts changed.

Validation observed: reviewed the complete request mapping; a local check
confirmed R01–R23 each appear exactly once as roadmap work items and the new
README/SPEC links resolve. `git diff --check` passed. No runtime tests run for
this documentation-only change.

## 2026-11-22 — Citation roadmap and version 1.1 handoff

User added local BibTeX import/link and easy citation insertion as the last
currently requested roadmap feature (R24), and moved animation between canvas
work and asset portability. Updated docs/ROADMAP.md: 1.4 animation, 1.5 portable
assets/ZIP, 1.6 visual design editors, 1.7 BibTeX citations. 1.1/1.2/1.3 scopes
and the existing request IDs are unchanged. SPEC section 47 records the change.
Citation styling/link/refresh/bibliography semantics remain future design work;
no parser/dependency download, network lookup or citation implementation now.

Prepared docs/HANDOFF_1_1.md as a ready-to-paste new-chat prompt for the seven
1.1 requests, including authorization/scope, source/release baseline, read list,
accepted behavior, isolation, commands, verification and manual acceptance gate.
No new chat created and no 1.1 implementation, build/install or release performed.
This prompt directs future work only when invoked by the user in the new chat.

Validation observed: reviewed roadmap ordering and handoff consistency. A local
check confirmed all 24 IDs occur exactly once as work items, releases are ordered
1.1–1.7 with animation/citations in their requested positions, the handoff has
exactly the seven 1.1 items and referenced files/new links exist.
`git diff --check` passed. No runtime tests run for documentation-only changes.

## 2026-11-22 — Version 1.1 implementation and baseline investigation

User invoked docs/HANDOFF_1_1.md. Initial `git status --short` was clean on main,
HEAD eef2bae. Read SPEC, instructions, handoff, roadmap and affected feature/build
and packaging guides. Scope is seven 1.1 requests only. Stable installed 1.0.1,
its icon bytes/tags/artifacts and sandbox permissions are retained. User clarified
R11 during implementation: media actions hover-only across editor/audience/HTML,
with keyboard-focus reveal for access; absent in PDF. No hover-triggered execution.

Intended implementation: native inspector/color controls, header Save split
button, stage layout/media CSS, focused diagnostics; feature/acceptance docs and
README app-only screenshots. No dependency or schema changes. Existing model
already supports text/equation foreground role/fixed paint and per-property
preset overrides; expose these targets without changing imported media, shared
template roles or palette definitions. An initial equation-background control
was removed before validation after rereading SPEC section 21: the user had
explicitly withdrawn that picker. Background theme behavior remains accepted.

Initial `bash dev/cargo.sh build --locked` in command sandbox failed because
Podman runtime storage was read-only. Used the approved narrow command exception,
not a changed container configuration. `bash dev/verify-container.sh` passed
(.cache/v11-container.log): rootless, 10001 inside mapped to host user, project
only host data, .git read-only, zero effective/bounding capabilities, no new
privileges, no default route/only loopback and expected native tools. Build
process isolation does not confine this desktop chat's reads.

Added opt-in LECTERN_VERIFY_1_1 native probe before choosing any drag fix.
`bash dev/cargo.sh build --locked` passed (.cache/v11-probe-build.log).
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1
LECTERN_VERIFY_1_1=1 ./target/debug/lectern` passed its cancellation/state checks
(.cache/v11-drag-baseline.log). Generated 36 app-only frame captures across
1280/1100/1440 window widths, three divider positions, light/dark appearances,
diagonal/reverse pointer paths in real native WebKit. No stale edge visible in
the reviewed captures. These are synthetic pointer events, not proof that the
intermittent physical/compositor issue is absent. R02 remains UNRESOLVED; no
speculative drag paint workaround or completion claim.

Implemented responsive nine-point diagram (including proportional outline),
left-ruler-aware paper margins and matching frozen-preview margins, Save/Save As
split button using existing actions, hover/focus upper-edge media actions and
native video-preview alternative, explicit role/custom/inherited paint controls.
Initial UI builds passed offline. Full Rust suite at this checkpoint passed all
100 tests (.cache/v11-tests.log). JS command `node --test
dev/tests/inline-editor.test.cjs dev/tests/math.test.cjs
dev/tests/interactive.test.cjs` passed three test-file checks (.cache/v11-js-tests.log). Initial commentary
incorrectly stated 15 individual tests. Direct per-file reruns confirm 12
individual tests: inline-editor 6, math 4, interactive 2 (v11-js-*-final.log).

Diagnostic development failure: the first controls build failed because the
gio::spawn_blocking panic payload has no Display implementation. Corrected the
diagnostic error mapping. That compiler log filename was reused by the corrected
build; the original error remains in the chat tool output and is recorded here.
Native failing-run logs below were retained separately. First native color check failed getComputedStyle
on absent selection while the existing theme-switch selection-restoration timer
was still pending (.cache/v11-controls-native.log); added settling time to the
diagnostic wait, leaving production theme switching untouched. Native hover
helper extends the existing PID-scoped X11 helper with motion-only mode and exact
window-title filtering for multiple app-owned diagnostic windows. No clicks,
keys or captures outside the named Lectern window.

Final foreground-only native check passed (.cache/v11-controls-final.log):
explicit same-role selection creates only a color override; equal-hex custom
selection stays fixed; theme switching/history/role rendering pass; color-only
inheritance reset preserves an explicit 30-unit font override. Responsive
reference points all worked through native focus/click callbacks at both panel
widths without model/history changes; ruler-aware margins and 16:9 ratio checked
in actual WebKit. Color choices round-tripped through project save/reload and
HTML/PDF exports. Generated app-only light/dark control captures are QA fixtures,
not README images (their diagnostic added box intentionally overlaps the sample).

Experimental physical-hover attempt failed safely (.cache/v11-media-native.log):
requested X11 pointer 183,112, compositor reported 2518,1384. No clicks were sent;
targeting guards remain intact, matching the pre-existing documented experimental
helper limitation. Physical hover is pending user acceptance. The default native
media check no longer requests physical motion; the optional
LECTERN_VERIFY_1_1_POINTER=1 retains exact PID/title guards for a future retry.
First focus-only run also failed because the diagnostic had not focused each
WebView (.cache/v11-media-native-2.log). Explicit native window/view focus fixed
the setup; no production focus workaround added. v11-media-native-3.log passed
native hidden/unfocused and focus-revealed states across editor, reopened frozen
HTML and audience, no activation on focus, plus PDF controls absent. Generated
HTML/PDF remain under the printed unique .cache fixture directory.

Marked Cargo.toml and only Lectern's own Cargo.lock entry 1.1.0-dev. No dependency
version changes. Final `bash dev/cargo.sh test --locked` passed all 100 Rust tests
(.cache/v11-final-tests.log); final `bash dev/cargo.sh build --locked` succeeded
without warnings (.cache/v11-final-build.log). Combined JS runner reports files;
direct runs confirmed all 12 actual test cases as recorded above. Icon SHA256
still 9c5010af1e9d1fb1f5307650072f91e2f55f6ca341efe697cf2d89968544021d.
Native startup check passed (.cache/v11-startup-final.log), including new Save
primary/dropdown action routing, absence of menu duplication and both keyboard
accelerators, alongside the accepted blank/header controls. Actual portal/name/
parent picker/cancellation/rename flows remain manual acceptance for 1.1.

Prepared docs/ACCEPTANCE_1_1.md with exact build/launch/diagnostic commands,
expected results, recovery and manual checks. Updated SPEC/AGENTS with active
scope/hover clarification; affected Help/color/editor/media/export/project guides
now describe the development UI. No installed-app changes or release preparation.

Broader native regression: final media check passed, including the new inspector
Preview waiting for a valid typed width draft to commit/refresh
(.cache/v11-media-final.log). HTML isolation/audience/exports passed
(.cache/v11-html-final.log). PDF text extraction via existing pdftotext found no
Play video / Preview video / standalone Interact control label in media.pdf.
The broader VIDEO suite passed GIF/WebM/MP4 playback, decoded frames, looping and
seeking but then failed its 40-second workspace-settling wait
(.cache/v11-video-final.log, video-failure.png retained). No acceptance claim for
that run. Added phase/state diagnostics to distinguish preview/source-refresh
failure from thumbnail preparation. Independent native editor checks continued.

Review found an actual R20 omission: Stage::crop_snapshot still used symmetric
32px/64px fitting after WebKit had moved to ruler-aware 38px/10px horizontal
margins. Corrected Rust thumbnail cropping to match fitSlide, including its 14px
center offset. Factored the actual native paper bounds for cropping and now pass
those bounds to stage/verify.js to compare against the real WebKit paper, so
future layout edits cannot silently crop rulers or omit a paper edge. This
correction is within R20, not a speculative R02 drag-ghosting change. Offline
crop builds passed without warnings; focused native-binary and native geometry/
regression checks follow. Other Rust/model tests were already 100/100 on 1.1.

The editor regression passed clipboard/Add/Arrange, fractional geometry,
Shift-resize at bounds, live text, cross-slide history and preview refresh, then
failed spawning its fresh-process checker with ENOENT
(.cache/v11-editor-final.log). Cause: I rebuilt target/debug/lectern concurrently
with that running test; current_exe() referred to the replaced executable. This
was a diagnostic orchestration error. Rerun against an unchanged binary; do not
modify production persistence or weaken the reopen check.

The more precise VIDEO rerun passed all assertions after the crop correction
(.cache/v11-video-detailed.log): GIF animation, muted WebM/MP4 frames/seeking/loop,
Escape, rapid close/reopen, source refresh/missing/restore, clipboard/history,
relink geometry and save/reopen. Initial settling failure remains retained;
its exact cause was not established, so do not claim the crop fix explains it.
`bash dev/cargo.sh test --locked --bin lectern` passed all five native-binary
tests (.cache/v11-crop-bin-tests.log). The new native crop-to-DOM assertion also
ran throughout VIDEO thumbnail preparation. New builds remain warning-free
(.cache/v11-crop-verified-build.log). Editor/polish/screenshots now run sequentially
without rebuilding the executable during the fresh-process checks.

Final code review also found that a pending invalid color draft would block the
new color-only inheritance reset before it could replace that draft. Narrowed
foreground prevalidation only for the explicit restore-inherited-color intent
on an actually preset-bound Text object; the resulting cloned element still
passes the normal atomic model validation. Fixed/role input validation remains
unchanged. Added that recovery to the focused native color diagnostic. These
source edits are not rebuilt while the current editor/reopen run is active;
rebuild and rerun the affected color check afterward.

## 2026-11-23 — 1.1 final native regression and review

Editor rerun against an unchanged executable passed all checks
(.cache/v11-editor-verified.log), including the fresh-process project validation
that the earlier concurrent rebuild had invalidated. No production reopen change
was needed. Native crop-to-paper comparison passed through preview/history cycles.
Final polish and unsaved-sample README captures follow in the same sequential
runner, preserving logs. The pending final color build adds only recovery from
an invalid color draft via explicit inheritance reset, retaining the original
rule that only valid six-digit hex input updates the custom swatch preview.

Final polish passed (.cache/v11-polish-final.log): nine-point bounds/history,
reference retention, linked-source details/recovery and exact central header/
stage RGB equality in light and dark. Screenshot fixture exited zero, but visual
QA rejected images: the new reference outline's GtkGrid row stayed at its minimum
height, collapsing the rectangle to a line, and a dark capture contained a stale
blank WebKit/inspector frame after appearance/scroll changes (GTK allocation
warnings retained in v11-screenshots-final.log). Added vertical expansion to the
outline's grid row and used the existing polish diagnostic's WebKit snapshot/
queue-draw settling pattern before app-only captures. No rejected image copied
to README. Rebuild and focused color/geometry/capture verification follow.

The user updated the selected podium SVG again at the same path, then explicitly
said to continue. Preserved the exact user-authored bytes and all alternatives.
New working SHA256: 65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
XML parse succeeded (128×128 viewBox); existing rsvg-convert rendered
.cache/v11-updated-icon.png, reviewed successfully. Offline rebuild passed
without warnings (.cache/v11-updated-icon-build.log). Extracted the icon from
generated GResources, compared bytes to the working SVG, and verified that the
exact matching resource archive occurs in target/debug/lectern: embedded icon
matches. No artwork edits, new release/tag/install or sandbox change. SPEC/AGENTS
record the new working hash while retaining the historical stable-release hash.

Final focused color/reference run passed (.cache/v11-controls-reviewed.log),
including invalid-draft inheritance recovery, preserved font override, all nine
reference no-ops and explicit native outline-to-corner alignment at both widths.
Working icon remains exact in the executable. Revised light screenshots passed
visual QA with a full responsive rectangle, readable rulers and complete content.
Dark snapshot after live appearance switching still omitted WebKit layers, despite
native/DOM readiness. Do not publish that frame or claim it proves a production
rendering fix. Capture fixture now reloads the same authored slide under each
appearance (normal stage load, no document mutation) before taking the app-only
capture. This is capture preparation, not a speculative R02/compositor workaround
in production. Further captures are visually reviewed before README use.

R18 completed with actual app-window captures and visual QA. GTK widget snapshots
continued to omit WebKit layers, so extended the existing X11 diagnostic helper
with a read-only screenshot action: exact PID + UTF-8 title, mapped client window,
explicit root-window rejection, ≤8192 axes/16M pixels, bounded stride, standard
library PNG encoding. It reads only that app window through the existing desktop
connection, raises only that target, injects no input and adds no package, socket,
bus permission or desktop registration. Actual direct captures confirmed blank
paper can follow programmatic appearance switching in this diagnostic sequence;
it was not merely a widget snapshot artifact. Fresh dark-only startup captured
a complete deck. This unresolved rendering observation is added to 1.1 manual
acceptance; no speculative production paint workaround was applied. R02's original
drag-edge symptom remains unreproduced/unfixed.

`.cache/v11-window-screenshots.log` and `v11-dark-startup-captures.log` passed their
state checks. Reviewed the actual exact-window PNGs; chose complete light editor,
light native theme-role picker and fresh dark overview images. Copied their bytes
unchanged into docs/screenshots/{editor-1.1-light,colors-1.1-light,editor-1.1-dark}.png.
README captions identify 1.1.0-dev and pending acceptance, with released 1.0.1
separate. No personal project paths/data or other applications appear. No synthetic
image, composited editor mockup or whole-desktop capture was used.

Final implementation status: R19/R20/R11/R15/R08/R18 implemented; R02 investigated
and explicitly unresolved. Updated user SVG preserved and embedded exactly.
100 Rust tests, 12 direct JS cases, five focused binary tests and the recorded
native startup/editor/color/reference/polish/media/HTML/video suites passed in
their successful runs. Earlier failures and capture limitations remain recorded.
Offline 1.1.0-dev builds are warning-free, latest v11-window-capture-build.log.
Physical hover, actual picker/Save As/rename/cancel workflows and live appearance
switching remain user acceptance items. No 1.1 installation, release/tag, sandbox
change, dependency download or later-version implementation performed.

Created implementation checkpoint c478bf3 on main with normal `git add` /
`git commit -F` under the standing protected-metadata command exception. Staged
SVG blob SHA256 exactly matched the working user bytes (65aebd94…fa3c6a74).
README screenshot checkpoint follows separately. Reviewed PNG SHA256 values:
- editor-1.1-light.png: 8a47fb7be6ce88bcd8eb1cbe178f7b5abe40df778934aa2c2bac78aea43a3b11
- colors-1.1-light.png: 7c1b4b5fe8f016c697b2f7a200358b1e42b50ccd31a7b04bea95d3226c77e424
- editor-1.1-dark.png: 248d5996ce87562e9cb9908f15252983c85d32b1fc87fdeb2bbd2658eda6222d
Modified documentation links and `git diff --check` passed. Normal push to the
existing origin/main is authorized and next; no release publication or install.

Normal `git push origin main` succeeded: eef2bae..60c8507, containing source
checkpoint c478bf3 and README checkpoint 60c8507. Observed HEAD and origin/main
both at 60c85078463089b306bb07d940b3fc6794164237, with a clean working tree.
This final notes-only checkpoint records that observed push; implementation is
ready for the documented user tests, with rendering observations still open.


## 2026-11-23 — Save surface and authorized 1.2 rich-text checkpoint

The user accepted the 1.1 result, requested Save match the normal inspector
button surface, and authorized starting 1.2 without a Flatpak installation.
They explicitly waived compatibility with previously made presentations. Read
AGENTS/SPEC, current notes/roadmap/handoff and relevant editor/format/help guides;
explained intended styling, model, renderer, inline editor, native inspector,
export-font, test and documentation files before editing. Started from clean
main at 5d492a2, preserving accepted 1.1 and exact updated user SVG. SPEC section
49 and AGENTS record the newer scope; the historical 1.1 handoff is unchanged.

Save now uses Libadwaita's `raised` split-button class, preserving action/dropdown
wiring. Primary documentation confirms the header-bar opt-out behavior:
https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/style-classes.html#raised
No custom CSS patch was needed in assets/ui.css.

The 1.2 first checkpoint implements the nine coordinated rich-text requests:
one Rich text creation path; inline/display math edited on slide; multiline
KaTeX; native Math menu; literal fenced code; independent per-object monospace
family; nested bullets/tasks; Tab/Shift+Tab with Ctrl+Tab exit; and fixed native
format/alignment/Finish/Cancel controls replacing floating controls. Raw source
remains model state, with schema 7 and new panel/background/code-font fields.
Legacy internal Math fixtures remain for diagnostics; no migration work or
compatibility guarantee was added. Clipboard carries display-math dependencies
without code commands, freezes background roles across projects, and validates
version 3 rich-text payloads. Export freezes code fonts through existing font
resolution. Samples/demo use new rich text equations. No new dependencies.

Executed offline `bash dev/cargo.sh test --locked` using the approved rootless
image. Initial `.cache/v12-foundation-tests.log` found a hard-coded schema-6
expectation in tests/interactive.rs; replaced it with SCHEMA_VERSION. Initial UI
build found Inspector.syncing private across modules; made its existing guard
crate-visible. The first rich-text test compile exposed a mutable borrow in the
new test; retained the slide ID before mutation. Corrected these focused issues.
`.cache/v12-rich-tests.log` then passed all 102 Rust tests; final full regression
`.cache/v12-final-tests.log` also passed all 102. No ignored failures.

Direct `node dev/tests/{inline-editor,math,interactive}.test.cjs` commands pass
8 + 5 + 2 = 15 cases, latest v12-js-*-verified.log. `node --test` in this runtime
reports only three file wrappers, so the new guide gives the direct commands to
expose individual cases. Checks cover UTF-16 ranges, block formatting/indentation,
source protection in code and actual offline multiline KaTeX.

Offline native builds succeeded warning-free, including v12-native-build.log,
v12-rich-native-final-build.log, v12-final-native-build.log and the reviewed
v12-reviewed-build.log (15.91s). No download/install/workaround was used.

Executed `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1
LECTERN_VERIFY_1_2=1 ./target/debug/lectern` against disposable generated data.
`.cache/v12-native-rich.log` passed all source/math/code/task/font, native
Math/Tab/Finish/Cancel, exact session undo/redo, save/reopen, fresh-process
validation and HTML/PDF checks, output .cache/v12-rich-b93a6e17-146c-406c-9ed5-a3914e43ee11.
Reviewed its exact app-window screenshot: Save has a visible surface matching
other normal buttons. Also rendered and inspected its PDF (one 960x540pt page,
no JavaScript). This visual review found two real parity defects: KaTeX's inner
span kept center alignment, and unselected/exported rich-text panels shrank to
content rather than the object height. Corrected shared CSS inheritance and
height, retained the chosen code font on the active code block, and added native
checks for all three. A fresh light-appearance native run follows below. Earlier
captures remain retained as evidence, not claimed as final corrected exports.


Fresh `LECTERN_VERIFY_APPEARANCE=light` run passed in
.cache/v12-native-reviewed-light.log with corrected geometry/alignment and active
code-font assertions. Output: .cache/v12-rich-aaf6f8cf-ad7d-4883-853f-0133434874bc.
Reviewed its actual native editing-toolbar screenshot: controls fit above the
inspector, Finish/Cancel are visible, active fenced source uses the code font,
and no floating buttons remain. The original dark run and fresh light run both
show a distinct Save surface. Rendered the corrected PDF with existing pdftoppm
and inspected it: full-height panel, right-aligned display equations, literal
code and nested tasks. Known Poppler Type 3 bounding-box warning persists; it was
not introduced or claimed fixed here. HTML assertions verify matching panel
height/alignment and no editor/iframe/math-error content. The native checks pass
with G_DEBUG=fatal-criticals. Full Rust suite predates only the final shared CSS,
active-code styling and added native assertions; direct JS tests and the rebuilt
native/export diagnostic cover those final corrections.

`git diff --check` and modified guide-link validation pass. SHA256 of the user's
SVG is unchanged (65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74),
and gresource extraction plus binary resource matching confirms these exact bytes
are embedded in the final target/debug/lectern. No icon alternatives changed.
Updated Help/format/customization/editor/roadmap and docs/RICH_TEXT.md describe
actual controls, schema, checks, recovery and the optional compatibility policy.
README retains honest historical 1.1 captures rather than relabelling them 1.2.

This is a functional first 1.2 development checkpoint, not a release or user
acceptance claim. Physical pointer/caret/selection/Unicode, real font-picker and
keyboard-focus behavior remain the targeted manual checks in docs/RICH_TEXT.md.
Native muted diagnostics do not substitute for those checks. No Flatpak built
or installed, no release/tag/publication, dependencies, downloads, sandbox/desktop
permission changes or later-version features. Installed 1.0.1 remains available.
Focused source/documentation commits and normal push follow under standing Git
authorization; no force push or credential/login changes.

Created source checkpoint 1603740 on main with the validated implementation and
native diagnostic. Documentation checkpoint records this result next.


## 2026-11-23 — 1.2 accepted, 1.3 canvas work authorized

The user reported everything works really well and authorized version 1.3,
again without backward compatibility. Existing no-Flatpak-installation and
native/offline/Git permissions continue. Read current SPEC/AGENTS, roadmap,
1.2 results, geometry/editor/clipboard/stage/native UI and relevant guides.
Started from clean main 27ce9c3, matching origin/main after the observed previous
push 5d492a2..27ce9c3. Explained intended files and bounded geometry/snapping
behavior before editing. SPEC section 50 and AGENTS record the newer scope.
No later animation/asset/library/citation work is authorized here.

Implemented R16 bounded pasteboard geometry, then R03 optional drag snapping.
Schema 8 permits whole rectangles within [-W,2W] × [-H,2H], sizes at least one
unit and at most 2W × 2H. Negative and fully off-slide geometry is validated,
saved, copied and undoable. Numeric X/Y now allow reference fractions -1..2.
One-unit nudges cross the paper and stop at pasteboard limits. Bring onto slide
retains size unless larger than paper, then fits with a one-unit minimum.
Reviewed the extreme wide/thin case and fixed recovery so it cannot create a
sub-unit dimension. New native Canvas controls include optional snapping,
Show all objects, a complete stacking-order object selector and recovery.
Dropdown selection reveals off-slide objects. Invalid pending properties retain
selection and the warning. These choices are UI state, not document history.

The editor's pasteboard view shows the full bounded region. Normal paper fit
retains accepted 1.1 spacing. Native preview cropping mirrors its scale and
remains paper-only. Overflow is visible only for the main editor outside capture;
secondary preview stages, presentation, thumbnails, HTML and PDF retain clipping.
Snapping uses the chosen nine-point reference against paper/other-object edges
and centers, nearest independently per axis within six screen pixels. Orange
feedback is editor-only; Alt-drag bypasses. Resize, typed coordinates and nudges
remain precise. Shared geometry.js drives actual pointer handling and focused
tests; Rust validates the one final rectangle. Escape restores preview geometry.
No new dependency, download, software or integration.

Executed `bash dev/cargo.sh test --locked` in the approved rootless offline
container: .cache/v13-foundation-tests.log passed all 104 Rust tests. This includes
two new canvas tests for bounded negative/large geometry, atomic invalid edits,
history, persistence, off-slide clipboard, recovery and boundary nudging. Updated
three historical editor assertions to check pasteboard limits instead of the
superseded paper-only restrictions. After the thin-object fix, focused
`bash dev/cargo.sh test --locked --test canvas` passed 2/2 in
.cache/v13-recovery-tests.log. No test failure was ignored.

Direct node commands for dev/tests/{geometry,inline-editor,math,interactive}.test.cjs
passed 4+8+5+2=19 cases, logs v13-geometry-js-verified.log, v13-inline-js.log,
v13-math-js.log and v13-interactive-js.log. Initial v13-geometry-js.log had one
strict-float equality failure (3 versus 2.9999999999999996 in a viewport-ratio
assertion); replaced that assertion with a 1e-12 tolerance, not a geometry change.
Checks cover all nine snapping references, screen-space thresholds, invalid
snap targets, off-paper/proportional resize and finite move bounds.

Native offline builds succeeded. Initial v13-native-build.log exposed one unused
gtk diagnostic import; removed it. v13-native-final-build.log is warning-free
(11.75s). The final fixture added a visible partial-object background for honest
PDF clipping QA; v13-native-canvas-build.log succeeded warning-free (11.22s).
No native test runs concurrently with a build; fresh-process validation uses the
same frozen executable. Native light run and reviewed output follow below.


Native pointer evidence: v13-native-light.log first failed a strict expectation
of y=420 after entering 420/720 through a five-decimal field. Instrumented
v13-native-pointer-evidence.log shows the target at y=419.99760000000003 and the
moving object correctly snapped to y=419.9976, with two guides and center
reference. The fixture now uses exactly representable fractional coordinates
(90/720 and 450/720); numeric field precision was not changed. The next run
v13-native-verified-light.log reached later drag checks but its helper assumed
selection after Escape/undo. Updated it to click the intended element as a real
pointer does, rather than requiring a preselected DOM node.

During continued 1.3 work the user reported ruler 0/1 labels missing their marks
and left-ruler ticks overlapping labels. Explained the intended fix and added
it to SPEC. A small shared rulerLabel helper centers horizontal labels on all
marks; vertical labels use their tick y-coordinate, central baseline and a
right-aligned position ending before the seven-pixel graduations. Added a fifth
geometry JS case; v13-ruler-geometry-js.log passes 5/5 (20 JS cases total with
existing suites). Native rulers(c) measures actual rendered label bounds and
separation at ordinary and narrower pane widths and with the pasteboard shown.

v13-native-rulers-light.log passed the ruler measurements, snapping, release,
exact undo/redo, reference change and cancelled drag. Reviewed its exact native
rulers-narrow.png: endpoint labels center on marks and left numbers clear the
ticks. It then exposed a real new dropdown-state issue: after selection was
cleared, selecting the first object did not reselect it. Added an explicit
Select an object sentinel entry, with typed None handling and stable 1-based
object choices, so the dropdown distinguishes no selection from the first
object. Diagnostic keeps this regression case. Next native run follows below.

Also changed paper overflow from hidden to clip to prevent focus on an off-slide
HTML control from scrolling hidden content into view. Main editing alone still
uses visible overflow; captures and all presentation output clip. Added an
export focus assertion, native crop-to-DOM verification and a saved actual
paper-thumbnail.png for visual comparison. No imported code executes here.


The corrected selector run .cache/v13-native-object-selector-light.log PASSED
in full, output .cache/v13-canvas-52171f1c-5afa-4e05-a3f4-5f5ec669b76d. Native
ruler text measurements, snap/reference/Alt, cancelled drag, exact history,
off-slide dropdown/recovery, fresh-process reopen, model-to-DOM paper crop,
thumbnail and HTML/PDF/focus-clipping checks passed. Rendered and reviewed the
actual PDF: partial panel/text clips at the left paper edge, fully outside
object absent, one 960x540pt page, no JavaScript. No Poppler warning on this
fixture. Reviewed native ruler/pasteboard captures and actual paper thumbnail.

That pasteboard capture revealed a separate projection-line overlap: an off-slide
object's blue vertical guide could cross the left-ruler label column. Added an
SVG mask over horizontal/vertical label bands for selection AND snapping guides;
ruler ticks/labels remain unmasked. Native checks require these masks. This
addresses the user's overlap report in the off-slide view as well. Size controls
now derive their maximum from 2×slide dimensions, avoiding clamped readouts for
large valid custom slides. Final .cache/v13-final-tests.log was interrupted with
exit 143 during export tests after three export cases passed, with no assertion
failure reported. It is retained as an incomplete run, not a passing result;
repeat final suite and native/build checks follow below.


Final repeat `bash dev/cargo.sh test --locked` PASSED all 104 Rust cases in
.cache/v13-final-regression.log, including the binary/UI compilation after the
sentinel and size-control changes. All 20 direct JS cases passed in
v13-final-{geometry,inline,math,interactive}-js.log. No assertion failure or
warning is hidden by the earlier interrupted run. Final offline `bash
dev/cargo.sh build --locked` in v13-release-checkpoint-build.log succeeded
warning-free (0.19s cached); this is a development build, not a release artifact.
Native checks use the frozen executable. Exact SVG extraction/resource-to-binary
matching confirms the user's unchanged 65aebd94…fa3c6a74 icon in that executable.
No alternative SVG changed. Final dark canvas/ruler check and rich-text native
regression follow below; no further implementation planned unless they expose
an actual failure.


Final dark native .cache/v13-native-final-dark.log PASSED the complete 1.3 suite,
output .cache/v13-canvas-2d24b8ef-64d5-445f-8527-e0a29462ae26. Reviewed its actual
pasteboard.png: numeric labels are aligned/readable, projection lines leave the
label bands clear, off-slide object selected via native list and recovery button
enabled. The light full run and final dark run both passed; no physical mouse/
multimonitor acceptance is claimed. Dark run used the final masked-ruler source.

## 2026-11-23 — Current release/install and 1.4 handoff requested

Before completion the user explicitly requested pushing to GitHub, creating the
current release, installing its Flatpak, and preparing a handoff to implement
1.4. They narrowed animation to ONLY objects appearing in a chosen order on a
slide, again without compatibility requirements. Explained release/metadata/
diagnostic/handoff files before editing. SPEC section 51 and AGENTS supersede
the earlier no-install boundary for 1.3. No permission question is needed for
that explicitly requested installation/publication. 1.4 code remains deferred
until handoff invocation; no fades/motion/transitions/timing/timeline work.

Read packaging/flatpak/README.md, preceding release/installed notes and existing
asset preparation scripts. `gh release list --repo sawyer-greaves/Lectern
--limit 4` succeeded using existing access; v1.0.1 is Latest, v1.0.0 retained.
No login/token/integration change. `bash dev/check-flatpak-tools.sh` passed:
Flatpak 1.16.6, Builder 1.4.8 and GNOME 51/Rust 26.08 refs present. Runtime/SDK/
Rust commits exactly match the previous verified 1.0.1 preparation:
2ec125d2…112663 / 7e690e58…98020 / 14774ceb…14ebc. No tools/runtime download.

Set Cargo/package version 1.3.0 and added AppStream entry, preserving 1.0.1
history. Restricted prepare.py's current-version substitution to the first
release (count=1), so historical entries stay intact. AppStream --no-net and
desktop validation passed (one pre-existing pedantic suggestion); Python AST,
XML version-history and handoff/guide-link checks passed. Added GTK app-only
snapshot fallback for the v1.2/v1.3 diagnostics inside FLATPAK_ID, avoiding the
repository Python/X11 helper in the installed runtime. No production behavior
or sandbox permission change. docs/HANDOFF_1_4.md supplies the narrow next-chat
implementation prompt, navigation/output constraints, workflow and tests.

Stable native build v13-stable-native-build.log passed warning-free (33.54s).
Created source commit e9f6385 with 1.3.0 metadata and installed capture fallback.
All changed guide links and git diff --check passed. Native rich-text regression
is running; release preparation/installed checks remain pending below.

Normal push succeeded: 27ce9c3..26659dd on origin/main, exact prepared source
26659ddfae791015b015cb9c8d564a58f6730b2c. Stable native rich-text regression
v13-stable-rich-text.log PASSED (output .cache/v12-rich-aee5150e-c3bd-4410-bf7f-b60e20cac046).
Offline preparation 33c11ddd4296 retained 77 cached crates; --check passed.
Prepared revision, unchanged finish-args versus 1.0.1, exact selected icon and
AppStream [1.3.0, 1.0.1] history were verified before SDK build. Builder command
uses --sandbox --ccache --disable-rofiles-fuse --disable-download --jobs=2 and
existing project-local state/repo, new build-33c11ddd4296. Build log retained.


Offline SDK build 33c11ddd4296 PASSED. Export commit:
5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.
Rust release compilation completed in 3m25s. Poppler emitted two existing
GCC unknown-pragma warnings for clang diagnostics; no Rust build failure.
Initial embedded-resource verification searched builder-state for the temporary
archive, which Builder had pruned. That search failed without an icon mismatch;
corrected the check by extracting the embedded GVariant resource from the
packaged binary and using gresource extract. Both embedded and launcher SVGs
match exact user bytes. AppStream is 1.3.0 with 1.0.1 history preserved; packaged
Context matches the previously installed sandbox byte-for-property.

`flatpak build-bundle` succeeded. Bundle SHA256:
414310f6d98540ddb27fd1fc295ff7eae028db1966f1d8761e927e8e77fa6ce4.
Actual-bundle `flatpak install --user --reinstall --no-deps --no-related -y`
succeeded without downloads. `flatpak info --user` observes version 1.3.0 and
exact export commit, parent 22182b19…7cdc. Compared installed executable and
launcher icon bytes with SDK outputs; exact match and unchanged sandbox Context.
No user project/data, development executable, old release/tag or permission
was removed or replaced outside the explicitly requested app update.

Installed STARTUP, rich-text 1.2 and canvas/ruler 1.3 suites ALL PASSED, exit 0,
summary .cache/v13-installed-summary.log. Each used a unique app-private working
directory verification-v130-0d6e8d90732b-{startup,rich-text,canvas}, no host file
grants, muted generated data, G_DEBUG=fatal-criticals. GTK capture fallback worked
without repository/Python access. Reviewed installed native-editing-toolbar.png
and pasteboard.png: complete paper/content, native controls, aligned labels and
clear projection gaps. Rich-text emitted a nonfatal child socket Broken pipe
warning; no failed assertion or critical. Save/reopen/fresh-process, history,
geometry/ref/snap/cancel/Alt, crop/thumbnail, HTML/PDF and focus clipping passed.
Existing actual-picker/hardware acceptance was not repeated or claimed here.

Matching source archive helper PASSED exact source/vendor/archive file hashes
and rejected links/private preparation metadata. dist/v1.3.0 retains the six
release assets including sanitized BUILD-INFO, install guide, release notes,
source and bundle. An initial checksum-command invocation used the release
subdirectory plus root-relative paths, failing before editing any asset; reran
with local paths. All five SHA256SUMS entries then passed. GitHub draft/upload,
remote digest verification and publication follow below.


## 2026-11-23 — v1.3.0 installed and published; handoff complete

Initial `gh release create` was NOT executed: automatic approval review failed
because the workspace owner spend cap was reached. This was a review failure,
not a determination that the upload was unsafe. The user then said to continue.
Retried through the same require_escalated approval process, without bypassing
the gate. Release view confirmed no existing v1.3.0 before the retry. Local
checksum recheck initially used root cwd with relative checksum entries; the
correct release-directory invocation then passed all five entries again.

Draft creation/upload succeeded at exact source
26659ddfae791015b015cb9c8d564a58f6730b2c, six explicit assets from dist/v1.3.0.
An early tags API lookup returned 404 while the draft/upload was incomplete;
after creation completed, read the releases API and verified draft status,
source revision, all asset names/sizes/uploaded state and every GitHub SHA256
digest against local bytes. Existing v1.0.0/v1.0.1 releases were retained.

`gh release edit v1.3.0 --draft=false --prerelease=false --latest` succeeded.
Latest API confirms public non-draft/non-prerelease v1.3.0 with all six assets:
https://github.com/sawyer-greaves/Lectern/releases/tag/v1.3.0
Remote tag verification matches the exact source revision above. Installed
1.3.0 remains commit 5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d,
with the verified bundle hash and unchanged sandbox recorded above. Native
app/development checkout and prior release artifacts are retained.

The requested docs/HANDOFF_1_4.md is committed/pushed with the release source.
It limits 1.4 to ordered whole-object appearances, no other animation effects,
no backward-compatibility requirement, and no automatic 1.4 release/install.
No 1.4 code was implemented. 1.3 implementation, ruler correction, current
Flatpak installation, verified GitHub publication and handoff request are done.
Final notes-only checkpoint/push records these observed outcomes.


## 2026-11-23 — 1.4 invoked: ordered appearances, ruler gutter, default snapping

Read AGENTS/SPEC/latest notes/handoff and referenced guides; inspected clean main
at ce231a0. User explicitly authorized narrow 1.4 plus full left-ruler labels and
snapping initially enabled, normal commits/pushes, then user testing. Installed
1.3.0/release tags/assets/user SVG remain protected; no install/publish requested.
Explained intended model/native UI/controller/render/export/stage/tests/metadata/
documentation files before editing. No dependency or sandbox change.

Implemented schema-9 slide appearance order, atomic validation, undoable edits,
reference cleanup on delete and ID remapping on duplicate. Paste remains visible;
stacking is independent. Native order dialog uses a cancellable draft. Native
presenter and HTML have transient forward/reverse steps; jumps/start-current
reset at 0, previous-slide entry completes the sequence. Static views/PDF remain
final-state. Hidden controls are inert/invisible and activation is explicit.
Private step counter/timer rules and media-key ownership retain notes isolation.
Widened the viewport gutter, preserving tick/label coordinates and guide masks;
per-window snapping starts enabled. Added focused model/navigation/JS and native
1.4 checks; extended 1.3 ruler checks to reject bounds clipped by the viewport.

Initial `bash dev/cargo.sh test --locked` stopped before compilation: sandbox
could not initialize Podman runtime (read-only /run/user/1000/libpod). Repeated
through approved require_escalated workflow with unchanged offline image. First
compile found missing Slide.appearances in demo fixture; corrected. Second found
the export diagnostic fixture constructor; corrected. Logs v14-first-tests.log
and v14-second-tests.log retained. Initial 22 JavaScript tests passed in
.cache/v14-js-tests.log. New full Rust/native checks are pending below; no native
appearance, final build or acceptance pass claimed at this point.


All 108 Rust tests and 22 JS cases passed in v14-tests.log/v14-js-tests.log.
First build v14-build.log succeeded but reported one unused diagnostic import,
now removed. Container verifier v14-container-isolation.log passed: project-only
user-data mount and read-only Git, UID/GID 10001, no capabilities, no-new-privileges,
loopback only/no route, no host home/runtime/engine mounts; reviewed actual mounts.
This contains builds, not the parent desktop chat.

First light native run v14-native-first-light.log correctly rejected thumbnails:
new JS gutter scale no longer matched native paper_bounds; stage fitting also
still hardcoded the old horizontal offset. Identified only diagnostic PID 1252178 for stopping; it exited before TERM
(the command returned No such process). No live process was terminated. Corrected Rust crop to the same gutter/offset and
made stage.js use the geometry helper's actual center. Added viewport gutter
coverage across stage/window sizes. The run eventually printed its reveal-assertion pass, but thumbnail warnings mean
its overall appearance result is not accepted. The corrected repeat is required.


## 2026-11-24 — 1.4 corrected crop and final native checks

Final offline Rust run v14-final-tests.log passed 108 cases warning-free; build
v14-final-build.log passed warning-free. Direct JS runs v14-{appearances,geometry,
inline,math,interactive}-js.log pass 23 cases. The aggregate node --test wrapper
reports five files rather than individual cases, so direct commands were also
executed. AppStream --no-net --pedantic passed with the existing uppercase-ID
suggestion only. Selected SVG SHA256 remains 65aebd94…fa3c6a74. Read-only
flatpak info confirms installed version 1.3.0 and unchanged 5e8e8edb…c1c9d89d.

Corrected light 1.4 run v14-native-light.log printed all assertions passed without
crop warnings, but shell observed exit 143 after completion; retained as an
unclean process result. Separate dark v14-native-dark.log passed all assertions
AND exit 0. Separate light v14-canvas-light.log passed complete 1.3 ruler/snap/
pointer/history/cancel/recovery/export suite, exit 0. Reviewed actual ruler and
pasteboard captures: full 0.25/0.75 labels, ticks aligned, guides excluded.
Reviewed order dialog and final-thumbnail captures. Rendered/inspected all three
PDF pages: 3×960x540pt, no JavaScript, final objects/posters/companion present,
no media actions/private sentinel. Authored fixture overlaps and rich-text box
clipping are retained; no content geometry is changed for appearance playback.

Review found small dialog guards worth tightening before final repeat: disable
empty-list remove/move controls; refuse order dialog while an invalid inspector
draft is pending; hold the existing busy guard around the modal draft. Added
no-op Apply history check, robust duplicate lookup and real left-panel width
checks (190/330), in addition to right-panel/window width checks. These changes
require a fresh final build/tests and native repeat below; no running native
process was rebuilt. Previous clean dark/light regression results remain evidence
for the corresponding earlier executable, not automatic passes for this repeat.


Control review found the existing console capture handler consumed Space even on
a focused timer/navigation button. With reveals, that could accidentally advance
a sequence instead of activating the control. Let focused native buttons receive
Space normally (audience media/control keys already retain their own actions),
and add a native propagation/no-advance assertion. This is within the handoff's
control-interaction requirement. No broader keyboard redesign is introduced.

Final validation after the modal/control changes:

- `bash dev/cargo.sh test --locked`: 108 passed, no warnings/errors, log
  .cache/v14-complete-tests.log. `bash dev/cargo.sh build --locked`: warning-free
  success, .cache/v14-complete-build.log. No dependency/version changes beyond
  Lectern's 1.4.0 package version. Direct JS commands above passed 23 cases.
- Ran `bash .cache/v14-run-native-checks.sh` through the approved app-only desktop
  exception. It executes the documented GDK_BACKEND=x11, G_DEBUG=fatal-criticals,
  LECTERN_VERIFY_RENDER=1 commands sequentially, with each feature flag below.
  All SEVEN runs exited 0 and printed their success marker; summary retained as
  .cache/v14-verified-native-summary.log. No native critical/crop warning/failure.
- LECTERN_VERIFY_1_4=1 in light/dark: full order-dialog controls, Apply/Cancel,
  no-op Apply history, exact undo/redo, save/load/fresh-process validation,
  static editor/thumbnail/next preview, forward/back/jump/end/re-entry parity
  with real standalone HTML, inaccessible hidden controls, no implicit media/
  HTML activation, explicit muted playback, isolated iframe, media-key ownership,
  whole-session Escape and focused-console-button Space all passed. Logs
  v14-verified-appearances-{light,dark}.log. Final fixture directories end in
  542f0649-2447-4d66-9bde-1d78b9d3192a and
  d8bfc0e7-34ea-4177-a28f-c04c756a3af9. Reviewed final light/dark native dialog
  captures and final-state thumbnail; full sequences and actual paper rendered.
- LECTERN_VERIFY_1_3=1 in light/dark: actual label bounds/alignment/guide masks
  at left-panel positions 190/330, right-panel widths, window widths 1000/1440,
  and pasteboard view passed. Default snapping is on; toggle/reference no-op,
  pointer/reference snap, Alt bypass, release/cancel, one-step history, off-slide
  selection/recovery, save/restart and HTML/PDF clipping passed. Logs
  v14-verified-canvas-{light,dark}.log. Reviewed final wide-left-panel, narrower
  pane and pasteboard captures, including complete 0.25/0.75 numbers and gaps.
- LECTERN_VERIFY_1_2=1: rich text/native toolbar/source/alignment/Cancel/history/
  restart/HTML/PDF regression passed, v14-verified-rich-text.log.
- LECTERN_VERIFY_PRESENTER=1: full private notes/display-setup/windowed navigation,
  next preview, timer/pause/reset, muted playback, audience/native Escape,
  editor restoration/history and exported privacy passed, v14-verified-presenter.log.
- LECTERN_VERIFY_HTML=1: isolated native/portable interaction, security fixture,
  explicit activation, linked sources, companion refresh, clipboard/history,
  persistence, presenter cleanup and static PDF passed, v14-verified-html.log.
  No additional downloaded compatibility inputs or new integration were used.
- Final generated PDF info/text/renders are .cache/v14-verified-pdf-{info.log,
  text.txt,page-1.png,page-2.png,page-3.png}. Inspected all pages: exactly three
  960x540pt final-state pages; no JavaScript, private sentinel, ordering chrome or
  media controls. Existing fixture geometry/overlaps/clipping are retained.
- Frozen tested executable SHA256:
  9a58a5a2bdf5e260d7ee106422accffb009ca78484c58bde273088f8682039d4.
  Same before/after every final native run; no rebuild during diagnostics.
  The earlier unexplained exit-143 run is superseded by clean light AND dark
  repeats; retained rather than hidden. No production shutdown workaround added.
- `git diff --check`, local guide links and AppStream validation passed; one
  pre-existing pedantic uppercase-ID suggestion. Exact user SVG and alternatives,
  Flatpak manifest/sandbox and installed app remain unchanged. Read-only origin
  check confirmed main ce231a0 and v1.3.0 tag 26659dd before normal checkpoint push.

Development is ready for the user's testing, not declared accepted/released.
Run `/home/sawyer-greaves/repos/Lectern/target/debug/lectern`; follow
`docs/APPEARANCES.md`'s six acceptance exercises using disposable project copies.
Expected: chosen objects reveal one at a time, exact history/persistence, final
static outputs, complete ruler labels at varied sizes, snapping initially on
with reference/Alt behavior intact. Physical pointer/keyboard, actual pickers and
presentation hardware remain user acceptance; synthetic checks do not establish
those. On failure retain the disposable project/log, report the failed step and
use existing offline tools to diagnose; no downloads or permission expansion.
No 1.4 installation, Flatpak build/tag/publication or later-roadmap work occurred.

Checkpoint: committed validated implementation as 9fd4186. When collecting the
long-running tool session afterward, the execution wrapper returned 143 despite
the saved script summary explicitly recording exit 0 for all seven child runs,
zero failed native runs, and the unchanged final executable hash. Keep that
wrapper result distinct from the observed per-application statuses; do not call
the wrapper itself an exit-0 run. Earlier standalone dark-appearance and light-
canvas wrappers also returned 0. No native assertion failure is reported or
suppressed; no shutdown workaround, install or permission change was introduced.


## 2026-11-24 — User requested 1.4 refinements before acceptance

User requests much smaller horizontal ruler padding (roughly 1/6 current left,
1/4 right), “Assign reveal order” label, disabled assignment buttons with hover
explanations when sections/objects are absent, a Sections-like reveal dialog,
multiple objects per reveal, and video playback within the sequence. Asked about
outer versus inner ruler gaps, grouped-step UI, and precise video-step behavior;
continue unambiguous UI work while answers are pending. Explained intended
files before editing. Started renaming and empty-state sensitivity/tooltips.
No install/publication authorization; installed/published 1.3 remains preserved.


User clarified outer gaps, left group UI design to us, and selected ONLY reveal-
and-play together. Explained numbered groups with Sections-like controls and
in-frame video playback; first/current/back/jumps remain static, forward plays
only authored video flags, next stops playback. Compact fitting changes the
fixed label-side outer gap from about 34 to 6 pixels and right gap 24 to 6, while
retaining complete 16:9 fitting. No compatibility work required; schema 10 is
explicit and invalid/old nonempty structures fail without rewriting originals.

Additional user instructions incorporated: flat selected-object type indicator;
Theme/Template/Math macros/Sections labels without ellipses; Edit text/code font
pickers under one Use default fonts toggle; a Defaults monospace picker; removal
of Show all objects, Bring onto slide and automatic zoom-out. Off-slide numeric
editing and selection stay available without zoom changes. Expanded intended
files include src/object_clipboard.rs, src/export_fonts.rs, tests/rich_text.rs,
README and current Help/format/canvas/feature guides. All remain local reversible
work under existing authorization. No new dependencies, font install, sandbox or
release change.

Interim offline builds v14-refine-ui-build.log and v14-refinements-build.log passed
warning-free. Intermediate grouped model suite v14-groups-first-tests.log and
font/default suite v14-refinements-tests.log passed, but subsequent UI/canvas
removals/native assertions require a new complete suite and frozen build. These
intermediate results are not claimed as final native acceptance. JS source checks
and direct geometry/inline/math/interactive/appearance state tests pass so far.


Latest user spacing feedback: right gap is perfect; reduce left text-to-panel
padding by about one third. Changed left reserved width 44→42px while retaining
right 6px (shared JS/native crop), with label clipping checks still required.
First native grouped-reveal run v14-refine-native-reveals-light.log failed its
in-frame playback assertion after passing authoring/history/static output checks;
no successful playback claimed. Added detailed diagnostic state (pause/readiness,
error, ended/time, viewport and whether audience/standalone) before investigating.
No workaround or expanded permissions. Fonts/canvas run was not reached in that
stop-on-failure batch; native evidence for those changes remains pending.


Detailed repeat v14-refine-playback-state.log identified the failing context:
standalone diagnostic WebView viewport [0,0], muted=true, paused=false, ready=0,
time=0, no decoder error. Native audience playback assertion passed before that.
Fix the diagnostic by attaching standalone HTML to a real disposable viewer
window; retain the playback assertion instead of weakening it. No production
media workaround inferred. Extend final checks to keep that window realized.

User reported Add Slide Ready/Loading flicker. Traced it to repeated stage loads
while generating all thumbnails. Intended additional files: src/workspace.rs,
stage/controller and the native canvas diagnostic. Added a StageStatus wrapper
that holds Creating slide… against background Ready/Loading writes, releases once
prepared + selected stage ready, and immediately surfaces other/error messages.
The native test records the actual GTK label notifications and expects exactly
Creating slide… → Ready for Add Slide, then undoes that generated slide.


Realized-viewer repeat v14-refine-verified-reveals-light.log reached native video
readyState=4, currentTime=2, ended=true, paused=true, muted=true, viewport960x540,
without error. The tiny fixture is exactly two seconds and had finished normally
while the two viewer checks were coordinated. Keep playback verification but
accept either currently playing OR ended with a nonempty played range and time>0;
never accept paused-before-start, undecoded or headless video. Both contexts still
must match object bounds. This is a diagnostic timing correction, not a product
playback workaround. Run font/canvas/status suites separately on the same frozen
executable before rebuilding that diagnostic change.

Independent native font/default run v14-refine-fonts-check.log PASSED all rich-
text and new default/custom font inheritance/history checks (its subprocess
reported exit 0). The new Add Slide status diagnostic then exposed a diagnostic
RefCell borrow: emitting the button while holding workspace.borrow() re-entered
structural row synchronization, causing a BorrowMutError before the status
assertion. Actual UI clicks hold no such borrow. Clone the button before emitting,
as other native checks do; retain the abort log and repeat after rebuilding.


Corrected light run v14-refine-fixed-summary.log: grouped reveal/video, combined
font/default, and canvas/status checks ALL exited 0. Playback verifies native and
realized standalone views, including normally ended short clips; groups, saved
flags, exact history and explicit HTML remain intact. Canvas verifies compact
left/right bounds, no overview/recovery controls, unchanged zoom on off-slide
edit/select, empty assignment states/tooltips, flat selected type and exactly
Creating slide…→Ready notification sequence. A nonfatal GtkText synthetic-focus
warning occurred in the font run; assertions passed, no critical. Preserve it,
without adding a speculative focus workaround; physical font dialogs remain user
acceptance. Reviewed native font-group capture: one shared checkbox and adjacent
text/monospace pickers are correctly laid out.

Visual review of the grouped order dialog exposed clipped right-side actions:
long native dropdown labels made the scrolled content wider than the dialog.
Functional callback assertions had passed, but visual result was not accepted.
Constrain chooser labels with native ellipsis/full-name hover details, prohibit
horizontal scrolling, and add actual GTK horizontal-bounds assertions for row
icons/add buttons. Rebuild/repeat and visually review before committing. The
previous two-second-ended diagnostic observation is retained separately as
.cache/v14-refine-ended-state-observation.log after the working log was reused.


Dialog clipping fix passed the new GTK horizontal-bounds checks and dark native
run, and its actual capture now shows the full ↑/↓/− and Add-to-step controls.
Allow the grouped list to use its natural height up to the existing 400px cap,
so more than one multi-object step is visible when window space permits.

Final-batch light reveal comparison v14-polish-reveals-light.log reported a
visibility/focus mismatch; the same binary's dark run passed. The diagnostic used
a fixed 250ms delay after asynchronous audience updates. Add current rendered
step and object-state details plus a bounded wait for the requested rendered
step/visibility instead of assuming a fixed IPC/decoder timing. Do not change
production reveal behavior without evidence of a persistent failure. Keep the
failed log and repeat focused light/dark checks after the current native batch
ends; unchanged canvas/font/privacy checks can finish first.


Broader batch: canvas/status light AND dark passed; startup and presenter privacy/
timer/Escape passed. Light font suite passed; dark font suite hit an existing
synthetic-input timing assumption: activeTextEditor was null immediately after a
double-click dispatch. Add bounded entry synchronization on both real JS
editorEnabled/activeTextEditor and native editing state before issuing subsequent
caret operations, retaining every text/history assertion. As with reveal state,
this must not be treated as a production fix without persistent-failure evidence.
Repeat affected light/dark font and reveal checks with the final diagnostic build.
Nonfatal GtkText focus-out and one startup snapshot-allocation warning are retained
in logs; no critical/assertion failure is silently relabelled as a pass.


Final code review found a real font-toggle edge case with named theme text styles:
turning Use default fonts off while keeping the displayed family could leave the
theme's family-override flag false, so later theme changes would still affect it.
Make the combined toggle explicitly control that override flag. Add native
named-theme off/on and exact three-step undo coverage; this is a production
correction within the requested default/custom-font behavior, unlike the timing
adjustments above. Rebuild and verify it before the final checkpoint.

## 2026-11-24 — 1.4 refinement checkpoint validated

All requested refinements are implemented, without installing/publishing 1.4:
numbered multi-object reveal groups and per-step/per-object Sections-style row
controls; optional video reveal-and-play within object frames; concise assignment
and Theme/Template/Math macros/Sections labels; disabled empty assignment buttons
with explanatory tooltips; flat selected-type text; adjacent object text/code font
pickers under one default-font toggle; a presentation monospace default; compact
rulers (42px paper-left reserve, 6px right, uncut labels); removed overview/recovery
buttons and automatic zoom; stable Creating slide…→Ready status during Add Slide.
Existing bounded off-slide selection/numeric editing, snapping/reference/Alt,
source isolation, private notes and static PDF/next preview remain available.

Observed final checks:

- `bash dev/cargo.sh test --locked` passed all 112 cases warning-free, log
  .cache/v14-refinement-accepted-tests.log. `bash dev/cargo.sh build --locked`
  passed warning-free, .cache/v14-refinement-accepted-build.log.
- The five exact direct `node dev/tests/{geometry,appearances,inline-editor,math,
  interactive}.test.cjs` commands passed 23 cases; separate complete logs are
  .cache/v14-checkpoint-*-js.log. JS syntax checks passed for export/reveal code.
- Final affected native repeat `.cache/v14-final-focused-native.sh` used
  GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 and each of
  LECTERN_VERIFY_1_4=1 / LECTERN_VERIFY_1_2=1 in light AND dark. All four individual
  app runs exited 0, with success markers and zero failed focused runs in
  v14-final-focused-summary.log. Reveal checks cover real dialog row bounds,
  grouped display/order/history/Cancel/no-op/save/fresh process, native/realized
  HTML parity, hidden controls, in-frame muted video/completed playback/cleanup,
  backward and jump poster behavior, explicit HTML and whole-session Escape.
  Font checks include actual default/custom render changes, both pickers/toggle,
  independent fonts, named-theme override/inheritance, exact undo and restart.
- Final focused executable SHA256 before AND after all four runs:
  c5d5d0deec2fed415bf3f7c70c2aa466d05d195016b2cca6b8fdd2c9470d3723.
  No rebuild occurred during those checks. The long-running tool-session
  collector returned 143 after the script had printed all four child exit-0
  results, unchanged hash and Failed focused runs:0. As previously, preserve
  that wrapper result separately; it is not itself claimed as exit 0.
- The preceding unchanged canvas/status implementation passed light AND dark
  LECTERN_VERIFY_1_3 suites, v14-polish-canvas-{light,dark}.log: actual label bounds
  at window widths1000/1440, left panes190/330 and different right widths; snapping
  default/toggle/reference/Alt/cancel/history; no removed controls; off-slide
  edit/select with unchanged paper scale; assignment sensitivity/tooltips; flat
  indicator; and actual status notifications exactly Creating slide…→Ready.
  New-step undo returned the exact starting deck. Native creation status was not
  inferred from screenshots alone.
- Broader v14-polish-{startup,presenter,html}.log runs all exited 0: blank startup,
  concise labels, notes privacy, timer/pause/reset, native/audience Escape, editor
  restoration/history, muted playback, isolated imported HTML/security fixture,
  linked companions, clipboard and static exports. The two failures in that
  broader batch were the readiness assumptions documented above; final focused
  repeats now pass their full assertions. No failure was relabelled as a pass.
- Nonfatal GtkText focus-out warnings during synthetic font operations and one
  startup snapshot-allocation warning remain in logs. No GTK critical or failed
  assertion remains in the final focused runs; no speculative focus workaround
  was added. Real physical picker/focus acceptance remains for the user.
- Reviewed final light/dark reveal-dialog captures: ↑/↓/−, add controls and video
  action choice remain inside the viewport; multiple steps now fit vertically.
  Reviewed actual light/dark font groups and final ruler/flat-indicator capture.
  One dark font diagnostic thumbnail shows cached selection guides in the small
  preview; the actual capture path is unchanged by these refinements. Record this
  observed preview artifact alongside the previously deferred rendering/ghosting
  work, rather than claiming every cached thumbnail is flawless or expanding
  scope with a speculative renderer change. Saved/frozen output remains clean.
- Final grouped fixture exported PDF was rendered and all 3 pages inspected.
  v14-refinement-pdf-{info.log,text.txt,page-1.png,page-2.png,page-3.png} confirm
  3×960x540pt final-state pages, no JavaScript/private sentinel/media or authoring
  controls, with posters/companions and original authored geometry/clipping.
- AppStream --no-net --pedantic passed (only the existing uppercase-ID suggestion),
  guide links and git diff --check passed. Selected user SVG remains exact
  65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74; alternate
  icons and Flatpak manifest unchanged. Read-only remote check confirmed main
  cbf89d4 and published v1.3.0 tag26659dd before normal checkpoint/push.

Ready for user testing, not declared accepted or released. Close/reopen the
native development app so the existing process does not retain its older build:
`/home/sawyer-greaves/repos/Lectern/target/debug/lectern`. Use disposable copies
and docs/APPEARANCES.md's eight manual exercises, including real hover tooltips,
font pickers/focus, grouped video, different pane sizes and the Add Slide status.
Keep originals because schema10 compatibility with old nonempty orders is not
promised. On failure retain the test project/log and report the exact step; use
existing offline tools, without downloads, installation or sandbox expansion.
Installed/published 1.3.0 and user data remain preserved. Normal commit/push is
next; no 1.4 Flatpak installation, tag, publication or later-roadmap work.


## 2026-11-24 — final 1.4 guide, reveal-picker and presenter refinements

User requested five refinements before moving to 1.5. Current work remains 1.4;
no installation/publication or 1.5 work is authorized. Intended files were
explained before editing: editor stage CSS/JS and native appearance bridge,
reveal/presenter UI, focused Rust/native checks, and product/acceptance docs.

Changes: draw the selection bounding rectangle in the same screen-space SVG as
its ruler projections (all 2px) rather than a paper-scaled CSS outline. Resize
handles and guide strokes use the GNOME accent, updated through StyleManager;
the guarded runtime property supports the existing dependency feature set, with
an older-runtime named-color fallback. Snaps remain orange but are thicker 3px
dashes, distinguishable even if the accent is orange. Inline editing uses the
same selection rectangle. Capture/print exclusion remains on the entire overlay.

The (None) reveal fields were empty add-object dropdowns after all objects had
been assigned. Omit those empty controls and show All objects are assigned to
reveal steps. Removing an object/step restores the relevant choosers. Assigned
names, groups, video actions, Apply/Cancel and document data are unchanged.
The native regression check assigns every fixture object, checks for no empty
selected items, removes a step, reassigns an object and verifies exact Cancel.

Presenter Start/Pause/Resume use symbolic play/pause icons with descriptive
hover/accessibility labels. The time label reserves eight characters and is
not ellipsized. Existing monotonic Duration timing already supports hours;
no production timer arithmetic change was required. Two new tests cross 59:59
into 1:00:00 at millisecond precision, preserve fractional paused time, and
simulate every second of eight hours with reveal navigation, pause/resume/reset;
100-hour formatting is also checked. Native verification renders 1:00:00 in
the real console, captures it and verifies icon states, then runs existing
privacy/media/navigation/timer/Escape checks. No system clock changes or
hour-long wait.

Observed build/check commands:
- First offline test compile failed because the new StyleManager variable
  shadowed the existing WebKit UserContentManager. Renamed the local variable;
  the final log supersedes that failed compile. Narrowly allowed the deprecated
  GTK named-color lookup only for the older-runtime fallback, with a code comment.
- `bash dev/cargo.sh test --locked` passed 114 Rust tests warning-free;
  .cache/v14-last-polish-tests.log. `bash dev/cargo.sh build --locked` passed
  warning-free; .cache/v14-last-polish-build.log. Existing dev/cargo.sh validates
  rootless Podman, project-only mounts, dropped capabilities, no-new-privileges
  and --network=none; no packages, dependencies or integrations were added.
- Direct `node dev/tests/geometry.test.cjs`, `appearances.test.cjs`,
  `inline-editor.test.cjs`, `math.test.cjs`, `interactive.test.cjs` all passed:
  23 cases, zero failed, .cache/v14-last-polish-js-*.log.
- An attempted read-only `flatpak info --show-version` was unsupported by this
  Flatpak CLI. Ordinary `flatpak info --user io.github.sawyer_greaves.Lectern`
  confirms version1.3.0; --show-commit confirms unchanged
  5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.
  Selected SVG SHA256 remains
  65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.

Native app-only checks are running against a frozen build, with generated
fixtures and muted media; results will be recorded below. Commands use
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1,
LECTERN_VERIFY_APPEARANCE=light/dark and LECTERN_VERIFY_1_3=1 or
LECTERN_VERIFY_1_4=1; presenter uses LECTERN_VERIFY_PRESENTER=1. Logs are
.cache/v14-last-polish-{canvas-light,canvas-dark,reveal-light,reveal-dark,presenter}.log.
Recovery: retain the failing log/fixture, fix its reported cause, rebuild offline,
then rerun the affected suite without concurrent rebuilds. Expected successful
markers: 1.3 CANVAS CHECK PASSED, 1.4 APPEARANCES CHECK PASSED, PRESENTER CHECK
PASSED and child exit0. Automated native events supplement physical acceptance.


Native results: all five suites above printed their success markers and each
application child exited0, recorded in .cache/v14-last-polish-native-results.json.
The batch wrapper also exited0. Its executable SHA256 stayed
befd2a063ace73934b2c7e4cd3a9e8a64c6b23ace23cd96cf309ba97e8b53761 throughout;
no rebuild overlapped a native run. Canvas checks in both appearances verify
2px bounding/projection strokes, their actual accent CSS values and object bounds,
label clearance at window widths1000/1440 and pane positions190/330, plus existing
snap/default/reference/Alt/history and stable Add Slide status. A temporary orange
accent was applied ONLY within the generated app page; no desktop setting changed.
Reviewed dark narrow rulers and light orange snapping captures: full aligned labels,
matching solid strokes, visibly thicker dashed snaps. Native light/dark reveal
checks verify every object assigned without empty dropdowns, restored choices on
removal, exact Cancel/Apply/history, persistence and native/HTML grouped media.
Presenter checks passed icon states, rendered 1:00:00 label, monotonic controls,
privacy, muted playback, bounded navigation and whole-session Escape. Reviewed
.cache/screenshots/presenter-one-hour-timer.png: complete hour text, play icon and
Reset timer fit without overlap/truncation. These are generated notes, not user data.

The first light reveal log includes one `corrupted double-linked list` message
AFTER its success marker, although the application child exited0. Its originating
subprocess is not established. The dark reveal and presenter runs have no such
message. Retain that evidence; do not infer a production fix from an isolated
shutdown diagnostic. A fresh light reveal repeat is pending below.

The Help wording update is compiled via src/help.rs, so after all native children
ended, rerun full offline tests/build to refresh that bundled guide. UI behavior
code stays identical to the frozen native batch; record refreshed build and repeat
results below. Updated local documentation links resolve; git diff --check passes.
Local v1.3.0 tag lookup was absent in this checkout; read-only `git ls-remote origin
refs/heads/main 'refs/tags/*1.3.0*'` confirms published tag26659ddfae… and remote
main1dfdb28c… unchanged. No tags were fetched, created, moved or published.


Final observed results: .cache/v14-last-polish-final-tests.log contains 114 passed,
zero failed and no compiler warnings/errors. The final build passed warning-free
(.cache/v14-last-polish-final-build.log); it reuses the binary built by cargo test.
The refreshed executable SHA256 is
0efe3f0b958ee9f8c31f1ea8f792ea89d44baa3baf6d431616e21f84aecc7379.
Fresh light reveal repeat printed 1.4 APPEARANCES CHECK PASSED, application and
collector exited0, and no allocator/GTK warning appears in its log. Hash stayed
unchanged before/after; see .cache/v14-last-polish-repeat-result.json and
.cache/v14-last-polish-reveal-light-repeat.log. The earlier isolated shutdown
message did not reproduce; its source is unestablished and no speculative
production workaround was added. All six native runs' application exits were0.

Final review: documentation links and git diff --check pass. No dependency,
manifest, sandbox, icon, user asset or project-format changes. Installed/published
1.3.0 is preserved. Normal focused commit/push to origin/main follows under the
standing authorization; no tag, release, installation or 1.5 implementation.
Stop for physical user acceptance, not a claim that 1.4 is accepted/released.

Testing: close/reopen `/home/sawyer-greaves/repos/Lectern/target/debug/lectern`
to use this new development build. In a disposable project, add two text objects
and a muted video, assign all three, remove/reassign a step and try Apply/Cancel/
Undo. Check matching accent-colored boxes/projections at different pane widths,
thicker dashed snaps and Alt bypass. Present and try play/pause/resume/reset
icons and their tooltips. The hour boundary and eight-hour timing simulation
already passed without waiting an hour. See docs/APPEARANCES.md and
PRESENTER.md for broader acceptance/recovery. Keep originals and report an exact
step/log if anything differs; no installation or new download is needed.


## 2026-11-24 — 1.4 accepted; 1.5 owned assets and editable ZIP invoked

User accepted the final 1.4 checkpoint a1794dc (clean starting main) and requested
1.5. Answered the material ZIP ambiguity: editable Lectern project with assets;
existing Export HTML must continue embedding its assets through the existing
button. Further clarification: backward compatibility is optional for ALL 1.x
versions. No compatibility rewrite/migration work was added. Unsupported/invalid
Open still preserves original files. Implementation/normal commit/push continues;
stop for user testing, no install/release/tag/new downloads/integrations or 1.6.

Explained intended files before edits: model/source resolution/history/project I/O,
clipboard handling, new portable module, native controls, tests/diagnostics,
version metadata and guides/spec/notes. Added a small private-output mode to the
existing atomic export destination helper because editable ZIPs include notes;
HTML/PDF retain their prior output behavior. Cargo.toml/Cargo.lock now identify
1.5.0; no dependency additions or version changes. Schema11 adds owned source
paths directly under assets/owned/, distinguished from existing live project and
external links. Existing asset IDs/sharing, object identities/geometry/style,
branding, notes and reveal groups are preserved by source-copy operations.

Selected-media Make project copy copies both HTML and companion together;
Make project copies of all assets also includes the logo. Confirmations explain
shared references, retained originals and Undo/Redo. Unsaved documents must Save
first; cancelling confirmation/Save keeps links unchanged. All inputs are bounded
and validated before writing files/applying one atomic history operation.
Unique owned names avoid basename collisions, files are never overwritten, and
Undo retains copied files for Redo. No asset garbage collection/deletion. Write
failures can leave unreferenced copies; document state and originals stay intact.
Save As copies current AND history-owned files, while relative live links still
externalize toward originals. Same-project clipboard reuses assets; cross-project
clipboard stays explicitly linked to source-project files until Make project copy.

Portable ZIP freezes current editable data plus every referenced source (including
video, HTML/companion and logo), prunes unused asset metadata and rewrites packaged
sources to generated owned paths. It changes neither current links nor document
history. ZIP includes private notes, stated in picker and README; owner-only file
permissions. Standard ZIP32 STORE members, no new crate or archive executable.
Extract externally then Open its ordinary Lectern project folder. Font files are
not bundled/installed. Self-contained HTML rules and existing isolated interaction
remain; no dependency crawling/download. Source-copy/ZIP budget256MiB, existing
32MiB static/HTML and512MiB video limits, 8MiB deck limit. ZIP output cannot replace
sources, project data or the asset/history store; freeze failures preserve previous
output. Existing HTML still embeds assets/fonts and excludes private notes; static
PDF and accepted reveal behavior stay intact.

Observed checks so far:
- Offline dev/cargo.sh test --locked iterations compiled/passed existing + new
  tests. Early native/test source imports produced unused-import warnings; removed
  those imports explicitly. .cache/v15-ready-tests.log passes all123 Rust cases
  with no compiler warnings/errors. .cache/v15-ready-build.log passed warning-free.
- Tightened owned path validation to require a real third filename component
  (reject trailing slash/dot). Focused final `bash dev/cargo.sh test --locked
  --test portable` passed all9 cases warning-free, .cache/v15-portable-final-tests.log.
  Coverage includes all supported source formats byte-for-byte, shared IDs,
  original changes/unavailability, exact Undo/Redo, persistence, Save As/history,
  cross-project clipboard link semantics, invalid/missing/oversize sources,
  malformed/duplicate source operations, parent symlinks, collisions, revision and
  invalid-deck rejection before writes, archive destination protection and prior
  output preservation. ZIPs can freeze accessible linked media before first Save.
- Five exact direct node dev/tests/{geometry,appearances,inline-editor,math,
  interactive}.test.cjs checks passed all23 cases, .cache/v15-js-*.log.
- Python stdlib zipfile independently passed ZIP CRC, member names, relative owned
  references, editable-deck equality except source paths, SHA256 source-byte checks
  and extraction. First host-side comparison assumed the container's /workspace
  alias existed on the host; fixed only the test fixture-path mapping. The same
  archive then passed unchanged, .cache/v15-package-test-e5acde99-1dd3-4f22-87b4-53c5ef078622/portable.zip.
- Updated guide links resolve; git diff --check passes. Selected user SVG remains
  65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
  Read-only installed Flatpak commit unchanged:
  5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.

Native commands use GDK_BACKEND=x11 G_DEBUG=fatal-criticals
LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light/dark
LECTERN_VERIFY_1_5=1 ./target/debug/lectern; existing reveal regression uses
LECTERN_VERIFY_1_4=1. Generated fixtures only, cloned source bytes, muted media,
app-only captures and existing offline desktop connection. No rebuild may overlap
a native run. Expected: 1.5 PORTABLE PROJECT CHECK PASSED with an extracted
fresh-process child success, and 1.4 APPEARANCES CHECK PASSED. Keep failures/logs;
fix reported causes, rebuild offline, repeat affected checks. No installation,
network download, audio/hardware/printer test or expanded permission is needed.

First native light run failed before copying: Unexpected dialog: Select an object
with linked sources. Its pending message dialog kept the failed app alive; stopped
only the exact /proc exe with LECTERN_VERIFY_1_5=1 using SIGTERM. Collector recorded
exit-15 in .cache/v15-native-results.json, NOT a pass. Initial frozen binary SHA256
ece2ebf05fc029b7df0135a0b34d078af10008c2d16a3d70fe6ca24595ef7c66 stayed unchanged.
Inspection found preview readiness precedes a delayed selection-restoration
callback; the synthetic signal can be emitted before a physically available
control is ready. Added stable native readiness/selection assertions and progress
markers, and modal cleanup on diagnostic failure, without a speculative production
selection change. Rebuild .cache/v15-native-ready-build.log passed warning-free.
A focused native repeat is in progress; results/any further findings follow below.


### 1.5 final observed validation and testing gate

The focused native repeat passed without any production selection change. Both
light AND dark suites exercised real Make project copy confirmations/Cancel,
selected HTML+preview and shared-logo references, exact Undo/Redo, collect-all,
owned/linked status/control sensitivity, ZIP history exclusion and byte-preserving
source detachment. Their generated originals were renamed unavailable before
packaging/reopen checks. Independent Python verified archive CRCs, safe member
names, SHA256 source equality and editable data; fresh native children reopened
the extracted owned project, decoded its assets, exported embedded HTML and
presented it without notes leakage. Both child checks printed 1.5 EXTRACTED REOPEN
CHECK PASSED and returned0. Existing full native reveal/HTML/muted-video/PDF/static
regression printed 1.4 APPEARANCES CHECK PASSED and returned0.

Final functional logs: .cache/v15-native-{light-retry,dark,reveal-regression}.log;
results .cache/v15-native-final-results.json. All3 application exits0, collector
exit0, no final native warnings/criticals/allocator messages. Frozen executable
SHA256 a0c1ca93d50a9b5b8aa7d39d8e9a068b7f7d0f396fe4ecaac2483837bcf236b5
unchanged throughout. Light fixture .cache/v15-portable-ad5c1832-3d7d-4941-8f2f-5ea5e60d6418;
dark .cache/v15-portable-eea5f8b0-cd7b-41dd-805e-71f9801c0c34. Each retains
zip-verify.log, fresh-reopen.log, portable.zip, detached.zip, extracted project and
embedded portable.html. Original generated source folders remain unavailable.

The upper-inspector captures did not show the new source controls below the
scroll area, so added a focused diagnostic-only capture branch (no production
changes). After all functional children ended, rebuilt warning-free in
.cache/v15-source-controls-build.log. New opt-in LECTERN_VERIFY_1_5_CAPTURE=1
with existing native flags scrolls the real inspector, checks Make-copy bounds
at two panel widths, captures Linked/enabled and Project copy/disabled states,
and invokes the existing Source details popover. Both light/dark runs printed
1.5 SOURCE CONTROLS CHECK PASSED and exited0; wrapper0, no warnings/criticals.
.cache/v15-source-controls-results.json records unchanged final executable SHA256
49fb04e2e697694aa202ce04ff430b3d46d9c10c4416b963c7a7bf3c2d342760.
Reviewed screenshots/v15-linked-dark.png and v15-owned-light-narrow.png: source
status and copy/relink/interact controls fit fully within the viewport; enabled
and disabled states are visible. The GTK editor-window capture does not render
the separate mapped popover, so do not claim visual popover placement acceptance
from v15-source-details-* alone; real hover/popover/picker input remains manual.

All123 full Rust cases and23 JS cases passed; final9 portability cases passed
after the final production owned-path validation change. Later Rust edits only
strengthened the new native diagnostic's readiness/failure cleanup and added
source-control captures; final binary builds warning-free. No test failure was
relabeled a pass. The initial native failure/termination remains in its own log
and results; final focused repeats demonstrate the corrected check synchronization.

Final review: updated local guide links resolve; git diff --check passes.
Cargo.lock diff changes only Lectern's own version; no new dependencies/tools.
Icon and Flatpak manifest unchanged. Read-only remote main is a1794dc069… and
published v1.3.0 tag remains26659ddfae… before normal checkpoint/push. Installed
Flatpak commit and selected SVG SHA256 remain the exact identities above.
No install, publication, tag, sandbox/system change, new integration, source-file
deletion or 1.6 work. Commit/push normal main under standing authorization.

Ready for USER TESTING, not declared accepted/released. Freshly launch
`/home/sawyer-greaves/repos/Lectern/target/debug/lectern` and follow the four
exercises in docs/PORTABLE_PROJECTS.md using disposable projects. In particular,
use real Save/Save As/ZIP file pickers, cancel unsaved-save flows, inspect source
details/hover state and test Undo/Redo across Save As. Extract ZIP elsewhere with
original test sources unavailable, then edit/save/reopen and explicitly play
muted media/interact with HTML. ZIP includes private notes; standalone HTML does
not. Retain originals because ALL1.x backward compatibility is optional. On
failure preserve the exact fixture/log, fix source/storage or choose a fresh
destination and retry with existing offline tools; no installation/download or
expanded filesystem permission is required. Stop for testing here.


## 2026-11-24 — 1.5 testing refinements and GitHub publication request

Starting main19e4eaa was clean. User requested flat ZIP extraction layout, bottom
thumbnail reorder arrows, HTML reveal-and-interact, snap colors contrasting with
GNOME accents, a first-ever launch demo, and planning-only1.6 preferences.
Explained intended files before editing. User later explicitly said to continue
and make this a GitHub release once finished. Updated AGENTS/SPEC58/packaging docs:
1.5.0 publication is authorized after checks; NO installed-app replacement or
1.6 code. All 1.x compatibility remains optional. Preserve prior tags/releases,
selected icon/source assets, sandbox and offline/native/muted limits.

ZIP now has deck.json/README.txt/assets directly at archive root; the picker
retains the presentation title as its suggested filename. Extract into a same-named
folder and Open it; no extra Lectern project wrapper and no direct ZIP editing.
Python verifier and fresh-process archive diagnostics now load the extracted root.
Reorder arrows are fixed after the thumbnail viewport, with existing sensitivity,
ordering, selected-slide handling and exact Undo retained.

Schema12 adds HTML-only interact:boolean to reveal references. Assign reveal order
shows Reveal or Reveal and interact for HTML, keeping video play separate. On a
configured forward reveal, the existing opaque offline iframe opens inside its
object frame. No new capabilities/network/downloads. Close interaction, child
Escape, navigation/re-entry/jumps and exit dispose it. Ordinary Reveal, static
editor/thumb/next/PDF and backward/jump entry never execute HTML. Native Escape
still exits the whole session with iframe focus. New frames do not steal console
focus. A hover/focus edge Close action remains keyboard accessible.

Snap dashes now choose orange/blue by RGB separation from the active GNOME accent,
retaining3px dashes versus2px solid boxes/projections, plus5px white outline for
background contrast and the existing ruler-label mask. Native accent notifications
update both variables; no document operation/history or geometry changes.

startup::prepare opens the editable demo once for a new profile and writes a
version-independent private marker. Existing Lectern data counts as prior use;
normal returning startup and New remain blank. Cold explicit-file Open wins and
records use without preparing a demo. Normal profile data uses existing app-data
root; all agent first-launch tests use isolated .cache roots. Older use without
any persisted Lectern data cannot be inferred, as documented; it may show the demo
once. No history/personal-file scanning. Demo sharing-page prose now covers owned
assets and ZIP/private notes. Sources remain preserved, content-addressed files.

1.6 preferences recorded ONLY in SPEC57/ROADMAP: import/export/create/delete custom
themes AND templates; visual template canvas placing optional built-in components
(logo, department, institution, roadmap, section indicator, slide number, and
reasonable additional built-ins), no custom-component system, preview using the
current theme, and no compatibility requirement. No1.6 implementation/dependency.

Observed source checks:
- bash dev/cargo.sh test --locked passed128 Rust cases warning-free in
  .cache/v15-refinements-final-tests.log; five exact node dev/tests/{geometry,
  appearances,inline-editor,math,interactive}.test.cjs passed25 cases, logs
  .cache/v15-refined-js-*.log. New startup tests cover demo-once, file priority,
  existing profile preservation and invalid profile paths; reveal tests cover
  HTML-only validation, persistence, duplicate IDs/flags and exact Undo/Redo.
- Offline native build passed warning-free. Final diagnostic build log
  .cache/v15r-handshake-build.log. No dependency/library install or download.
- Independent Python zipfile CRC/member/byte/extraction check passed with root
  deck.json in .cache/v15-package-test-01792e83-7d3f-4dcc-8ca6-eef5f468c4dc.
  Native portable suite also passed root extraction/fresh-process Open and embedded
  HTML after generated originals became unavailable.
- Initial native refinement run failed Unexpected HTML activation, application
  exit1 recorded in .cache/v15r-native-results.json (not a pass). Added stage
  diagnostics and waited for the iframe's actual loaded/security handshake before
  sending synthetic child Escape to a re-created iframe. No production cleanup
  code changed. Light/dark repeats then passed all frame/security/cleanup checks.

Final functional batch: .cache/v15r-{html-light-retry,html-dark,portable,canvas-light,
canvas-dark,reveal}.log all have passing markers and application exit0 recorded
in .cache/v15r-final-native-results.json. Frozen executable SHA256
58f4e031e7e1673e278c319d8746382b96fa0207e8150deac43d56d2af8a80dc unchanged across
all6 runs. A later collector poll returned Unknown process id after the process
had completed; individual recorded exits/markers/hashes are the evidence, not an
inferred wrapper exit. Native HTML checks cover real action draft/history/save,
frame bounds, opaque sandbox, denied parent/bridge/storage/network/file/popup
access, child Close/Escape, backward/jump/next cleanup, static next preview,
whole-session native Escape, standalone HTML parity, static PDF and unchanged
editor state. Footer reorder/undo passed. Canvas checks retain label clearance at
multiple window/panel widths, reference/default/Alt snapping, cancellation/history
and stable creation status; simulated orange accent produces blue snap lines with
white outline, then actual GNOME accent is restored without changing OS settings.
Existing grouped-video/reveal/export regression passed. Native checks are synthetic
and muted, not claims of physical hardware or actual recipient portal acceptance.

First-launch native suite passed first demo, second blank and cold CLI file-open
priority (real GApplication Open handler), each application exit0. Results/logs in
.cache/v15-first-launch-21d77a9e82c3. New inside first demo stayed blank. Profiles
were isolated under that folder; user profile was not reset/touched. Hash above
unchanged. Reviewed actual first-launch demo capture, dark reveal-action draft
and native in-frame HTML capture. All controls fit; bottom reorder footer remains
visible with a scrolling10-slide demo. Reviewed orange/blue guide coverage in
native test output; color/window screenshots remain under .cache/v13-canvas-*.

AppStream updated to stable1.5.0 dated2026-11-24, preserving existing published
1.3.0/1.0.1 entries. appstreamcli validate --no-net --pedantic passed, only the
existing uppercase-ID suggestion. README/release guide/current authorizations
now describe release publication without installation. Tools/SDK inventory and
gh release list read succeeded: existing latest1.3.0, no1.5.0 release; existing
GNOME Platform/SDK51 and Rust26.08 commits exactly match prior release inputs.
Package preparation/build/source/bundle/API-digest checks and publication follow.
Use a fresh unregistered export repository so the installed origin cannot move.


## 2026-11-24 — v1.5.0 GitHub release published; no installation

Validated feature/release source committed and pushed as
9f58ce1c78fb9383ba46b90706013dff55c81972. New1.6 roadmap wording arrived as
concurrent user edits after the source freeze. Left those working-file edits
untouched/unstaged. To verify the frozen release without taking over the draft,
materialized an exact git archive of9f58ce1 under .cache/v15-frozen-9f58ce1 and
ran that checkout's prepare.py --check against the prepared inputs. All source/
vendor/archive/notices hashes and pinned environment checks passed. This is
validation against the released commit, not a bypass or claim that the user's
currently edited roadmap equals the frozen copy. Release-source archive matches
the tag; later planning edits are not1.5 compiled changes.

Offline preparation095cbfbb9305 reused77 cached crates and existing Poppler inputs.
GNOME Platform51 commit2ec125d2f3248842418f8f25d95d9eb25409c9a932461fcb33bd18a331112663,
SDK51 commit7e690e58a3e96e81e1344139ef8906cee3cc28e56578a895e7bae91e37098020,
Rust26.08 commit14774cebefeaa23a41f088a9f8ad61e98c1a32f605a3aee655744d59fe414ebc
match1.3's inputs. No download/install occurred. Source IDs, exact user SVG and
unchanged finish-args were checked before build. Flatpak Builder command used
--sandbox --ccache --disable-rofiles-fuse --disable-download --jobs=2,
existing builder-state, fresh build-095cbfbb9305 and NEW UNREGISTERED export repo
repo-v150-095cbfbb9305. Installed origin/local old release repo stayed untouched.

Build passed; .cache/flatpak/build-095cbfbb9305.log. Rust release compilation
finished in2m09s with no Rust warnings. Two existing upstream Poppler warnings
about clang diagnostic pragmas remain; no build failure. Export commit:
fabdd4f9fc47b3278271d4e0489475167f8c9f0074d3528285fc6415d448090d.
The actual packaged ELF ran --check-project on schema12 under GNOME Platform51
using flatpak build --runtime --readonly with network/IPC, all desktop sockets,
host/home access and devices removed, exposing only a generated project read-only.
Observed Valid project: schema12; 1slides; 0elements, exit0; log
.cache/v15-release-platform-check.log. This is uninstalled runtime/ABI/data
validation, NOT installed-app, real portal-picker or physical hardware acceptance.

Packaged identity/AppStream1.5.0 and sandbox Context matched expectations; Context
exactly equals installed1.3.0. Embedded GResource and launcher SVG hash match
65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74. Extracted
embedded export.js, stage.js and stage.css match the exact prepared source bytes.
Evidence .cache/v15-release-package-checks.json and v15-release-resource.gresource.

flatpak build-bundle succeeded from the new export repo. Bundle SHA256:
ace4ec9eb034ee9c44cb7b8a080eacb2a94a6be5d8c3aaa44a2646ea329d3852.
Independently imported the actual bundle into another unregistered verification
repo, ran ostree fsck (342objects, no errors), verified exact commit and executable
bytes against the runtime-checked build. No Flatpak installation/update. Logs
.cache/v15-release-bundle{,-verify}.log. Matching source helper verified every
prepared source/vendor/archive hash, licenses/notices and absence of unsafe links/
private preparation metadata, against the frozen Git commit. dist/v1.5.0 contains
Flatpak,21MiB matching source archive, BUILD-INFO, INSTALL, RELEASE-NOTES and
SHA256SUMS. All5 checksum entries passed; no prior release asset was overwritten.

GitHub draft created at exact source9f58ce1 with six explicit assets. Authenticated
API readback verified target SHA, draft state, names/sizes/uploaded state and each
GitHub SHA256 digest against local bytes, including the checksums file. Then:
`gh release edit v1.5.0 --repo sawyer-greaves/Lectern --draft=false
--prerelease=false --latest` succeeded. Public Latest API confirms v1.5.0 is
non-draft/non-prerelease with all six verified assets. Published URL:
https://github.com/sawyer-greaves/Lectern/releases/tag/v1.5.0

Remote tagv1.5.0 exactly matches9f58ce1c78fb9383ba46b90706013dff55c81972.
Prior v1.3.0 tag remains26659ddfae791015b015cb9c8d564a58f6730b2c. Rechecked all
public asset digests after publication. Evidence .cache/v15-github-{draft-verified,
public-release}.json. No prior release/tag was edited or removed. Actual installed
app remains commit5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d,
version1.3.0. The development build remains available separately. No1.6 code,
software/runtime installation, new remote, signing key, sandbox expansion or
Flathub publication. User's uncommitted ROADMAP draft remains theirs.

Additional reproducible native commands (existing offline build, generated/muted
fixtures, no concurrent rebuild):
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1
LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_5_REFINEMENTS=1 ./target/debug/lectern`
(repeat dark); expect 1.5 REFINEMENTS CHECK PASSED. Existing1.5 ownership/ZIP uses
LECTERN_VERIFY_1_5=1; canvas/accent uses LECTERN_VERIFY_1_3=1; grouped video uses
LECTERN_VERIFY_1_4=1. First-launch checks additionally use
LECTERN_VERIFY_FIRST_LAUNCH=1, a NEW absolute LECTERN_VERIFY_STARTUP_ROOT under
.cache and LECTERN_VERIFY_FIRST_EXPECT=demo (then blank on the same profile).
For cold file-open priority use a fresh root, EXPECT=file and a generated project
named Requested presentation as the CLI file argument. Never point those profile
checks at user data. Preserve failed logs/fixtures and rebuild/retry only after
fixing their reported cause. No additional download/install/permission required.

Release publication is complete under the user's request. Recipients can choose
whether to install and should run actual picker/portal/muted-media/hardware checks
with disposable copies; release docs distinguish those manual checks from observed
automation. All1.x compatibility is optional. Stop here: next1.6 preferences remain
planning only. An audit-only commit/push follows, without staging the roadmap draft.

## 2026-11-24 — 1.6 invoked: native theme and visual template authoring

The user accepted 1.5 and requested starting 1.6 with their working ROADMAP edits.
Initial status contained only that user-modified docs/ROADMAP.md. Read SPEC,
AGENTS, latest notes and the updated R07/R06 preferences before editing. Explained
file/model/UI/library/render/test/docs plan. Preserved their new divider,
bundled-copy editing, representative-theme-preview and ask-before-extra-component
preferences. SPEC 59/AGENTS now authorize implementation/check/documentation/
normal commit/push, then testing; no 1.6 tag/publication/install is authorized.
Installed 1.3.0, published 1.5.0 and all earlier releases/assets stay unchanged.
No dependency, download, host integration, source asset or sandbox change.

Implementation:
- Full-size native AdwDialog theme/template draft editors, existing native color
  and font controls, twelve colors/four text defaults with font inheritance.
  Real Stage representative preview uses the current template/theme and applied
  logo; sample branding fills empty preview fields only. All color roles have a
  preview legend. Save draft returns to the selector; parent Apply embeds and
  remembers custom revisions as one document operation. Originals stay immutable.
- Template v2 typed placements for exactly seven approved kinds; independent
  optional components, all-off valid, selected canvas drag/corner resize and
  numeric geometry, role/font choices, content bounds and future object defaults.
  Existing content does not move/resize. Derived logos/sections/roadmaps/numbering
  use the normal native/HTML/PDF renderer. No arbitrary component/script system.
- New/Edit/Import/Export/Delete from library controls. JSON export uses existing
  revision-checked atomic Destination I/O. Confirmed immediate library deletion
  is separate from document history/Cancel, preserves embedded project copies,
  and checks reviewed definitions under the writer lock. Built-in deletion is
  disabled; Apply can remember an embedded revision again. Preview-only design
  catalogs can exceed project count limits; actual draft/project/library limits
  are checked at their existing validated boundaries.
- Stage editorRender now refreshes validated article CSS and relevant metadata
  along with children. Previously it retained old theme colors on live updates.
  It refits viewport geometry after copying styles. Existing media isolation,
  native appearance/accent and canvas/selection behavior remain unchanged.
- Version 1.6.0 source/lock package version, dedicated DESIGN_EDITOR guide, bundled
  Help/customization/README/ROADMAP updates. No release metadata/tag/artifact change.

Observed checks and corrections so far:
- Initial full baseline run: all 128 pre-existing Rust tests passed. New native
  diagnostic first failed compile because verification::directory returns an I/O
  error; mapped it to the diagnostic String error. Corrected two new unit test
  fixture expectations: preview intentionally substitutes empty branding, and
  offline container exports need available DejaVu fonts, not host Adwaita Sans.
  The subsequent complete suite passed 135 Rust tests; log .cache/v16-rust-tests.log.
- JavaScript: node --test dev/tests/{geometry,appearances,inline-editor,math,
  interactive}.test.cjs passed (25 contained tests, five files); log
  .cache/v16-js-tests.log. No package installation/download.
- cargo fmt was absent in the development image (no such command). Used the
  already installed pinned Rust SDK extension's bin/rustfmt 1.9.0 directly, with
  --edition 2024 --config skip_children=true on new Rust files only. No formatter
  installation or broad existing-source formatting.
- First native run found stale theme preview CSS (theme preview paper error),
  fixed in the shared refresh path above. That diagnostic initially retained an
  open draft after failing; identified exact diagnostic PID 1408522 with pgrep
  -a -x lectern and terminated only that process. Existing user Lectern process
  1408392 was preserved. Diagnostic cleanup now force-closes its own dialogs.
- Next native run caught the narrow AlertDialog cap: 82x46 preview, Canvas drag
  misaligned; retained .cache/v16-native-light-layout-failure.log. Replaced only
  authoring editors with proper full-size AdwDialog + HeaderBar, retaining small
  settings/confirmation dialogs. Both subsequent light and dark native suites
  passed exit0: .cache/v16-native-{light,dark}-initial-pass.log. App-only captures
  v16-theme-editor.png and v16-template-editor.png were viewed: usable controls,
  complete readable preview, overlay aligned to the paper at native window size.
  Fixture projects/HTML/PDF in .cache/v16-native-8d7a93f3-8a31-4a4d-b6b2-b7b3e0d9a92d
  and .cache/v16-native-c5c2d232-1a87-45c5-82c2-438fffbc2b4d.
- Expanded native diagnostic to smaller window, overlapping selected resize
  handle priority, canceled/confirmed library deletion and re-remembering an
  embedded design. Selected handles now win intersections and widget callbacks
  use weak references where needed to avoid retaining closed editor controls.
  Final full Rust/native/regression checks follow below; not yet claimed passed.

Reproduce using existing inputs: bash dev/cargo.sh test --locked (expect no
failures), bash dev/cargo.sh build --locked, then the DESIGN_EDITOR.md native
command in light and dark (expect 1.6 DESIGN CHECK PASSED/exit0). Existing canvas
regression uses LECTERN_VERIFY_1_3=1 in place of _1_6. Preserve failures, fix their
specific cause and rebuild/retry; no download/install/sandbox expansion is a
troubleshooting step. Real chooser/physical-pointer/manual visual acceptance is
still the user's testing gate, described in DESIGN_EDITOR.md.

### 1.6 final observed validation and testing gate

- Final complete Rust suite passed 135 tests, zero failed, including seven new
  authoring tests; .cache/v16-rust-tests-final.log. Final offline working build
  passed; .cache/v16-build-final.log (no Rust warnings). dev/cargo.sh retained
  its rootless, --network=none, cap-drop=all/no-new-privileges, project-only bind
  and read-only .git mount; no dependencies or versions except this package's
  source 1.6.0 changed.
- Individually ran node dev/tests/geometry.test.cjs (8), appearances (2),
  inline-editor (8), math (5), interactive (2), all exit0/zero failed, total25;
  .cache/v16-js-{geometry,appearances,inline-editor,math,interactive}.log. The
  earlier combined --test invocation reported only five file-level successes;
  individual logs are the observed per-test count evidence.
- Final native matrix returned exit0 for design-light, design-dark, canvas and
  html-reveals; .cache/v16-final-native-results.json and the four corresponding
  .cache/v16-final-*.log files. Both 1.6 runs cover valid/invalid drafts, real live
  CSS, component library, drag, overlapping-handle resize, 1050x700 vs1280x800
  window layout, Apply/Cancel, exact history, remembering, saved reopen,
  confirmed/canceled deletion, embedded definitions/re-remembering and disabled
  bundled deletion. Approved generated/muted canvas1.3 pointer/history/appearance
  and HTML1.5 reveal/interaction/sandbox/whole-session Escape/static exports also
  passed against the final build. No physical sound/camera/mic/printer check.
- Viewed full-size light captures and final dark/smaller template capture:
  .cache/screenshots/v16-{theme,template}-editor-{light,dark}.png. Forms scroll,
  complete slide and tick labels remain visible, canvas outline/handles align
  with the rendered component. No old-user window was closed or profile reset.
- Final representative projects/HTML/PDF:
  .cache/v16-native-bccc936d-87fe-46af-aca2-5cdbd0a9b2c0 (light),
  .cache/v16-native-4b726039-73f5-46e5-b94f-844030d435ae (dark).
  pdfinfo: 3 pages, 960x540pt, no JavaScript/forms. pdftoppm rendered page1;
  five Type3 glyph bounding-box warnings, exit0. Viewed .cache/v16-export-page.png:
  content/math/derived roadmap/numbering present, no draft handles/area outlines.
  No claim of physical printer, recipient-font or manual chooser acceptance.
- Exact selected SVG hash remains65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
  flatpak info --user --show-commit io.github.sawyer_greaves.Lectern confirms
  installed1.3.0 commit5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.
  Local v1.5.0 tag is absent (GitHub created it remotely); read-only git ls-remote
  origin refs/tags/v1.5.0 confirms unchanged9f58ce1c78fb9383ba46b90706013dff55c81972.
  No fetch/tag rewrite, installation, package/release publication or asset edit.
- git diff --check passed. All user ROADMAP preferences retained. Normal focused
  commit/push follows. Stop for the user's real manual acceptance described in
  docs/DESIGN_EDITOR.md; no further milestone work, installation or publication.

For manual testing close any older development window, then run
./target/debug/lectern from the repository. Defaults → Theme / Template provides
the new controls. The installed stable app has a separate identity and remains
unchanged. Failed checks should be reported with the step and retained fixture;
no dependency download or permission expansion is an automatic remedy.

## 2026-11-24 — 1.6 user testing refinements

User requested Save naming, friendly selector names, removal of redundant theme
legend, focus-only numeric wheel/blank-click blur, faithful copies, contextual
component fields with justification/surface colors, and suggestions for additional
components before approving any. Initial Git status was clean at9e5f45f. Read
AGENTS/SPEC/latest notes and the existing authoring/render/focus paths. Explained
intended model/conversion/renderer/UI/check/docs changes before edits. SPEC60 and
AGENTS record this refinement checkpoint, not a release/install request.

Implementation:
- Save replaces Save draft; editor remains staged until parent Apply. Friendly
  selector labels on both initial/import and new/edit refresh paths, with short
  ordinal suffixes for duplicate names; internal immutable IDs remain unchanged.
- Removed the redundant palette legend. All swatches/styles stay in the form.
- All design spin fields reuse inspector::focus_only_scroll, including collapsed
  settings. Blank clicks across editor toolbar/body clear root focus. Numeric
  focus enables GTK's own wheel handling; unfocused events pass to the scroller.
- Properties follow selected components. Applicable geometry, justification,
  vertical alignment, font, foreground and optional background controls are shown;
  logo typography/color/justification controls are hidden. Content area/new-object
  settings are separate and collapsed. Role/fixed-color draft chrome remains in
  sync, without document operations. Blank canvas clears component selection.
- Added validated placement alignment, surfaces, font weight/tracking and source
  Academic edge styling. Copies of grouped layouts read the actual trusted offline
  renderer after fonts settle; validate/store measured geometry/typography. Preserve
  original built-in IDs until that measurement rather than preconverting Academic.
  Classic roadmap classes/styles preserve segment widths, borders, active surface,
  past/current/future colors. Normal derived text, portable definitions and existing
  slide objects remain independent. No arbitrary CSS/scripts or new components.
- Diagnostic library gets a fresh private .cache subdirectory per1.6 run, preventing
  repeated test revisions from filling the bounded shared diagnostic catalog.
  Normal user library paths/semantics are unchanged. Source assets untouched.
- Suggested Presentation title and Date ONLY; both await approval, neither is
  implemented. Updated guide/Help/ROADMAP and authorization docs.

Observed intermediate checks/fixes (retained failures are not passes):
- Fixed E0069 after changing the contextual form builder to return its refresh
  closure; .cache/v16r-first-compile.log. A broad textual replacement initially
  put a visual-only roadmap variable in the legacy branch (E0425); restored that
  branch. Corrected a local delimiter mistake in the built-in edit route. Later
  build and test logs, not these intermediate attempts, are completion evidence.
- Complete intermediate Rust run passed136 tests, including friendly duplicate
  names, surface/alignment JSON/rendering, invalid paint/tracking and prior tests;
  .cache/v16r-rust.log. Final run follows below.
- First native input setup targeted a scrolled-out field (light-1), then observed
  doubled XTest motion coordinates (light-2/light-3). Guards stopped before sending
  clicks outside the intended target. Refocused/revealed the field, positioned it
  after blur, and use XWarpPointer for only the new click/wheel actions in the
  existing PID/title/point/focus-restricted X11 helper. Old actions stay unchanged;
  no display/settings/integration change. Python syntax check passed. Generated
  __pycache__ was moved under .cache, not included in source.
- Light-4 real unfocused wheel/focused wheel/blank click passed, but exact copy
  comparison caught Academic institution x86→131.1875: manager had converted the
  built-in before the editor's source measurement. Corrected that route.
- Light-5 exited0: real wheel/blur plus Academic AND Adwaita Clean Layout rendered
  copy comparisons passed. Comparisons include text glyph x/y, color, font size,
  weight/tracking and roadmap colors/borders/background/font/height/y, with .8
  reference-unit geometry tolerance. Log .cache/v16r-native-light-5.log. Added final
  native contextual justification/fixed surface and no-legend checks afterward;
  final light/dark runs are recorded separately below.

Commands for reproduction: bash dev/cargo.sh test --locked (expect136 passes),
bash dev/cargo.sh build --locked, then GDK_BACKEND=x11 G_DEBUG=fatal-criticals
LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_6=1
./target/debug/lectern (repeat dark; expect COPY FIDELITY PASSED twice and
1.6 DESIGN CHECK PASSED, exit0). These are generated, muted, app-only diagnostics
under .cache, not recipient/manual picker or physical-hardware acceptance.
Retain failures and fix their cause; no install/download/sandbox expansion is a
troubleshooting step. Final results, asset/install preservation and commit follow.

### 1.6 refinement final observed results

- Final complete offline Rust suite:136 passed, zero failed; no Rust warnings,
  .cache/v16r-rust-final.log. Working offline build passed without warnings,
  .cache/v16r-build-final.log. No Cargo dependency/version or build/sandbox change.
- Individual JS commands passed25 tests total: geometry8, appearances2,
  inline-editor8, math5, interactive2; .cache/v16r-js-*.log. New trusted measurement
  script passed node --check; restricted input helper passed Python syntax check.
- Final light AND dark native runs exited0, each with both source-copy fidelity
  comparisons and 1.6 DESIGN CHECK PASSED; .cache/v16r-native-results.json and
  .cache/v16r-native-{light,dark}-final.log. Checked actual unfocused wheel scrolling
  without value changes, focused wheel value changes, blank-click disabling of
  numeric wheel editing, contextual alignment and fixed background via real
  controls/live renderer, no theme legend, friendly names, source fidelity,
  history, Cancel, library lifecycle, Save/reopen and native HTML/PDF export.
  Existing generated/muted/app-only boundaries retained. No physical hardware,
  real recipient-font/chooser or user acceptance claim.
- Final fixtures: .cache/v16-native-46044719-4b6d-4cf5-9464-c2448b309c97 (light),
  .cache/v16-native-6bca000d-0e23-411c-8579-66dc1142c30f (dark). Viewed final light
  selected-component editor, dark theme editor (Save/no redundant grid), and
  dark copied Adwaita main stage; captures in .cache/screenshots/v16-*.png.
  Copy comparison checks .8 reference-unit geometric tolerance plus exact normal
  typography/colors/roadmap borders/active backgrounds, not a pixel-diff claim.
- Exact selected icon SHA256 remains65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
  Read-only Flatpak info again confirms installed stable1.3.0 commit
  5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.
  No icon/assets, packaging, Cargo inputs, installed app, tag or release edits.
- git diff --check passed. Normal commit/push follows, then stop for user testing.
  Extra Presentation title/Date components remain suggestions awaiting approval.
  No installation or release publication is authorized by this checkpoint.

## 2026-11-24 — Further 1.6 tweaks and follow-up preview work

Initial status clean at54f0c12. Read AGENTS/SPEC/latest notes and reviewed picker,
library, render, popup/focus and stage geometry code. Explained intended files
before editing. Preserve installed1.3.0, published1.5.0/older artifacts and user
assets; no install/release/tag, dependencies/downloads or sandbox expansion.

Authorized scope now includes all five initial tweaks plus follow-up ghosting,
resizable contrasting inspector, snapping, Title/Date. User confirmed Data meant
fixed Date; latest steering puts inspector RIGHT/preview LEFT. SPEC61/AGENTS and
guides record these superseding preferences. No other components added.

Implementation underway for this checkpoint:
- Destructive Delete in the New/Edit/Export row; bundled sensitivity retained.
- Preview fills available pane instead of using a paper-aspect frame around a
  stage that already reserves ruler padding; reuse 42px left/6px right stage
  spacing where width fits, with whole-paper fit at constrained heights.
- Custom Edit preserves name; unchanged name retains its identity, renaming or
  bundled sources fork. Explicit expected-before DesignChange replaces definitions
  under the existing advisory lock/atomic write, rejects stale edits, retains raw
  import conflict semantics and other decks' embedded appearance. Cancel/history
  remain document-aware. Pending edits/deletes retain reviewed baseline definitions.
- Removed layout/new-object-default controls, preserving stored defaults/data.
- Shared, app-owned native color chooser: monitor-bounded size, resizable window,
  selected-color sample outside scrolling content, live RGBA tooltip/preview.
  Cancel retains existing values. Only Lectern-owned chooser windows are handled.
- Resizable right GtkPaned inspector uses main inspector sidebar/backdrop colors;
  left preview has no thumbnail panel. Full dialog blank-click blur clears both
  AdwDialog focus tracking and GtkRoot focus, including after native choosers.
- Replaced native Cairo outline painting over WebKit with a complete-frame SVG
  overlay inside the same WebKit compositor as components. Live drag geometry
  applies there too, and later full renders retain latest positions. Input-only
  GTK layer retains hit tests/handles; no native painted-outline trail. Main
  rendering/export does not include preview aids. This targets reported ghosting;
  do not infer universal GPU/hardware acceptance from structural checks alone.
- Component snapping matches main chosen-anchor edge/center targets, six-screen-px
  tolerance, nine-point reference, on/off and Alt bypass. Preference/reference
  changes don't move data or create history. Numeric updates retain chosen anchor.
- Nine optional fixed kinds: approved Presentation title derives from deck.title;
  Date derives from bounded fixed presentation text in branding settings. Normal
  model/JSON/history/native/HTML/PDF pipeline; no live clock/custom component code.

Observed intermediate checks/failures:
- First color hook used GTK list_toplevels (Vec) rather than observable toplevels;
  corrected API after E0599/type inference errors, no dependency change. Fixed a
  new test fixture's required Rust Template.date initializer. Removed an unused
  native-canvas binding after switching rendering surfaces. Full intermediate
  Rust suite then passed140 tests, .cache/v16t-rust.log.
- New isolated native diagnostic covers chooser behavior from design/main
  inspector, same-name custom edits/rename/Cancel/exact history/library, destructive
  action row, removed fields, right-pane resizing/padding, approved components,
  repeated drag SVG/node stability, snap lines and no stale lines after drag.
- Native light-1/light-2 found stock chooser resizing back to484x310 despite
  default_size. Use bounded widget size requests and resizable mode, including
  GTK page-switch handling. Light-3/light-4 then passed the chooser live sample
  check at760x760 but exposed focus/input test setup after chooser closure.
  Logs .cache/v16t-native-light-{1,2,3,4}.log are failures, not completion evidence.
- Strict PID/title/pointer/focus guards prevented off-target input. Updated only
  new click/wheel helper paths to activate the verified app via the window manager
  and account for _GTK_FRAME_EXTENTS; old helper actions retained. No desktop
  settings, other-app window changes, new integration or permission grants.
  This is an app-only diagnostic coordinate/focus correction, not relaxed guards.
- All five JS files passed individually after stage preview changes (25 tests);
  .cache/v16t-js-*.log. node --check stage.js passed; Python helper syntax parsed
  with ast without generating tracked bytecode. Rustfmt used existing pinned SDK.

Remaining final observations, commands, captures and Git checkpoint follow below.
Manual pointer/GPU/color/recipient picker acceptance stays the user's testing gate;
no install/release is authorized by these refinements.

Native follow-up observations:
- Enlarged chooser now passes with a visible live sample/header; inspected its
  capture. Tuned final preferred/minimum size to680x560 within monitor bounds
  after seeing excessive blank space at760x760. Exact final dimensions are in
  final logs, not inferred from this intermediate capture.
- A right-side wheel target was outside the physical test viewport of the earlier
  oversized generated window; strict pointer guard stopped the action. Fit the
  generated test window to960x700 for actual input, then1050x700 for subsequent
  layout checks; no display settings changed. Native light-6 revealed an actual
  blank-blur issue: GtkPaned was treated as an input because it is focusable.
  Ignore non-input paned/scroller ancestors while clearing dialog/root focus.
- Native light-7 then passed the chooser and real unfocused/focused wheel plus
  blank-click checks, and reached generated HTML/PDF fixture creation. Further
  checks continue; this intermediate stage is not yet a full pass.

Latest user steering supersedes the intermediate color and header designs:
remove the extra header color sample; retain stock chooser width with only a
little extra height (460px maximum target, capped to monitor) for custom-editor
fit. No sample/widget injection remains. Use the exact shared graphical
rectangle/nine-point control, extend right inspector color through its own
header, and put neutral raised Save at that header's left. Refactored the
existing main reference widget into a shared constructor rather than recreating
its design. Pane headers use existing sidebar/view color tokens, no new theme.

Intermediate light-7 passed real wheel/blank blur, copy fidelity, and progressed
through the stable-ID update checks, but failed the second color chooser sizing
check (484x310); it retained a modal after failing. Identified only diagnostic
PID1466459 and terminated it, then added explicit chooser cleanup on diagnostic
failure. GTK may omit chooser transient parents, so the process-local GTK chooser
list handles those too; no other application's windows are available in that
model. Corrected diagnostic activation to GtkWidget.activate, avoiding a Rust
method gated behind a newer GTK feature. No feature/dependency/runtime expansion.

### 2026-11-24 — Presentation-specific background and template arrows

User confirmed backgrounds belong to the presentation. Intended files before
editing: model/operations, template branding UI, asset references/portability,
render/export/stage readiness, design preview and keyboard control, focused
Rust/native diagnostics and documentation. No new library/design image data.
Static validation and normal asset ownership/linking retained. Background covers
all slides; shared logo/object references protect asset cleanup. Canvas-only
unmodified key controller makes one-unit moves, bounded to paper, without snaps.
Initial helper command used unavailable `python`; reran using existing python3.
No install/download was needed. Initial offline test/build and final checks are
recorded below once observed; earlier failures remain in .cache logs.

Validation follow-up: first background export assertion failed because its blank
fixture selected Adwaita Sans, unavailable in the offline container (resolved to
DejaVu Sans). This is a fixture error, not an export success. Set only the test
fixture to installed DejaVu Sans; retain the real missing-font validation. Logs:
.cache/v16u-rust-final.log (failure), final-2 rerun below. All five JS test files
passed after image-readiness changes,25 tests (.cache/v16u-js-*.log). Normal build
passed (.cache/v16u-build.log); final build includes the background diagnostics.

Native light run .cache/v16u-native-light.log stopped under fatal-criticals at
GtkScrolledWindow child-parent assertion: the new branding scroller tried to
adopt fields already in AlertDialog. Corrected construction so kind0 fields go
straight into the scroller; other settings retain their original direct child.
This was a real UI construction failure, not a passing native run. Rebuild and
rerun both appearances before committing.

Corrected light suite .cache/v16u-native-light-2.log passed chooser/focus, design
save/export and both Academic/Adwaita fidelity checks, then reached its 240-second
harness deadline (exit124). This is incomplete, not a pass. Extend only the
harness deadline to600 seconds for final runs. Default physical input stays off;
light/dark processes use separate generated projects/libraries and app-only GTK
captures, so these programmatic suites can run independently.

Light/dark final runs both reached and passed the arrow callbacks, stable-ID
updates, both chooser scopes and nine-component exports. Background diagnostic
then attempted project::save into its earlier fixture with expected=None; existing
conflict protection correctly refused overwrite. Both logs therefore end in
failure, not final passes. Changed diagnostic to a fresh background-project
subfolder; preserve the original fixture. ZIP README now names Lectern1.6,
because backward compatibility is optional and new fields need this reader.

### Final observed 1.6 refinement validation (2026-11-24)

- `bash dev/cargo.sh test --locked` passed143 Rust tests after the fixture font
  fix: .cache/v16u-rust-final-2.log. After the final ZIP README wording, the
  focused `bash dev/cargo.sh test --locked --test portable --test templates
  --test design_authoring` passed28 tests: .cache/v16u-focused-final.log.
- `bash dev/cargo.sh build --locked` succeeded without warnings; final build
  .cache/v16u-build-final-3.log includes the fresh-folder diagnostic correction.
- `node --test dev/tests/{geometry,appearances,inline-editor,math,interactive}.test.cjs`
  was run once per file;25 passed, .cache/v16u-js-*.log. `node --check
  assets/stage/stage.js`, Python ast.parse of the input helper and `git diff
  --check` passed.
- Native command: `timeout 600s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals
  LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_6=1
  ./target/debug/lectern`, then the independent dark equivalent. Both exited0
  with DESIGN CHECK PASSED, .cache/v16u-native-{light,dark}-final-2.log. Covers
  compact426x460 choosers/no injected swatch/Cancel; focus-controller and blank
  blur callback; resize/header/Save/reference UI; faithful Academic/Adwaita
  copies; stable custom IDs/counts/cancel/undo/redo; nine components and exports;
  twenty drag frames, stable single-SVG guide nodes, snapping; exact arrows and
  modified-arrow bypass; background rendering/preview/export/remove/Undo.
  Physical wheel/pointer checks were NOT enabled in these final runs. Earlier
  physical light checks are recorded above; hardware/user acceptance remains.
- Main canvas regression `timeout 240s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals
  LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_3=1
  ./target/debug/lectern` exited0: .cache/v16u-canvas-light.log. Covers shared
  reference, ruler label geometry at multiple window/panel widths, snapping/
  Alt bypass, off-slide behavior/history and non-flickering new-slide status.
- Independent host Python zipfile checked CRCs, flat deck.json, owned background
  reference and original SVG bytes for both generated background ZIPs; extracted
  each into a fresh .cache/v16-background-recipient-* folder. Both passed actual
  `./target/debug/lectern --check-project <recipient>`. `pdfinfo` found3 pages in
  both background PDFs. Rendered light first page with `pdftoppm -f 1
  -singlefile -scale-to 1000 -png <background.pdf>
  .cache/screenshots/v16-background-export`; inspected image: source image fills
  behind authored content/derived components, expected cropping, no editor guides.
  Inspected light/dark native editor captures: contrasting right header/sidebar,
  raised neutral Save, shared reference diagram and compact preview spacing.
- `bash dev/verify-container.sh` passed: .cache/v16u-isolation.log. Reviewed actual
  mounts: projectrw/Gitro only host user data, rootless10001 identity, zero caps,
  no-new-privileges, no network. This applies to container, not desktop chat.
- Installed stable read-only `flatpak info --user --show-commit
  io.github.sawyer_greaves.Lectern` remains
  5e8e8edb7028f648e475388e13197c1a39392eaf010e344d192ae53c01c9d89d.
  `git ls-remote --tags origin refs/tags/v1.5.0` remains
  9f58ce1c78fb9383ba46b90706013dff55c81972. Selected source icon SHA256 remains
  65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
  No Cargo/dependency, packaging, source icon or release artifact changes.

Recovery: retain the failing log, correct its specific failure, rebuild with the
same offline command and rerun the affected suite; do not install/download or
expand the sandbox. Previous failure/timeout logs above are retained as failures.
Normal source checkpoint/push follows. Stop for user testing: real picker choices,
custom backgrounds/cropping/readability, physical dragging/nudging/wheel and GPU
trail acceptance. No1.6 release/tag/install or later work performed/authorized.

## 2026-11-25 — 1.7 citations and accepted-editor refinements

User accepted1.6 and authorized1.7, editor-local Undo/Redo, solid snap guides with
unchanged colors and clearer ZIP-opening behavior. Confirmed numbered default,
automatic linked-file refresh, and named citation styles such as APA/IEEE.
Explained intended files before edits. Using IEEE/APA7 common-entry formatting,
data-only bounded BibTeX parsing (strings/concatenation/crossrefs/nested fields),
existing asset ownership/watch/export machinery, cached validated metadata and
one optional derived References slide at the end. Authored \\cite source remains
editable; code/math/notes do not create citations. No new dependencies or downloads.

Initial `bash dev/cargo.sh check --locked` failed at a wrong new_element namespace
(the function lives in customization); corrected. check-2 passed, .cache/v17-check-2.log.
The first focused test build then caught incorrectly escaped Rust test-string
syntax; converted that generated test string to a raw string. These are failures,
not passing test evidence. Existing five JS files passed before adding new citation
token checks; expanded checks and native verification follow. Source assets,
installed stable app and published releases remain outside modification scope.

Focused citation/history checks passed11 tests (.cache/v17-focused-5.log). New
native suites passed citations/source watching/corrupt-source fallback, project
copy detachment, insertion, format/history, references toggling and HTML/PDF/ZIP
in both appearances, then failed a drag-redo assertion. The test expected x=.18
for a width=.84 title, beyond the template's on-slide limit x=.16; retained the
existing clamping policy and corrected the expected clamped position. Add the
actual coordinate to any future error. This was an incorrect fixture expectation,
not evidence to loosen geometry bounds. Logs .cache/v17-native-{light,dark}.log
are incomplete failures until rerun. Full Rust test build also found one legacy
View literal in tests/figures.rs missing the new optional bibliography cache field;
updated that constructor. No source assets were changed.

Full Rust suite passed156 tests (.cache/v17-rust-all-2.log). All six JS files then
ran directly with node,29 tests total (.cache/v17-js-*-final.log), including
citation UTF-16 offsets/code/math/escaping and recoverable/strict reference fitting.
Native light/dark -2 suites passed all1.7 checks and the main light canvas passed
solid3px snaps/5px halo with accent contrast and existing ruler/geometry/status
regressions. Both parallel1.7 logs also reported one preview-preparation timeout
before recovering; do not call these warning-free passes. Rerun serially with the
final UI to distinguish renderer contention from a reproducible issue.

Capture inspection found AdwAlertDialog still forced a narrow column despite
requested sizes. Switched this newly introduced form to existing AdwDialog /
ToolbarView APIs (no minimum-version/dependency bump),640px requested width,
header actions and a pinned reference preview. Short linked/copy filename status
retains the full path in its tooltip. Source-picker cancellation now restores
Insert sensitivity, and clearing/searching away a selection clears the preview.

The regular-dialog light suite exited0 cleanly (.cache/v17-native-light-3.log),
and its capture shows the list and pinned preview at a readable640px width. Dark
-3 passed assertions/exited0 but logged a recovered preview-preparation timeout.
The earlier parallel -2 processes eventually reported exit143 despite completed
assertions; retain those as non-clean runs, not final zero-exit evidence.

Final review added separate history boundaries for focus changes and drag start,
a restore guard and GTK-safe sensitivity updates (history borrows are released
before focus callbacks). Native checks now include focused Undo buttons and rapid
name/font edits. Added append_source tests so citation insertion after a completed
fence preserves it, while unfinished blocks return a useful error. These changes
need the final build/test/native runs below; do not infer a pass from earlier
binaries. No source-file bytes or document geometry are changed by preferences.

The native thumbnail path could await WebKit's fallback snapshot without a local
deadline while its outer preparer timed out. Bound that GioFuture to2s (the
existing GLib future_with_timeout drops/cancels it), and bound the readiness
callback to3s via its existing Gio Cancellable. Retain retry/outer bounds and add
indices/ready/busy state to any future timeout message. This is a targeted
response to the recovered preview-timeout logs, not a claim that the cause was
fully proven or that the new checks have passed yet. No new dependencies,
rendering privileges or background processes. Updated README source-version and
feature links; retain historical screenshots/release links unchanged.

Final157 Rust tests passed (.cache/v17-rust-final.log). The final rapid-history
light check passed/exited0 (.cache/v17-history-final.log), including immediate
field switches, focused Undo controls and a drag begun before the debounce tick.
Full final dark1.7 passed/exited0 without preview warnings
(.cache/v17-native-dark-final.log). Independent zipfile checks passed CRCs/flat
root, BibTeX ownership, matching2030 snapshot/source bytes, and actual fresh-process
recipient validation. Opening that generated ZIP directly returned extraction
instructions. HTML excluded uncited fields/private notes/source paths; PDF had4
pages. Inspected first/reference-page renders: visible citations, only2 cited
references, italic venue/book text, theme branding and no editor guides.

Legacy design-regression assertions all passed, but its process returned143
(.cache/v17-design-regression.log), so this is not recorded as a clean full run.
Instrument its own app-window counts and explicitly destroy its test-only GTK
color choosers after Cancel, then allow one main-loop turn before closing its
main window. This changes only diagnostic teardown, not normal chooser behavior;
recheck clean process exit rather than forcing application.quit.

### Final validation commands and testing gate (2026-11-25)

- `bash dev/cargo.sh test --locked`:157 Rust tests passed, zero failures
  (`.cache/v17-rust-final.log`). `bash dev/cargo.sh build --locked`:passed;
  latest diagnostic-cleanup rebuild also passed (`.cache/v17-build-teardown.log`).
- `node dev/tests/<name>.test.cjs`, for geometry, appearances, inline-editor,
  math, interactive and citations:29 checks passed, zero failures
  (`.cache/v17-js-*-final.log`). Stage/math/export JS syntax checks also passed.
- `timeout 600s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals
  LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=dark LECTERN_VERIFY_1_7=1
  ./target/debug/lectern`:exit0, citations/automatic refresh/copy/export/history
  and local editor Undo/Redo passed (`.cache/v17-native-dark-final.log`).
  Light complete suite passed before the final history/thumbnail refinements
  (`.cache/v17-native-light-3.log`); final light history-only repeat passed
  with `LECTERN_VERIFY_1_7_HISTORY_ONLY=1` (`.cache/v17-history-final.log`).
- Main canvas light1.3 regression exited0 (`.cache/v17-canvas-light.log`):
  solid guides, contrast, ruler/window/panel geometry, snapping/reference/Alt
  behavior, history and slide-creation status. Container isolation checks passed
  (`.cache/v17-isolation.log`); this does not isolate the desktop chat itself.
- Fresh extracted-recipient `./target/debug/lectern --check-project <folder>`
  passed; opening the generated ZIP gave the intended extraction instructions.
  Independent Python zipfile inspection and pdfinfo/render review passed as
  described above. Do not distribute generated private-notes test fixtures.

The first shutdown rerun in the restricted execution environment failed before
launch with `Failed to open display` (exit1). Repeated via the already-authorized
app-only desktop exception; no display/system settings or permissions changed.

Actual portal/file-picker behavior and the user's real bibliography/style edge
cases remain user acceptance checks in docs/CITATIONS.md. The built-in APA/IEEE
common-entry formatters are not a full CSL/BibLaTeX engine. Stop for testing after
normal commit/push; no1.7 install, release/tag/publication or later work.

Final legacy design repeat: `timeout 600s env GDK_BACKEND=x11
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light
LECTERN_VERIFY_1_6=1 ./target/debug/lectern` passed all assertions and exited0
(`.cache/v17-design-regression-final.log`). Includes design-copy fidelity,
unchanged-name updates, native color choosers, template arrows, nine components,
solid snapping, background preview/HTML/PDF/remove/Undo. Owned application window
count was1 before and after test chooser teardown; main window closed normally.
This establishes a clean rerun, without proving the cause of earlier exit143.
Final `git diff --check` and staged whitespace checks passed. Installed/published
versions, selected SVG bytes, packaging and dependency set remain unchanged.

## 2026-11-25 — Accepted 1.7 bundled-design/tutorial refinements

Explained intended files before edits. Kept internal academic ID, renamed the
selector/copy name Lectern, made it the empty-deck default, and resolved it through
a validated visual layout: no section indicator, fixed Date and derived Title,
bottom roadmap. Added Lectern · Top roadmap, Midnight Plum and Warm Sand JSON
bundles. Missing custom logos use an inline data URI of the exact selected app
icon; demo copies those same bytes through its existing content-addressed source
folder. Original SVG/demo artwork files stay untouched. Demo now has15 slides,
8 sources, grouped reveals, isolated HTML, fictional BibTeX and derived references.
Updated README/current guides; bibliography source errors gain native error CSS,
cleared by success/removal. No dependency/install/release/sandbox change.

Planned checks: offline Rust suite/build, existing JS tests, generated native
bundles verification in light/dark (all demo slides, template/theme captures,
HTML/PDF/ZIP, error state), inspect captures and exported artifacts. Commands and
observed results follow; a planned check is not a pass.

The first offline suite passed157 tests. Expanded suite then failed two new
export assertions because the build container lacks Adwaita Sans (the exact-font
export check correctly refused its DejaVu fallback). Set only the generated unit
fixtures' presentation font to the already-installed DejaVu Sans, matching the
other container export tests; no product fallback or dependency change. Rerun.

Expanded suite passed159 tests after correcting the container-only font fixtures
(.cache/v17-bundles-rust-2.log); all29 JS checks also passed. Native light walked
all15 demo slides and exported HTML/PDF/ZIP, then exposed thumbnail resource
verification rejecting the inline default-logo data URI. Its assertions exited0,
but retained warning logs mean this is not a clean pass. Changed native default
artwork to its exact GResource URI (one explicit SVG route; no arbitrary image
routes), and embed the same bytes only in frozen exports. Keep resource checks
strict. Added route/export assertions; rerun after offline build. No original
artwork edited; preserve earlier log .cache/v17-bundles-native-light.log.

Final source checks: `bash dev/cargo.sh test --locked` passed159 Rust tests
(.cache/v17-bundles-rust-3.log), including exact bundled SVG routing (other SVG
routes rejected), custom-copy protection, default fields, layout ordering,
export embedding and real demo references/reveals. `bash dev/cargo.sh build
--locked` passed (.cache/v17-bundles-build-2.log). Ran all six existing JS files
with `node dev/tests/<geometry|appearances|inline-editor|math|interactive|citations>.test.cjs`:
29 tests, zero failures (.cache/v17-bundles-js-*.log).

Native repeat `timeout 600s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals
LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_BUNDLES=1
./target/debug/lectern`:exit0, no preview warnings
(.cache/v17-bundles-native-light-2.log). All15 demo slides passed clipping/image/
citation checks; all thumbnails were present. Template/theme fixtures passed
header/roadmap ordering, default logo load, Date/Title, no section indicator,
branding fit, and error-class assertions; HTML/PDF/ZIP export completed. Viewed
app-only captures: logo/date/title/roadmaps, grouped reveal cards, Plum/Sand and
red bibliography message are visible. README receives current actual light/dark
captures; preserve old screenshot files.

Independent `pdfinfo <fixture>/demo.pdf`:15 pages,16:9. Python zipfile CRC/path/
flat-root inspection passed, all8 sources owned, reveal steps and final reference
ID retained. HTML contains the fictional cited reference and excludes private
notes sentinels; ZIP preserves notes intentionally. Extracted to a fresh .cache
recipient folder, then `./target/debug/lectern --check-project <folder>` passed
schema13 /15 slides /42 elements. The first export set is valid despite the
subsequent native default-logo thumbnail warnings, and is retained as evidence.
Measured new themes' paper/ink/muted/accent contrast: Plum14.70/8.83/8.43 and
Sand12.49/5.45/5.89 (ink/muted/accent vs paper); no accessibility conformance claim.

Dark repeat used the same native command with LECTERN_VERIFY_APPEARANCE=dark:
exit0, no warnings (.cache/v17-bundles-native-dark.log). Viewed its demo and red
error capture; copied verified current app-only captures to three new README
screenshot files. Original screenshot files remain. All15 demo slides, every
thumbnail and all template/theme/error/export assertions passed in both runs.

Final checks: `git diff --check` passed; README local links/images resolve.
Selected app icon SHA256 remains65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
No changes under assets/icons, original assets/demo/logo.svg, packaging or Cargo
manifests/lockfile. Existing native isolation/access boundaries retained; no
installation, release/tag/publication, download or dependency change. Actual
picker interaction and user acceptance of the new layouts/themes remain manual
checks. Normal commit/push then stop for testing. Recovery: retain logs and
rebuild/rerun the affected documented offline/native command after any fix;
never install or overwrite user assets to repair a test fixture.

## 2026-11-25 — Final 1.7 keyboard viewport and design chooser polish

Explained intended files before edits. Native arrows and canvas previous/next
now share index selection plus minimal Adjustment.clamp_page scrolling, with an
idle retry for row allocation, retaining keyboard focus. Existing text-edit/
object-nudge/modifier guards stay unchanged. Chooser refresh uses a shared helper:
stably group exact bundled definitions before customs in the dialog-only catalog,
retain IDs, and draw a separator above the first custom popup row without adding
a model entry. Release catalog borrows and freeze selection notifications while
rebuilding GTK models; retain standard rendering of the closed control. All
import/New/Edit/Delete refresh paths use the same helper; bundle protection uses
the same exact-definition classification. No saved deck/library ordering rewrite.

Planned focused checks: offline compile/test/build; generated native polish mode
with15-slide demo, two window/panel sizes, keyboard scroll bounds/focus, canvas
navigation, real theme/template popup lines, built-in Delete protection and custom
Apply/Undo mapping. Capture in light/dark and inspect. No new dependency, download,
installation, release/tag/publication, integration or sandbox change.

`bash dev/cargo.sh check --locked` passed (.cache/v17-polish-check.log) with one
unused import warning in the new diagnostic; removed it explicitly. Then
`bash dev/cargo.sh test --locked` passed159 tests with no warnings/failures
(.cache/v17-polish-rust.log). `bash dev/cargo.sh build --locked` passed
(.cache/v17-polish-build.log). No JS, stage-rendering or export-data changes in this polish.

Native command now running: `timeout 600s env GDK_BACKEND=x11
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light
LECTERN_VERIFY_BUNDLES=1 LECTERN_VERIFY_1_7_POLISH=1 ./target/debug/lectern`.
Expect viewport/focus and grouped-chooser assertions, `BUNDLES CHECK PASSED` and
exit0. Repeat with dark appearance. Retain failed logs; rebuild with the same
offline command after a fix and rerun the affected check. No installation or
permission expansion is a recovery step. Actual physical keyboard acceptance
remains the user's testing gate.

First combined native run passed all viewport/focus/canvas assertions and found
one mapped popup divider with correct choice/Delete states. Its window capture
omitted the separate GTK popup surface, then preview preparation timed out after
Apply and it ultimately exited1 (Design settings missing), so it is not a clean
full native pass (.cache/v17-polish-native-light.log). The attempted diagnostic-
process cleanup found no matching live process and sent no signal; the check had
finished on its own. Replace only diagnostic capture with the popup's own GTK
render node, explicitly pop it down/allow frames before Apply, and poll for the
expected settings dialog instead of assuming250ms. Keep this failure evidence;
these test changes do not establish the old timeout's cause. Rerun with current
binary; a chooser-only mode permits focused popup capture in a fresh process.

The chooser-only rerun stalled before producing a fresh popup image. Stopped
only PID1581546 after verifying its executable and exact diagnostic environment;
the session returned143 by that explicit stop (.cache/v17-polish-choosers-light.log),
not a pass. Switch diagnostic capture from the native GtkPopover to its GtkListView
content using the main renderer, and add fixture/popup/Apply progress markers.
No product code changes or new display/capture integration. A clean rerun is still
required; the stall's location/cause must not be inferred from the old log alone.

Focused chooser rerun passed all popup/grouping/Apply/Undo/ID-collision/Delete
assertions and exited0 without warnings (.cache/v17-polish-choosers-light-2.log).
Capturing the popup list content avoids capturing its native surface; the PNG is
transparent because the surrounding popover paints its backdrop. Add that actual
native named background color to the diagnostic snapshot for visual review.
Retain the selected-item checkmark in the custom popup factory (GtkListItem
selected binding), alongside the new divider. Rebuild/check current final code;
no change to the closed selector or selectable model items.

## 2026-11-25 — Explicit1.7 GitHub release request

User requested creating the release and will manually install/test from GitHub.
Explained intended release metadata/notes, exact source freeze, fresh unregistered
Flatpak repo and explicit bundle/source/checksum/instructions assets before edits.
Updated AppStream1.7.0 stable/client date2026-11-25, retaining previous entries;
added release guide and current authorization. No agent installation authorized.

Read existing preparation/release workflow. Existing Flatpak tools and GNOME
Platform51/SDK51/Rust26.08 inventory passed, unchanged commits2ec125d2…112663 /
7e690e58…98020 /14774ceb…14ebc. gh release list succeeded: Latest1.5.0, no1.7.0.
Read-only remote tags1.5.0/1.3.0 remain9f58ce1… /26659dd…; no1.7.0 tag exists.
Final UI native validation remains in progress; offline preparation/build/source/
bundle/API-digest checks and publication follow after exact source freeze.

## 2026-12-05 — Resume explicit1.7 release handoff

User resumed publication work, retaining SPEC66/no-agent-install authorization.
Working changes are the pending final polish and release metadata; no source
commit/prepared1.7 package or GitHub1.7 release existed at resume. The earlier dark
native log completed all viewport/chooser/Apply/Undo assertions and printed
BUNDLES CHECK PASSED, with one recovered thumbnail-preparation timeout; its old
exec session no longer exists, so no fresh zero-exit observation is claimed.
Run the final focused light chooser check now before source freeze.

Inventory recheck: existing GNOME Platform51 is now8aba85f0de529e165481ae5e7162643aae8b85ef3522e09680b7fb7fa277dcac,
SDK51 now17ad4fe17f65974cd25cbe07a55c06e836a4370bd339727bf871bf71f8ab9d58;
Rust26.08 remains14774ceb…14ebc. These changed externally during the pause; no
update/download was performed here. Inspect their identities and record current
commits in fresh preparation/build metadata rather than claiming old pins.
Read-only `flatpak info --user --show-commit io.github.sawyer_greaves.Lectern`
reported not installed; do not restore/install anything or claim installed1.3 is
currently present. GitHub still lists1.5 as Latest and no1.7 release. Adjusted only
new AppStream1.7 release date to the actual client publication date2026-12-05.

Final focused native command repeated with LECTERN_VERIFY_1_7_CHOOSERS_ONLY=1
in light appearance on the current environment: all grouping/divider/Apply/Undo/
Delete/collision assertions passed, no warnings, observed exit0
(.cache/v17-polish-choosers-light-final.log). Viewed both popup list captures on
their native background: complete built-in group, one line, custom last, selected
checkmark visible. Final159 Rust tests remain passing in
.cache/v17-polish-rust-final.log, and build in .cache/v17-polish-build-final.log.
Full dark navigation/chooser assertions passed as recorded above, retaining the
one recovered preview timeout rather than calling that run warning-free.
AppStream validation and git diff --check passed. Current SDK/Platform identities
reviewed as GNOME51 system Flathub deployments; SDK parent is the prior pinned
7e690e58… commit. Use fresh preparation with these current existing inputs.
Freeze this validated source for packaging; user installed acceptance follows
manual GitHub installation. No install/update or new download performed.

## 2026-12-05 — v1.7.0 published; manual installation handoff

Frozen validated source19372005f23048986960b99e77e42b1728bbbef4 was normally
committed/pushed before preparation. Fresh snapshot84717539bcfe contains77 cached
crates and existing checked Poppler archives/notices. `prepare.py --check` passed
against both current input files and an exact Git archive of the frozen source.
Current GNOME51 runtime/SDK and Rust commits are recorded in BUILD-INFO.json;
no download, install/update or new remote was performed.

`flatpak-builder --sandbox --ccache --disable-rofiles-fuse --disable-download
--jobs=2 --default-branch=stable --state-dir=.cache/flatpak/builder-state
--repo=.cache/flatpak/repo-v170-84717539bcfe .cache/flatpak/build-84717539bcfe
.cache/flatpak/prepared-84717539bcfe/io.github.sawyer_greaves.Lectern.json`
passed (.cache/flatpak/build-84717539bcfe.log). Rust release compile finished
in2m09s without Rust warnings; two existing upstream Poppler ignored-pragma
warnings remain. Fresh unregistered export repo
preserves previous release repos and app origins. Export commit:
5edf4e29ec9d78fcbc32961a537e3375df33f5e268f21f213e4161d4a3f0fe94.

Actual packaged ELF ran under `flatpak build --runtime --readonly`, with network/
IPC, desktop/bus/audio sockets, devices and host/home access removed, granting
only a disposable owned-assets project read-only. --check-project passed:
schema13 /15 slides /42 elements (.cache/v17-release-platform-check.log).
This is uninstalled Platform/ABI/data validation, not installed/portal acceptance.
Packaged app ID/version/date and Context matched requirements; Context equals the
published1.5 baseline. All91 compiled GResource files matched a resource rebuilt
from exact prepared assets, byte-for-byte inside the ELF. Selected icon hash
remains65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
Package evidence: .cache/v17-release-package-checks.json.

Created a new bundle under dist/v1.7.0. Independently imported it into another
unregistered repo, ran ostree fsck (342objects, no errors), and matched its commit,
metadata and executable bytes to the runtime-checked build. Logs:
.cache/v17-release-bundle{,-verify}.log. Bundle SHA256:
dc181eebc0535f776a030c650f8761bf2962b0ddedbafe4914399038a655d99f.
Matching prepared source/vendor/archives/notices tarball was verified against
every recorded relative hash, with no unsafe links or private preparation.json
(.cache/v17-release-source-check.log). BUILD-INFO, INSTALL, release notes (links
pinned to v1.7.0) and SHA256SUMS complete six explicit artifacts. Five checksum
entries passed; coreutils also printed stream-fd permission notices in this
restricted execution environment, so do not call its output warning-free.
Independent Python hashes and all GitHub server digests matched.

Created a draft at the exact source with six explicit assets. GitHub's by-tag
endpoint returned404 before the tag existed; authenticated release listing found
only the intended draft ID470517253. Verified source, names/sizes/uploaded state
and every GitHub SHA256 digest before publishing by release ID with draft=false,
prerelease=false and make_latest=true. No duplicate release was created.
Public Latest API confirms v1.7.0, all six hashes match after publication, and
remote tag1.7.0 exactly matches19372005f23048986960b99e77e42b1728bbbef4.
Prior1.5.0/1.3.0 tags remain9f58ce1… /26659dd…; no prior release was changed.
Public URL: https://github.com/sawyer-greaves/Lectern/releases/tag/v1.7.0
Evidence: .cache/v17-github-{draft-verified,public-release}.json.

No app was installed by this workflow. Read-only inventory at resume found no
installed Lectern in this environment; no attempt was made to restore it. User
will install the GitHub bundle manually and perform actual installed/picker/font/
BibTeX/hardware checks. Stop here after normal verification-record commit/push;
no later-roadmap work is authorized. The v1.7.0 tag stays on the frozen source,
while this documentation-only record advances main.

## 2026-12-05 — 1.8 PowerPoint export implementation

User accepted published 1.7 and invoked 1.8. Confirmed appearance matching rather
than editability, and preserving reveal steps. Explained intended new PPTX
packager/UI/layer script, existing export/menu/ZIP helpers, tests/docs and
1.8 development version before edits. No new dependencies or downloads. Added
SPEC68/current authorization. Prior tree was clean on 83ed9b3.

Initial offline `bash dev/cargo.sh check --locked` passed for the packager.
Wiring initially exposed signed image dimensions and missing WebKit trait/worker
panic conversion; fixed. Subsequent offline build passed. Six initial PPTX Rust
checks passed: static flattening/determinism, reveal grouping/stacking, embedded
media byte retention/timing/geometry, malformed layer rejection, privacy/XML
escaping and source/store output protection. Native generated-only fixture/demo
exports and unchanged editor-state assertions passed; first PDF-to-raster layer
prototype was opaque (all PNG alpha 255), so rejected it despite valid OPC. Removed
the prototype raster helper and switched to transparent WebKit snapshots. Current
snapshot verification is pending; do not treat the prototype as final acceptance.
Independent ZIP/XML validator passed initial 2-slide/3-step and 15-slide/2-step
packages, checking CRC, all internal relationship targets, unique shape/timing IDs,
content types, privacy and byte-exact MP4/WebM/GIF. Initial Impress PDF import
succeeded; fontconfig warned about inaccessible host cache paths. Use isolated
writable cache/profile for subsequent checks. No Office playback check claimed.

Transparent snapshot prototype worked unrooted with no extra window or editor
reparenting, but the first capture was5120×2880 on a2× display instead of the
requested2560×1440. Added logical/device-size handling and bounded RGBA resize
fallback. Final transparent native run exited0 with1.8 CHECK PASSED, including
full15-slide demo,2-slide reveal/media fixture, reference PDF, rejected invalid
outputs and unchanged deck/index/selection. Captured overlay PNG alpha spans0–255;
base layers are opaque. All repeated package/CRC/XML/media-byte checks passed.

Independently composited PNG/native poster shapes using their OOXML geometry and
compared both fully revealed slides to2560×1440 PDF reference rasters. Mean
absolute RGB deltas were0.680/0.604/0.600 and0.527/0.502/0.507 on0–255 channels;
viewed composite1 and confirmed logo/text/math/HTML companion/media/roadmap layout.
Existing headless Impress imported both finalfixture and15-slide demo toPDF;
demo PDF has15 pages at960×540pt. ODP roundtrip recognized all3 on-click instant
appear steps with visibility sets. It did NOT preserve embedded MP4/WebM as media
in the ODP conversion, so this is animation-structure/static-import evidence,
not a media-playback check. Original PPTX package embeds all media byte-for-byte
and follows native videoFile/p14 media relationships. Actual Microsoft PowerPoint
codec/playback/reveal-and-play acceptance is explicitly pending user testing.
No installation/integration or download was performed to extend these checks.

Final checks (executed, not planned):
- `bash dev/cargo.sh test --locked > .cache/v18-rust.log 2>&1`: exit0,
  165 tests (159 existing plus6 new), no Rust warnings. Added the2048-layer bound
  case afterward; `bash dev/cargo.sh test --locked --test pptx` passed all7
  (.cache/v18-pptx-final.log), making166 distinct passing Rust checks.
- `bash dev/cargo.sh build --locked > .cache/v18-build-final.log 2>&1`: exit0,
  no compiler warnings; waited for the test build artifact lock.
- `node --test dev/tests/*.test.cjs`: all7 files passed. Also ran each file
  directly (`for test_file in dev/tests/*.test.cjs; do node "$test_file" || exit;
  done`) to expose individual TAP counts:31 cases passed,0 failed
  (.cache/v18-js-cases.log), including2 new layer-preparation checks.
- Final native command: `env GDK_BACKEND=x11 GDK_SCALE=1
  G_DEBUG=fatal-criticals LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_RENDER=1
  LECTERN_VERIFY_1_8=1 ./target/debug/lectern`; repeated with GDK_SCALE=2 and
  dark appearance. Both exited0 with1.8 CHECK PASSED, including unchanged
  Undo/Redo availability, deck, selected object and active slide. Logs:
  .cache/v18-native-final-{light,dark}.log. Both explicitly forced-scale runs
  reported thumbnail crop retry failures before successful export; do NOT call
  these warning-free thumbnail checks. The earlier unforced transparent native
  run passed without these messages (.cache/v18-native-transparent.log). Main
  stage/thumbnail code was not changed by1.8; final PowerPoint layers and reference
  PDF still completed successfully at both forced scales.
- `python3 dev/test-pptx.py .cache/v18-check/fixture.pptx
  .cache/v18-check/demo.pptx` passed again on final outputs. Independent existing
  Pillow inspection confirmed all6 fixture rasters2560×1440, opaque base layers
  and transparent overlays with alpha0–255. Two preliminary inline inspections
  had an unmatched-parenthesis typo; corrected inspection passed.
- `git diff --check` passed. Selected SVG remains SHA256
  65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.
  Cargo lock changes only Lectern's version, with no dependency additions.

User testing remains required for actual PowerPoint playback, entrance navigation,
GIF behavior and codecs on their destination machine, and real portal picker
cancel/overwrite interactions. Existing destination atomic/race tests passed in
the full suite; no actual PowerPoint application or new software was installed.
No1.8 release/tag/package/install or later feature work. Commit/push this validated
checkpoint normally, then stop for user testing; published1.7 remains unchanged.

## 2026-12-05 — Final 1.8 playback placement and release authorization

User accepted PowerPoint and requested per-video Full screen/default or On slide
for native presenting and HTML, then explicit GitHub1.8 release. Explained intended
model/inspector/render/shared player, demo/checks/docs/authoring-kit and release
files before edits. Added SPEC69/authorization. No agent installation authorized.

Added saved VideoPlacement metadata, inspector Playback size selector, shared
manual/reveal playback mounting and cleanup. Existing objects without placement
use Full screen. Editor preview and PowerPoint in-slide media remain unchanged.
Demo MP4 now uses On slide, WebM/GIF Full screen; demo/export notes and Help (the
authoring-kit source) now cover PowerPoint and placement. No source media/artwork
bytes changed, no dependency added. Updated1.8 AppStream metadata and guides.
First targeted test compile exposed a mutable/immutable borrow in the new test;
cloned the slide ID first. Two offline checks of application code already passed;
full build/native/automated/release checks remain pending at this entry.

Final playback/release checks observed:
- Targeted video/PPTX tests passed after the borrow correction (7 each).
- `bash dev/cargo.sh test --locked > .cache/v18-release-rust.log 2>&1`
  exited0:167 Rust tests,0 failures/compiler warnings. All31 JS cases passed via
  the per-file node loop (.cache/v18-release-js.log); node --check passed on the
  shared export player. AppStream --no-net validation passed (one pedantic note).
- Final offline build passed without warnings (.cache/v18-release-build.log).
  Added real presenter key-controller Escape assertions, then rebuilt and ran
  `env GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_APPEARANCE=dark
  LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_8=1 ./target/debug/lectern`.
  Exit0,1.8 CHECK PASSED, no warning/retry messages
  (.cache/v18-release-native-final.log). Both Full screen and On slide passed
  manual/reveal playback, actual player geometry, muted decoding/time advancement,
  close/next/backward cleanup, real inspector changes/Undo/Redo with fixed geometry,
  reopened embedded-only HTML and native presenter Escape during playback.
  Document/index/selection/history remained unchanged by export. Updated15-slide
  demo and2-slide media fixture exported toPPTX, and referencePDF succeeded.
  Earlier light native run also passed (.cache/v18-playback-native.log).
- Independent dev/test-pptx.py passed both final PPTX packages: CRC/XML/content
  types/internal relationship/timing targets,2/15 slides,3/2 reveal steps, exact
  original MP4/WebM/GIF and privacy. Prior appearance/recipient-codec limitations
  remain as recorded above and in POWERPOINT/RELEASE_1_8.
- Inventory `bash dev/check-flatpak-tools.sh` passed; existing GNOME51 Platform,
  SDK and Rust26.08 commits remain8aba85f0…dcac /17ad4fe1…9d58 /
  14774ceb…14ebc. gh release list shows1.7 Latest and no1.8. Remote1.7/1.5 tags
  still19372005… /9f58ce1…. No CLI login or download performed.
- git diff --check passed; selected SVG remains65aebd9455236f0f3cfed1f9635ca12522fdb06f3a875a0ccfb1c008fa3c6a74.

Freeze this source by normal commit/push, then prepare/package offline in a fresh
unregistered export repo. Publication is now explicitly authorized by SPEC69;
installation/update and further features remain excluded. Preserve prior artifacts.

The validated feature source was committed/pushed as5e4c5d134aacda9354b159599cf9eb199e79f9a4.
Rootless container verification passed; reviewed actual mounts: project only,
.git read-only, engine/image pseudo-filesystems and no extra user-data mounts.
User identity, capabilities, absent sensitive host paths and offline policy passed
(.cache/v18-release-container.log). This verifies the container, not this chat's
broader read visibility. Offline preparation6a4f80058853 succeeded with77 cached
crates and existing notices; no app build/install occurred.

While preparing, user requested unified Export submenu and .pptx label. That
snapshot is superseded and will NOT be built/published. Kept it intact. Replaced
four menu entries with Export → HTML / PDF / .pptx / Project ZIP, preserving
existing actions/accelerators, and updated picker/README/guide text. Fresh
build/native validation, source commit/push and new preparation follow; user
publication/no-install authorization persists. No dependencies or permissions change.

Unified-menu build passed (.cache/v18-menu-build.log). Fresh app-only native run
on that build exited0,1.8 CHECK PASSED with both placement/Escape/Undo/Redo paths,
HTML and finalPPTX/demo outputs (.cache/v18-menu-native-final.log), no warnings.
User then corrected two labels to PPTX and ZIP to match HTML/PDF. Changed only
those submenu labels and matching guide/README wording; reviewed all4 submenu
actions still map to the existing action names. Final offline build passed without
warnings (.cache/v18-menu-labels-build.log); no need to repeat media playback for
two label literals. Earlier167-Rust/31-JS checks remain passing; the menu change
adds no document behavior. Source freeze and new offline snapshot follow now.

## 2026-12-05 — v1.8.0 published; no installation

Final menu source was normally committed/pushed as
a02e66fd7630bdc73e6718e21bad0af70b431001. Fresh offline preparation08712ffda8c8
contains77 cached crates and existing archives/notices. prepare.py --check passed;
all4574 prepared-file hashes and source-input hashes matched an exact Git archive
of this commit. Superseded6a4f80058853 was retained and never built/published.

Executed `flatpak-builder --sandbox --ccache --disable-rofiles-fuse
--disable-download --jobs=2 --default-branch=stable
--state-dir=.cache/flatpak/builder-state
--repo=.cache/flatpak/repo-v180-08712ffda8c8
.cache/flatpak/build-08712ffda8c8
.cache/flatpak/prepared-08712ffda8c8/io.github.sawyer_greaves.Lectern.json`.
Exit0; Cargo release compile finished2m45s without Rust warnings; two existing
upstream Poppler ignored-pragma warnings remain. No network/download/installation.
Fresh unregistered export commit:
828484309edce8b8e471190a5639592a077e55f8aa6196b4b93645976d2376dd.
Log: .cache/flatpak/build-08712ffda8c8.log. SDK/runtime/Rust remain recorded pins.

Package checks verified1.8.0/client date2026-12-05, unchanged Context matching1.7,
exact launcher SVG bytes and all92 resource files. Direct gresource-on-ELF checking
initially failed: Rust includes the raw GVariant resource in .rodata, without the
C-resource section that gresource expects. Rebuilt the exact GResource from the
prepared assets, matched the full blob inside the ELF and extracted/compared every
member successfully. This corrected the verifier, not the app. Installed crate/
application/Rust notices match prepared inputs. ELF SHA256:
cc87a3d0bfd8669fd0c1f7290f36d4b7aef47afbc55c9c27d52ee3d3daf2c57a.
Evidence: .cache/v18-release-package-checks.json.

Ran the actual packaged ELF through `flatpak build --runtime --readonly
--build-dir=/tmp --unshare=network --unshare=ipc --nofilesystem=host
--nofilesystem=home --nosocket=x11 --nosocket=wayland --nosocket=fallback-x11
--nosocket=pulseaudio --nosocket=session-bus --nosocket=system-bus --nodevice=all
--filesystem=<disposable-project>:ro <build> /app/bin/lectern --check-project
<disposable-project>`. Exit0: schema13 /15 slides /42 elements, including new
placement metadata in a copy of the generated owned-assets project. Original
fixture preserved. This is uninstalled runtime/ABI/data checking, not portal or
physical hardware acceptance (.cache/v18-release-platform-check.log).

Created6 explicit artifacts under dist/v1.8.0. Public prepared-source archive
contains4573 relative checked source/vendor/archive/notice inputs, BUILDING and
sanitized BUILD-INFO; no private preparation.json/vendor.log, unsafe paths or
links. All public source checksums and5 release checksum entries passed via an
independent Python read. Bundle/source SHA256 respectively:
f60c9655a304ad825edabe9d252ff2d92ee05001ac0adec286e8383999d71ea3 /
a1ded76b9b33dccce0d36672248bbf516ec9156734e6332ac9fdb414bf92712c.

Initial build-import-bundle correctly rejected a nonexistent repo; explicitly
initialized only the new unregistered verify-v180-08712ffda8c8 archive repo, then
imported successfully. ostree fsck verified342 objects without errors. Its commit,
executable bytes and metadata match the runtime-checked build exactly. No remote
was registered and no app installed (.cache/v18-release-bundle-verify.log).

Confirmed no existing1.8 release/draft, then created one draft with all6 explicit
assets at the frozen commit. Verified every uploaded state/size and GitHub SHA256
digest before publishing release ID470559066 with draft=false, prerelease=false
and make_latest=true. Public Latest and by-tag link now resolve to1.8.0; all6
public digests still match. Remote1.8 tag matchesa02e66f… exactly. Previous1.7/
1.5/1.3 tags remain19372005… /9f58ce1… /26659dd…; previous1.7 release ID and all
asset IDs/names/digests are unchanged. Source and prior local release artifacts
were retained. Evidence: .cache/v18-github-{draft-verified,public-release,latest}.json,
.cache/v18-release-local-assets.json and .cache/v18-release-tags.txt.

Public release: https://github.com/sawyer-greaves/Lectern/releases/tag/v1.8.0
No agent app install/update occurred. Manual INSTALL/recipient PowerPoint/media/
portal/hardware acceptance remains available to the user; no sound-output or
physical-display test was performed. Stop after this documentation-only commit/
push. The release tag remains on the validated source, not this publication record.
No further feature work is authorized.

## 2026-12-26 — PDF presentation fidelity and startup (SPEC 71)

Read-only pdfinfo/pdfimages/pdffonts inspection found one page per supplied
figure, embedded TrueType labels and 4000×3000 / 3600×2562 JPEG photos.
A local Poppler GLib/Cairo comparison showed the screen call flattened the
second page's content to an 11250×8009 PNG inside SVG (zero paths). The two
isolated conversions took ~10.3 s together vs ~0.25 s with the printing API
targeting the same SVG surface. No physical print operation. Printing semantics
can differ for PDF annotations. The editor still uses its bounded PNG preview.

The synthetic interpolated JPEG + label fixture uses a generated gradient,
Helvetica and a small PDF stream (local Pillow, no ReportLab dependency).
Before the fix, `bash dev/cargo.sh test --locked --test export labeled_pdf`
failed with "text was flattened into the photo". After the fix the test checks
paths, original JPEG dimensions/encoding and absence of PNG fallback for that
fixture. Also tested stale vs current cached video posters. Snapshot creation
checks video revision around a bounded regular-file read, avoids a duplicate
read, skips unused PDF preview generation and skips absent image replacements.

Executed from the repository:
- `bash dev/cargo.sh build --locked` and `bash dev/cargo.sh test --locked`
  passed offline with the existing rootless image (169 Rust tests).
- `node --test dev/tests/*.test.cjs` passed all seven files.
- `GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`
  passed the existing windowed presenter, muted playback, notes privacy and export checks.
- With A and B set to the absolute paths of the supplied single-page PDFs, ran
  `LECTERN_VERIFY_PDFS="$A:$B" GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`.
  Seven slides, two PDF assets each placed at 720 and 620 units high, sample
  content and a small MP4. Timed from invoking Present through chooser to visible
  audience, after editor readiness. Baseline 23.25 s, updated 3.93 and 3.92 s.
  These are local observations, not a benchmark for the user's full presentation.
  App-only captures under .cache/presenter-check-{24d38734…,7cd1c454…,189590e7…}.
  Initial sandboxed ImageMagick comparison hit a syscall restriction, scoped
  rerun succeeded. Compared label crops at both sizes. Letters and callout edges
  visibly sharper. Final run also captured editor and 3072×1920 fullscreen on
  the same display, validated HTML and exported a seven-page PDF. Inspected
  the rendered fourth page with pdftoppm and confirmed both SVGs in HTML retain
  JPEG and paths (37 and 31). No user figures or captures in Git.

Expected PDF PRESENTER CHECK PASSED. If missing, check the two file paths,
single-page input, build and display session, then rerun the diagnostic.
Manual acceptance pending on the real media-heavy deck and separate display
when available. No new dependencies, installation, release or later milestone.

## 2026-12-26 — Masked images in PDF figures (SPEC 72)

pdfinfo, pdfimages -list and pdftocairo -svg identified three lossless images
with separate soft masks (3296×2547 and two 512×512) in the supplied wide PDF.
Captured the regression in .cache/presenter-check-89ca2bd1… . Removing paired
SVG color filters alone still produced stair steps (b371cb5a…). Abandoned
that approach. An early build failed on escaped string literals, corrected
before diagnostics. Kept the solution that combines each matching pair at
original resolution, retaining fractional alpha and unrelated vector artwork.
The optimization recognizes Cairo's generated markup, with limits of 16 MP
per pair, 32 MP total, 64 MiB encoded inputs and 200,000 SVG lines per page.
Unsupported cases keep Cairo rendering. No new runtime dependencies.

Reproduction: set F to the absolute single-page PDF path, then run
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 LECTERN_VERIFY_PDFS="$F" ./target/debug/lectern`.
Look for PDF PRESENTER CHECK PASSED and compare app-only captures. On failure,
check the path and active display session, then rebuild offline and rerun.
Reduced both width and height in the second diagnostic placement so wide
figures actually shrink. Inspected windowed, reduced, fullscreen and exported
PDF crops (pdftoppm) in .cache/presenter-check-2aa924b4… . Smooth check mark,
sphere, extrusion and sloping blue outline. Startup including chooser was
2.64 s before and 3.31 s with mask composition in the debug build. Reran with
the two §71 files separated by a colon (ec746d88…, 4.15 s). All four windowed
and one fullscreen captures matched §71 exactly in RGB. Only the generated
green circle and vector rectangle fixture is included in Git.

Final checks passed: `bash dev/cargo.sh build --locked`,
`bash dev/cargo.sh test --locked` (170 Rust tests), `node --test dev/tests/*.test.cjs`
(seven files) and `git diff --check`. Repeated the wide PDF diagnostic with
processing limits in place (ac367dfb…, 3.27 s). Both windowed captures and
fullscreen were byte-identical to the visually checked fix. Manual acceptance
in the actual deck remains pending. No install or publication.

## 2026-12-26 — Embedded notes and 1.8.1 release request (SPEC 73)

Replaced the modal dialog with a native vertical split above the center status
bar. The slide refits, notes follow selection and the splitter remembers panel
height. The current deck receives validated edits, grouped by slide, focus and
two-second typing gaps. Commands end grouping. Save writes the project. Notes
history avoids recapturing the canvas. The paste guard restores selected text
if GTK deletes it before an oversized replacement. Schema stays 13.

Executed `bash dev/cargo.sh build --locked` and
`bash dev/cargo.sh test --locked` (171 Rust tests passed, .cache/v181-rust.log)
and `node --test dev/tests/*.test.cjs` (seven files passed). Inspected
.cache/screenshots/notes-panel.png with both slide and notes visible.
`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern`
passed panel geometry, resizing and reopen, switching, oversized insertion and
selected-text replacement, history, disk roundtrip, private audience and next
DOM, muted video, controls, timer, Escape and HTML/PDF checks. No sound test.

`GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_STARTUP=1 ./target/debug/lectern`
first failed on the obsolete pre-1.7 Blank template assertion. Updated the
diagnostic alone for SPEC 64 (Lectern, internal ID academic) and distinguished
the header button from the collapse action. Rebuild and rerun passed with one
GTK unallocated toolbar snapshot warning. If reproducing, expect the named
CHECK PASSED marker and exit zero. On failure retain logs, recheck the existing
offline image and display session, and rebuild before release. External display,
installed update and manual use on the user's real deck remain user checks.

Repeated both checks on the final executable. Both exited zero. Startup repeated
the allocation warning, but the inspected v1-startup.png shows the complete
toolbar, slide and inspector. WebKit logged a closed connection while releasing
its bus name after the presenter check passed and exited.

## 2026-12-26 — v1.8.1 published

Pushed 165956b6a311935b1ae1e0bb291d100f2adffa40. Ran
`python3 packaging/flatpak/prepare.py` and
`python3 packaging/flatpak/prepare.py --check .cache/flatpak/prepared-1b4de5a73cfc`.
77 cached crates, 255 source inputs matched git archive and 4578 prepared
hashes verified. Ran the following offline build successfully.

```sh
flatpak-builder --sandbox --ccache --disable-rofiles-fuse --disable-download --jobs=2 --default-branch=stable --state-dir=.cache/flatpak/builder-state --repo=.cache/flatpak/repo-v181-1b4de5a73cfc .cache/flatpak/build-1b4de5a73cfc .cache/flatpak/prepared-1b4de5a73cfc/io.github.sawyer_greaves.Lectern.json
```

Upstream Poppler Boost recommendation and ignored Clang pragmas in
.cache/flatpak/build-1b4de5a73cfc.log. Used fresh unregistered repositories.
Ran `python3 .cache/v181-check-release.py`, `python3 .cache/v181-run-platform.py`
and `python3 .cache/v181-make-release-assets.py`. Matched 92 embedded assets,
icon, AppStream, notices, and unchanged 1.8.0 sandbox Context. Uninstalled
Platform 51 runtime with network, desktop sockets and devices disabled read a
disposable schema 13 project (15 slides and 42 elements). Export commit
0072c5922e2e757415e14fc003c1f2fb1909d3318b969d56993667ccc47f4818.
Separate flatpak build-import-bundle and ostree fsck in verify-v181-1b4de5a73cfc
verified 342 objects. `python3 .cache/v181-verify-artifacts.py` checked identical
executable/metadata, 4577 public source hashes and all five SHA256SUMS entries.
Bundle SHA256 241f26e60583277275701ffc939e7c231d885085845f93f7718ac53cf6bc6396.

Uploaded six explicit dist/v1.8.1 files to draft 498783737. Verified file sizes
and SHA256 digests before publication and via both Latest and tag responses
after publication. Git ls-remote verified exact source and unchanged earlier
tags. https://github.com/sawyer-greaves/Lectern/releases/tag/v1.8.1
No installation or update performed. Preserve the published tag and assets.

## 2026-12-26 — Planning only

Added R25 (project path after presenting) and R26 (startup project choices)
to docs/ROADMAP.md. Checked unique IDs and whitespace with grep and
`git diff --check`. No application changes or runtime tests. Both items await
a future implementation request.

## 2026-12-26 — R26 startup chooser (SPEC 75)

Implemented Recent projects, Open and New on returning launch. A fresh profile
retains the welcome demo and explicit project opens take priority. History
starts empty and records up to ten successful opens/saves in the profile's
private recent-projects.json. Projects are accessed only on selection. Save As
keeps both entries, rename retires the old path and × forgets a shortcut.
Failure to update this index does not fail a successful project operation.
R25 remains pending.

Executed `bash dev/cargo.sh build --locked`, `bash dev/cargo.sh test --locked --test startup`
(7 passed), `bash dev/cargo.sh test --locked` (174 passed, no warnings,
.cache/r26-check-OLMSAE7s/tests.log), `node --test dev/tests/*.test.cjs`
(7 files passed) and `git diff --check`. The startup diagnostic now expects
the current 15-slide demo. Used isolated profiles under .cache/r26-check-OLMSAE7s
and a copy of the generated Requested presentation fixture. Commands for
repeating the fresh and returning profile checks with unused test data:

```sh
d=$(mktemp -d "$PWD/.cache/r26-check-XXXXXXXX")
export GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1
export LECTERN_VERIFY_FIRST_LAUNCH=1 LECTERN_VERIFY_STARTUP_ROOT="$d/profile"
LECTERN_VERIFY_FIRST_EXPECT=demo ./target/debug/lectern
LECTERN_VERIFY_FIRST_EXPECT=blank ./target/debug/lectern
```

Both passed. The blank case chooses New in the empty chooser. Also passed
file with a project folder and a fresh profile with deck.json, recent across
processes, missing with a stale shortcut plus a valid entry, and direct with
LECTERN_VERIFY_DIRECT pointing at the test project during the chooser.
Inspected app-only light/dark captures with empty, single and ten-entry lists.
Verified removal, error recovery, long titles and literal markup characters.
Expected output is 1.5 FIRST LAUNCH CHECK PASSED. If absent, check the
isolated profile and generated fixture and retry with a fresh test directory.
Manual checks remaining are the system folder picker including cancellation,
and actual Flatpak portal reauthorization. No installation or release.

## 2026-12-26 — Milestone 3 and 1.8.2 source

Cut writes both clipboard formats before validated removal. Cut and paste
undo separately. Added cross-slide reveal restoration coverage. The template
button and focused Delete key share the same draft action. Re-adding a removed
component in that draft reuses its settings. R26 included. No install.

Passed bash dev/cargo.sh build --locked, bash dev/cargo.sh test --locked
(175 tests), node --test dev/tests/*.test.cjs (seven files), git diff --check.
Logs under .cache/v182-{build,rust,js}.log. Native checks used disposable
fixtures and replaced clipboard contents. To repeat in light mode run

```sh
export GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_APPEARANCE=light
LECTERN_VERIFY_EDITOR=1 LECTERN_VERIFY_CUT=1 ./target/debug/lectern
LECTERN_VERIFY_1_7=1 LECTERN_VERIFY_1_7_HISTORY_ONLY=1 ./target/debug/lectern
LECTERN_VERIFY_1_6=1 ./target/debug/lectern
```

All exited zero (.cache/v182-light.log). Observed editor, template history
and design checks passing, including text focus, cross-slide cut/paste,
modified/repeated Delete, button deletion, restored geometry and nine-component
export. First two also passed in dark mode before the final modifier guard
and formatting. Reviewed the dark red delete action in the app capture using
PIL after convert produced no preview. On failure inspect the named log and
retry with fresh fixtures before packaging. GitHub release list and remote
tags showed latest 1.8.1 and no 1.8.2. Physical keyboard and installed portal
behavior remain for user testing.

## 2026-12-26 — v1.8.2 published

Pushed 0a1c19e6be894c4c26eaeb3ae26bb25ee8c97ea2 to main. Ran python3 packaging/flatpak/prepare.py
(77 cached crates), then the following commands successfully.

```sh
python3 packaging/flatpak/prepare.py --check .cache/flatpak/prepared-fa033ff12042 && flatpak-builder --sandbox --ccache --disable-rofiles-fuse --disable-download --jobs=2 --default-branch=stable --state-dir=.cache/flatpak/builder-state --repo=.cache/flatpak/repo-v182-fa033ff12042 .cache/flatpak/build-fa033ff12042 .cache/flatpak/prepared-fa033ff12042/io.github.sawyer_greaves.Lectern.json > .cache/flatpak/build-fa033ff12042.log 2>&1
python3 .cache/v182-check-release.py && python3 .cache/v182-run-platform.py && python3 .cache/v182-make-release-assets.py
ostree --repo=.cache/flatpak/verify-v182-fa033ff12042 init --mode=archive && flatpak build-import-bundle .cache/flatpak/verify-v182-fa033ff12042 dist/v1.8.2/Lectern-1.8.2-x86_64.flatpak && ostree --repo=.cache/flatpak/verify-v182-fa033ff12042 fsck && python3 .cache/v182-verify-artifacts.py
```

All 92 embedded resources matched. Permissions matched 1.8.1. GNOME
Platform 51 ran the uninstalled app on the generated schema 13 project
(15 slides, 42 elements). Independent import verified 342 OSTree objects,
binary, metadata and commit. Verified 4580 source inputs. Flatpak SHA-256
cfe7c7e03c0717310124549e8f226e14180b181971669ae7814b61cd89a2b578.

gh release create v1.8.2 --draft targeted that revision with six explicit
dist/v1.8.2 assets. Verified draft 498804521, then published via gh api PATCH.
Ran python3 .cache/v182-verify-artifacts.py with .cache/v182-draft.json,
.cache/v182-latest.json and .cache/v182-public.json. All six sizes and
digests matched in each case. git ls-remote confirmed the tag and preserved
earlier releases. For a future rebuild use fresh directories and investigate
any mismatch before upload. No installation. Manual update and testing remain.
https://github.com/sawyer-greaves/Lectern/releases/tag/v1.8.2

## 2026-12-29 — Windowed audience rendering (SPEC 78)

Reproduced on Wayland with the previous presenter implementation. The first
GTK WebView frame was magenta in the diagnostic, but no green frame appeared
after console Next within 1.5s. An explicit queue_draw and queue_render still
stalled on the third change. Removed that experiment. A nonmodal audience
above the console avoids full occlusion without requesting focus per slide.
Detach on fullscreen, restore on leaving. Windowed only, with edge resize
and drag near the top center. No change to renderer, desktop or Zoom.

Initial Podman build attempts failed at newuidmap. Used an isolated copy
under .cache/windowed-check with cached release vendor inputs and SDK.
Added missing docs/examples and LIBRARY_PATH=/app/lib after include and
link errors. Baseline build command from repo root for that copy:

```sh
d=$PWD/.cache/windowed-check
flatpak build --readonly --unshare=network --unshare=ipc --nofilesystem=host --nofilesystem=home --nosocket=x11 --nosocket=wayland --nosocket=fallback-x11 --nosocket=pulseaudio --nosocket=session-bus --nosocket=system-bus --nodevice=all --filesystem="$d" --build-dir="$d" --bind-mount=/run/rust="$(flatpak info --show-location org.freedesktop.Sdk.Extension.rust-stable//26.08)/files" --env=LIBRARY_PATH=/app/lib --env=PATH=/run/rust/bin:/usr/bin --env=CARGO_HOME="$d/cargo" --env=CARGO_PROFILE_DEV_DEBUG=0 .cache/flatpak/build-fa033ff12042 cargo --offline build --locked -j2
```

Early diagnostic attempts raced initial window setup or lacked focus.
Added a settling interval and checked actual console focus and cached GTK
pixels. User initialized Podman in a normal terminal. Confirmed rootless=true
and used the normal development container for final checks:

```sh
bash dev/cargo.sh build --locked
bash dev/cargo.sh test --locked
node --test dev/tests/*.test.cjs
timeout 120s env GDK_BACKEND=wayland G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 LECTERN_VERIFY_WINDOWED=1 ./target/debug/lectern
timeout 260s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 ./target/debug/lectern
timeout 260s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_4=1 ./target/debug/lectern
git diff --check
```

Passed build, 175 Rust tests, seven JS files and whitespace checks.
Wayland WINDOWED AUDIENCE CHECK PASSED twice with console focus throughout
ten alternating button and arrow changes, all painted at the first sample,
and a borderless fullscreen round trip. X11 PRESENTER CHECK PASSED and
1.4 APPEARANCES CHECK PASSED, including notes privacy, Escape, reveals,
muted media and editor restoration. Keep the test windows active for the
focus check. On failure inspect the first mismatched pixel or focus error,
then rerun with no other application taking focus. Manual checks remain for
drag/resize and a remote meeting with only the audience window shared.
No installation or release.

Additional X11 frame check initially lacked console focus. A repeat painted
all ten frames but failed the fullscreen transition. Changed the toggle to
detach before requesting fullscreen and made the check wait for actual WM
state up to three seconds. Final rebuild and focused checks passed on BOTH
backends (all 20 frames correct on first sample and fullscreen round trips):

```sh
bash dev/cargo.sh build --locked && timeout 120s env GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 LECTERN_VERIFY_WINDOWED=1 ./target/debug/lectern && timeout 120s env GDK_BACKEND=wayland G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PRESENTER=1 LECTERN_VERIFY_WINDOWED=1 ./target/debug/lectern
```

The broader suites above preceded this last fullscreen adjustment.
