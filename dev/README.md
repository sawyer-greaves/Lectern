# Lectern development environment

Active workflow: edit from the existing desktop chat and build inside rootless
Podman. A second Codex login is not required. The development container and its
actual mounts have been verified; see below for the app build and desktop test.
Milestones 0, 1 and 2 are accepted. Milestone 3 is in progress; see
[visual editor workflow](../docs/VISUAL_EDITOR.md) and `NOTES.md` for current
commands, controls, verified results and remaining acceptance checks. Historical
Milestone 1/2 setup sections below describe the original checkpoints.
Run host commands in a normal terminal from the Lectern repository. Do not run
Podman as root. Commands run by the desktop agent may need a narrowly approved
exception to its command sandbox so Podman can use its own runtime/storage.

## Approval boundaries

The user approved preparing these files and the rootless Podman approach on
2026-11-20. Software installation and desktop integration still need manual
approval. In particular, host APT installation, image download/build, Rust
dependency download, agent installation/authentication, and GUI socket access
are separate steps. Do not treat this README as approval to execute them.

The container will expose only the repository as host user data. Its own image,
temporary files, and rootless storage are separate from host personal files.
Rootless containers share the host kernel; they are not full virtual machines.

## 1. Install host container tooling — manual approval required

```bash
sudo apt-get update
sudo apt-get install podman uidmap slirp4netns
```

These commands refresh Ubuntu's package index and install Podman, user-ID
mapping helpers, a rootless network helper, and their package dependencies.
Rust and GTK development packages will be installed in the image, not here.
Review APT's proposed changes before accepting. Success means both commands
exit with status zero. If a command fails, preserve its output and stop; do not
disable AppArmor, change kernel settings, or switch to rootful Podman.

Completed by the user on 2026-11-20; do not reinstall merely to follow this guide.

Inspect the rootless prerequisites as your ordinary user:

```bash
podman --version
getsubids "$(id -un)"
getsubids -g "$(id -un)"
podman info --format '{{.Host.Security.Rootless}}'
```

Expected: a Podman version, subordinate UID/GID ranges, and `true`. `podman info`
may initialize per-user Podman storage; this is part of the approved setup, not
a purely read-only check. If ranges are absent or initialization fails, record
the error and request approval for a specific fix. Do not edit `/etc/subuid` or
`/etc/subgid` automatically.

## 2. Build the development image — manual approval required

From the repository root:

```bash
podman build --tag localhost/lectern-dev:milestone0 --file dev/Containerfile dev
podman image inspect localhost/lectern-dev:milestone0 --format '{{.Id}}'

# Milestone 1 adds WebKit development files only inside a descendant image.
podman build --pull=never --network=slirp4netns:allow_host_loopback=false \
  --tag localhost/lectern-dev:milestone1 --file dev/WebKit.Containerfile dev

# Current figures also use the PDF runtime-only descendant (manual approval).
podman build --pull=never --network=slirp4netns:allow_host_loopback=false \
  --tag localhost/lectern-dev:milestone5-pdf --file dev/Pdf.Containerfile dev
```

The first command downloads the official Ubuntu 26.04 image and installs the
compiler and native development libraries into a new image. Only `dev/` is the
build context. The second records the actual image ID for reproducibility;
`ubuntu:26.04` and APT packages can receive updates, so the recipe alone does
not promise identical image contents over time.

The base, WebKit and PDF images are already built in the inspected environment. The active Cargo
wrapper now uses `localhost/lectern-dev:milestone5-pdf` after the separately
approved PDF runtime addition. No new host packages were needed:
the existing GNOME installation already has WebKitGTK 6 runtime libraries.
Fresh image installation/rebuilding still requires manual approval.

Success means the build completes and inspection prints the image ID.
If a registry, package download, user namespace, or package install fails, keep
the error and diagnose it. Do not substitute a privileged container, use host
networking, add a host home mount, or run a downloaded installer script.

## 3. Verify runtime isolation before application code

Run this from the repository root after the image is available:

```bash
bash dev/verify-container.sh
```

The script uses `--pull=never`, so it cannot download a missing image. Its
`keep-id` mapping maps your ordinary host user to the development user, so new
project files retain your host ownership. The second bind keeps Git metadata
read-only during builds. There are no host home, SSH, browser, desktop, D-Bus,
engine socket, GPU, or host network mounts. `--rm` removes only this temporary
container after checking it; it does not delete the project or image.

Expected: UID/GID 10001 inside, mapped to the host user; only the project as a
host user-data bind; `.git` read-only; zero effective/bounding capabilities;
`NoNewPrivs: 1`; no default network route; all four `test` commands succeed;
Rust/Cargo and library versions print successfully. Inspect all mounts, not
only the absence tests. Podman also creates standard container-managed mounts
such as `/proc`, `/dev`, and resolver files; these are not personal directories.

The script exits nonzero if a check fails. Stop if any boundary differs from
the plan; retain the error and inspect the printed mount list before recording
isolation as verified. Overlay backing-directory paths printed as mount options
describe Podman's storage, not additional mounts of those host directories.
The current verifier also checks `pkg-config --modversion webkitgtk-6.0` in the
Milestone 1 image. The same project-only user-data mounts remain in effect.

## 4. Active workflow: desktop chat and container builds

On 2026-11-20 the user reported that organization restrictions block separate
Codex CLI login and requested development from the existing desktop chat.
`SPEC.md` section 10 records the revised workflow. Continue editing project
files here and run Rust dependency/build commands through `dev/cargo.sh`.
The verified development image contains all native development tools. No host
Rust installation or second authentication is needed.

The build container mounts only this repository as host user data and keeps
Git metadata read-only. Normal build commands use `--network=none` and
`--pull=never`. Dependency fetching is a separate, manually approved step.
The wrapper limits compilation to two jobs to avoid excessive memory use.

This isolates build processes, not the desktop chat. The chat still has the
previously documented broader filesystem read visibility and restricted
project writes. Stronger read restrictions would require an appropriate app
permission profile or approved execution environment. Do not describe the
current arrangement as project-only agent isolation or change organizational
authentication settings to make the CLI work.

`dev/Agent.Containerfile` and `dev/run-agent.sh` are retained as optional setup
artifacts. They are not used by the active build workflow and their login step
is not a prerequisite. No credentials were copied to that image. Future
removal of the optional agent image is covered by the cleanup script.

References: [OpenAI sandbox explanation](https://openai.com/index/inside-the-codex-sandbox/),
[Podman rootless documentation](https://docs.podman.io/en/latest/markdown/podman.1.html),
[Podman run options](https://docs.podman.io/en/latest/markdown/podman-run.1.html),
and [GTK Rust installation guide](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_linux.html).

## 5. Build and test the workspace

The app has a native header bar, three selectable sample slides, a 16:9 WebKit
stage, two draggable panel dividers, and a read-only inspector placeholder.
Left/Right, Up/Down, and Page Up/Page Down move between slides; Home/End select
the first/last slide. Modified keys remain available to other controls, and
navigation stops at the ends. Native text-entry focus is excluded from these
viewer shortcuts; canvas text-editing focus must be integrated in Milestone 3.

The overview uses real 640×360 images captured from the same renderer as the
stage, including the diagram, KaTeX fonts, colors, and equation box. At startup,
a brief preparation overlay covers the stage while that one renderer fills the
three-image cache and restores slide 1. No extra WebViews or dependencies are
created for thumbnails. The cache is derived in memory, not a persisted deck.
Samples are temporary Rust-owned fixtures, not a persisted deck; saving and
object editing belong to later milestones. Native widgets use GTK builders;
GResources embed the web renderer and mathematics assets. Libadwaita follows
system appearance. The development application ID is `org.example.Lectern.Devel`;
choose a distribution ID before packaging.

KaTeX 0.19.1 is checked into `assets/vendor/katex` with its MIT license and
per-file hashes. The published archive's SHA-512 is pinned in the vendor script.
To install a missing bundled copy, obtain manual approval before running:

```bash
python3 dev/vendor-katex.py
```

It downloads only the pinned archive, verifies it, and copies a strict set of
regular distribution files; no npm package hooks run. It refuses mismatched
archives or conflicting existing files. Success prints the version and file
count. Retain errors and review differences before replacing files. Normal
builds and the running app do not download KaTeX.

From the repository root, fetch dependencies only after manual approval:

```bash
bash dev/cargo.sh --fetch
```

This generates `Cargo.lock` if missing and fetches the locked dependencies from
crates.io into `.cache/cargo`, inside the container. It does not replace an
existing lockfile automatically or install host packages. Success means the
download finishes with exit status zero. If it fails, retain the error; do not
delete the lockfile, change credentials, or install host development packages.

After an intentional manifest change, manually approve this separate mode to
resolve added dependencies and update the lockfile, retaining compatible locked
packages rather than deleting the lockfile:

```bash
bash dev/cargo.sh --resolve
```

Then build using the local image and cached dependencies, without networking:

```bash
bash dev/cargo.sh build --locked
```

Expected: compilation exits successfully and produces `target/debug/lectern`.
If it reports a missing cached dependency, approve and fetch that dependency
before retrying offline. If it reports a missing native library, diagnose the
development image; do not install development libraries on the host.

Headless Rust checks for HTML escaping, sample indices, and URI/resource policy:

```bash
bash dev/cargo.sh test --locked
```

The stage serves only embedded documents, CSS, scripts, and fonts through the
`lectern://app/` scheme. There is no filesystem-serving endpoint. Milestone 3 adds a bounded typed
edit-request bridge; Rust validates all state changes. Navigation/permission/download policies and the document CSP restrict
the WebView; its network session is ephemeral and WebKit's process sandbox
remains enabled. The stage's source files need not be present beside the built
executable for rendering to work.

Read-only checks before the desktop launch:

```bash
ldd target/debug/lectern
./target/debug/lectern --help
```

Expected: all shared libraries resolve on the Ubuntu host and help prints
without a graphical window. The host GNOME installation already has runtime
libraries; development headers are needed only in the container. If a runtime
library is missing, stop and review the specific requirement before installing
anything or changing the launch approach.

After separate manual desktop-integration approval, the proposed native launch
command is:

```bash
./target/debug/lectern
```

This runs the small, reviewed app as an ordinary host desktop process using the
installed GTK/Libadwaita runtime libraries and GNOME appearance service. It is
not running inside the build container or the future Flatpak sandbox. No
desktop directory or bus mount is added to Podman, and no `.desktop` file or
system setting is installed. Review the exact launch before executing it.
Success means the native Lectern window is observed and closing it exits cleanly.
If it fails, retain the terminal error before changing permissions or packages.

The opt-in native integration check also requires desktop approval:

```bash
LECTERN_VERIFY_RENDER=1 ./target/debug/lectern
```

It opens briefly, verifies real KaTeX/MathML/font rendering and 16:9 viewport
geometry, moves the dividers, visits all samples, prints results, and exits
nonzero on failure. It saves only this app's widget tree as
`.cache/screenshots/milestone2.png` and `milestone2-resized.png`; it does not
capture the desktop or other applications. Native WebKit resource callbacks
check that observed requests use the internal resource allowlist.
The check also requires three distinct 640×360 preview textures, saves them as
`thumbnail-1.png` through `thumbnail-3.png` in the same directory, and exercises
the keyboard-selection path. Physical keyboard delivery is checked by the user.

Two additional parent-sandbox experiments were unsuccessful on the inspected
host: the Codex network-disabled wrapper also denied GTK's display connection;
an extra Bubblewrap layer conflicted with WebKit's own sandbox/runtime needs.
Neither is the launch workflow. The experimental launcher was removed with
manual approval. Do not disable WebKit's sandbox or change kernel settings to
force those experiments to run. The normal native diagnostic does not itself
disconnect host networking; do not present it as an OS-level offline test.

The user then checks the native window in both system light and dark modes
using the desktop's Appearance settings. Changing host settings remains a user
action unless separately authorized. Record build, launch, appearance, and
isolation results. For Milestone 1 acceptance, also select every sample, drag
both dividers, resize the window, and verify the integral in a fresh app process
while disconnected from the network. The user controls any temporary network
or appearance changes. Reconnect before reporting results in this chat.
Stop for user acceptance before Milestone 2.

## 6. Future development-tool cleanup — do not apply during development

The user requested a script to use after the finished application is installed
and works independently of its development environment:

```bash
# Safe preview: no sudo, package removal, image removal, or project deletion.
bash dev/cleanup-development.sh

# Also inspect the named Lectern development images for optional removal.
bash dev/cleanup-development.sh --dry-run --remove-image
```

The script's package list comes from the verified APT installation transaction
on this machine: 23 newly installed packages. It does not target pre-existing
Git, GCC, Flatpak, Meson, Ninja, Bubblewrap, or finished-app runtime libraries.
It skips absent packages and aborts if the simulated APT plan removes packages
outside that list, installs replacements, or reports unexpected actions.

**Someday, after reviewing the preview**, this is the removal command:

```bash
bash dev/cleanup-development.sh --apply --remove-image
```

Run the script as your ordinary user, not with `sudo`. It refuses cleanup when
Podman has containers, asks you to type `REMOVE LECTERN DEVELOPMENT TOOLS`, and
then uses `sudo` for the scoped package removal. APT presents its own fresh
confirmation; decline if its plan differs. Do not proceed if you now use these
tools for other projects. A package manager cannot determine that for you.

Optional image removal checks exact tags and project/role labels, removes the
PDF image before its WebKit parent, then WebKit and the optional agent before
their shared Milestone 0 base, and
never forces removal or prunes parent images.
There is no global autoremove, purge, system prune, or volume deletion. The
project, build caches, intermediary images, Ubuntu base image, and login volume
are retained. This conservatism leaves some disk space occupied intentionally.
Review remaining data separately; the script does not guess which other data
is expendable. Keep the cleanup list updated as development tools change.

Success means the requested scoped removals finish and the script exits zero.
If a safety check refuses or APT fails, stop and retain the output; do not force
it or run broad cleanup commands. There is no universal undo: reinstalling
tools later needs the same manual review as installing them initially. The
setup commands above document the known environment.

Safety tests replace all package, sudo, and Podman commands with fakes:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s dev/tests -v
```

The real script has been exercised in preview mode only. The apply path was
tested with fakes, never with real removals. APT's simulation semantics and
confirmation flags are documented in the
[Ubuntu apt-get manual](https://manpages.ubuntu.com/manpages/resolute/man8/apt-get.8.html).


## 7. Milestone 2 projects

Builds remain offline in the existing rootless container:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
```

Launch the updated executable after desktop approval:

```bash
./target/debug/lectern
```

The startup sample has three slides. First Save (Ctrl+S) asks for the project
name, then its **parent location**. For example, name it `Gaussian integral` and
choose `Documents/Presentations`: Lectern creates
`Documents/Presentations/Gaussian integral/deck.json`. Do not manually create
the project folder first; an existing destination is refused. Empty `assets/`
and `exports/` directories are no longer created. A hidden `.lectern.lock`
coordinates safe saves. Existing project folders remain readable.

The menu provides Save As (Ctrl+Shift+S), which creates another named project,
and Rename Presentation (F2). Rename + Save changes both the internal title and
the project folder name. Save shows the old/new paths for review before moving
the whole folder; it preserves contents and relative asset links and refuses
name collisions. Cancel leaves the pending title marked unsaved and the folder
untouched. Ordinary Save does not rename older project locations unexpectedly.
New (Ctrl+N) starts one blank slide; Open (Ctrl+O) selects the named project
folder. Unsaved renames display a dot and prompt before New, Open, or Close.
Cancel keeps the current presentation. Slide/object editing remain Milestone 3.
ZIP sharing is planned later; no archive format is needed for everyday editing.

To reopen in a fresh process, close Lectern, then launch and use Open, or pass
the folder (or its `deck.json`) as an argument:

```bash
./target/debug/lectern /absolute/path/to/my-project
```

No desktop file association has been installed. A headless validation command
works without opening a window and never rewrites the project:

```bash
./target/debug/lectern --check-project /absolute/path/to/my-project
```

Success reports schema, slide count, and element count. Malformed JSON, unsupported
schemas, invalid references/geometry/styles, and oversized files report an error.
On an open failure the existing window remains available. A conflicting save
preserves the external change; reopen it or choose Save As. On write failure keep
the app open and choose another writable folder. See `docs/PROJECT_FORMAT.md`
for schema limits, save guarantees, and current linked-asset limitations.

For repeatable native geometry checks, build the developer-only fixture helper
and choose two paths that do not already exist (parent folders must exist):

```bash
bash dev/cargo.sh build --locked --examples --bin lectern
./target/debug/examples/roundtrip_fixture .cache/milestone2-roundtrip
./target/debug/examples/roundtrip_fixture .cache/milestone2-blank blank
```

The helper refuses to replace an existing folder and compares the reopened deck
with its input, including fractional coordinates. After desktop approval, each
of these opens a separate fresh native process and closes automatically:

```bash
LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-blank ./target/debug/lectern
```

The diagnostic checks each element's computed rectangle against stored geometry,
math/fonts (when present), the internal-resource allowlist, previews, navigation,
and divider resizing. It captures only Lectern widgets. Snapshots are overwritten
by each run. It does not exercise physical keyboard input or native file-dialog
selection; the user checks those in acceptance.

For repeated New/Open lifecycle verification, after desktop approval:

```bash
G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_SWITCHES=1 LECTERN_VERIFY_PROJECT=.cache/milestone2-roundtrip ./target/debug/lectern
```

This runs three New/Open cycles through the actual handlers, requires the same
WebView object throughout, and checks blank/sample rendering and geometry against
the Rust model. Stale preview/readiness callbacks are cancelled by document
generation. The same sandboxed ephemeral WebKit setup stays active across project
changes. Warnings are not filtered, and GTK criticals abort this diagnostic.

Milestone 2 acceptance: save the three samples using a project name and parent
location; confirm a named child folder containing deck.json was created, without
empty assets/exports folders. Rename and save, review the paths, and confirm the
folder name changes. Close, restart, and open the renamed folder. Confirm all
slides/math/thumbnails/positions match. Also try New/Open, Save As, a colliding
name (must leave the other project intact), and cancelling an unsaved-change
prompt. Report any terminal warnings, including when they occurred. Stop for user
approval before Milestone 3.

## 8. Milestone 3 visual editor

See [Visual editor](../docs/VISUAL_EDITOR.md) for current controls, history limits,
the native diagnostic, and the user acceptance checklist. Use the same offline
build commands and separately approved host desktop launch described above.
No additional dependency or host tool is required.


## PDF figure development image (2026-11-21)

After manual installation approval, create the runtime-only descendant image:

```bash
podman build --pull=never --network=slirp4netns:allow_host_loopback=false --tag localhost/lectern-dev:milestone5-pdf --file dev/Pdf.Containerfile dev
bash dev/verify-container.sh
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
```

The first command downloads Ubuntu packages only into the image, using the
existing Milestone 1 image as its base and dev/ as the build context. It does
not install anything on the host. The approved plan installed libpoppler-glib8t64
and 17 dependencies, with zero upgrades/removals. No Rust crates were added.
Subsequent builds/tests remain offline with only the project mounted, read-only
Git metadata, no capabilities, no-new-privileges and no network.

Expected: verified image isolation, passing tests and a warning-free build. Keep
logs on failure; do not expand mounts or install host development packages. The
app uses the existing host libpoppler-glib.so.8 runtime, which was present before
this change and is excluded from host cleanup. Future packaging must declare
that runtime. Cleanup preview lists the PDF image before its WebKit parent;
its mocked safety tests cover the order. Never execute removal mode during
development.

## Video codec development image (approved 2026-11-21)

The existing PDF image decodes GIF and VP8 WebM but lacks the libav decoder used
by common H.264/AAC MP4 files. `dev/Media.Containerfile` adds only Ubuntu's
`gstreamer1.0-libav` package and its packaged dependencies to that existing image.
The observed APT simulation proposed 61 new container packages, zero upgrades or
removals. No host package is installed; the host already has this decoder.

The user approved and the following build succeeded from the narrow dev/ context:

```bash
podman build --pull=never --network=slirp4netns:allow_host_loopback=false --tag localhost/lectern-dev:video --file dev/Media.Containerfile dev
```

Observed: a labelled development-media image; all subsequent builds/tests stay offline.
If it fails, retain the output and diagnose without adding host packages or
broadening mounts. The PDF image is retained. The normal build/verification and
future cleanup wrappers now use the approved media image; cleanup
removal mode must never run during development.

The build installed 61 container packages with zero upgrades/removals. Strict
H.264 MP4 poster decoding passed in that image, alongside GIF/WebM. Isolation
checks passed with the same narrow mounts, non-root identity and offline policy.
No host packages or Rust dependencies were added.


## Milestone 7 exports

The existing verified video image builds exports offline; no packages or Cargo
crates were added. Export uses pre-existing Fontconfig, librsvg, Cairo SVG and
Poppler runtimes, plus the existing WebKit/GTK Print to File support. Future
packaging must declare these runtimes; they remain excluded from host cleanup.
No host font installation or desktop/printer settings changes are required.
See [export workflow and acceptance](../docs/EXPORT.md). The user approved native
export diagnostics including file printing, generated .cache fixtures, app-only
captures and muted local media. Physical printers and sound-output checks were
not requested. Normal build/test commands remain unchanged.


1.5 ownership/ZIP checks use `LECTERN_VERIFY_1_5=1` with the existing
`LECTERN_VERIFY_RENDER=1` opt-in. See [portable project checks](../docs/PORTABLE_PROJECTS.md).
Fixtures stay in .cache, Python stdlib independently verifies ZIPs, and a fresh
native child reopens extracted assets without their original links. Offline build,
muted app-only integration, no concurrent rebuild and no-install boundaries persist.
