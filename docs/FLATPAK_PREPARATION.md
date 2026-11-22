# Flatpak tool preparation — 2026-11-21

The user initially requested tool preparation, then explicitly authorized all
remaining packaging preparation except building/testing the app. Actual app
build, installation, launch, tests and distribution remain on hold. The feature
chat's source edits are preserved.

## Packaging files prepared

See [the packaging handoff](../packaging/flatpak/README.md) for exact commands,
permissions, offline source preparation and future acceptance. The permanent ID
`io.github.sawyer_greaves.Lectern`, GPL-3.0-or-later application license and
CC0-1.0 AppStream metadata were explicitly approved. The approved Poppler 26.11.0
and poppler-data 0.4.12 source archives have been cached with SHA-256 records;
no upstream build scripts were executed. The manifest bundles the missing PDF
library rather than installing host development packages.

The source preparation command vendors cached Cargo inputs without network or
compilation. It creates a separate source copy and applies the permanent ID only
there, with source/checksum freshness checks for changes made by the feature
chat. Readiness of these inputs does not establish a successful application
build or installed sandbox behavior.

## Verified readiness — 2026-11-21

The user completed the approved terminal installation. The local tool checker
now passes (exit 0): Flatpak 1.16.6, Flatpak Builder 1.4.8, AppStream and desktop
file validation tools, GNOME Platform/SDK 51 and Rust extension 26.08 are present.
Installed SDK/Rust commits match the observed candidates recorded below.

A headless SDK probe with network/IPC sharing, devices, host/home filesystem
access, session/accessibility buses and document portals disabled observed:

| Tool or library | Verified version |
| --- | --- |
| Rust / Cargo | 1.98.0 / 1.98.0 |
| C compiler | GCC 16.2.0 |
| GTK / Libadwaita | 4.24.1 / 1.10.0 |
| WebKitGTK 6 | 2.54.3 |
| librsvg | 2.63.2 |
| GStreamer core/app/pbutils/video | 1.28.6 |

`make`, `pkg-config`, `python3` and `glib-compile-resources` are available.
The initial command-sandbox attempt could not create a namespace; the narrow
approved command escalation ran the same restricted headless check successfully.
No system settings or Flatpak overrides were changed.

**Known packaging dependency:** neither GNOME SDK 51 nor Platform 51 contains
`libpoppler-glib.so.8` or the Poppler GLib pkg-config module. Lectern links this
library for PDF figures/export. A source-built Poppler GLib module and its
necessary dependencies must be included in the future manifest. Poppler source
downloads were subsequently approved and cached for the packaging recipe; no
Poppler build has been performed. This is an
application packaging dependency, not another missing host development tool.

Read-only deployed-file inspection found Lectern's Cairo, librsvg, WebKitGTK and
GStreamer core/app/pbutils SONAMEs in both SDK and runtime. Playback, app, libav,
VPx and MP4-demux plugin files are present. This does not establish actual media
playback or codec coverage in Lectern's future installed sandbox.

APT history confirms all seven approved Builder packages were newly installed
on 2026-11-21, transaction 22:12:01–22:12:03 (timestamps as recorded by APT).
Flatpak history confirms Rust, SDK Locale and SDK deployment. Cleanup now tracks
only the seven verified new APT packages in addition to its original 23; existing
Flatpak, portal and desktop tools/runtimes remain excluded. SDK ref removal is
not automated. Do not run cleanup removal during development.

At the tool-verification checkpoint no Lectern compilation, manifest, build,
export, installation or launch was performed. A manifest was subsequently
authorized/prepared as described above; application builds remain on hold. Tool preparation is verified; application packaging and sandbox
acceptance remain future authorized work.

## Observed baseline

Ubuntu 26.04.1, x86_64; Flatpak 1.16.6; existing system Flathub remote.
GNOME Platform 50 and 51 are already installed. Bubblewrap 0.11.1,
AppStream 1.1.2, desktop-file-utils 0.28, xdg-desktop-portal and its GNOME backend
are already installed. Preserve these pre-existing tools and runtimes.
At this pre-install baseline, Builder, GNOME SDK and the Rust extension were absent.
Approximately 118 GiB was available on the project/system filesystem.

Read-only Flathub queries confirmed these candidates:

| Item | Purpose | Observed download / installed size |
| --- | --- | --- |
| `org.gnome.Sdk/x86_64/51` | GNOME headers and build tools | 876.3 MB / 2.5 GB |
| `org.freedesktop.Sdk.Extension.rust-stable/x86_64/26.08` | Rust compiler and Cargo | 557.1 MB / 2.0 GB |
| Ubuntu `flatpak-builder` 1.4.8-1 | Build driver | See APT's transaction summary |

Sizes can change and exclude related extensions/locales. The Rust extension
reports Rust 1.98.0, above Cargo.toml's 1.93 minimum. GNOME Platform 51 metadata
uses Freedesktop 26.08 extensions. These checks establish a candidate tool stack;
they do not prove an SDK build or runtime compatibility.

SDK commit observed: `7e690e58a3e96e81e1344139ef8906cee3cc28e56578a895e7bae91e37098020`.
Rust commit observed: `14774cebefeaa23a41f088a9f8ad61e98c1a32f605a3aee655744d59fe414ebc`.
Record actual installed commits after installation; branch names receive updates.

## Installation history — completed by the user

The user explicitly approved these tools on 2026-11-21. Attempts from this chat
could not complete because of the execution environment, so the user ran
the commands below in a normal terminal and installation is now verified. Do not
reinstall these tools merely to follow this guide. The installation uses the
existing system Flathub remote, avoiding a second remote or developer IDE. A system installation may require authentication.
Do not bypass an authentication prompt.

```bash
apt-get --simulate --no-install-recommends install flatpak-builder
sudo apt-get install --no-install-recommends flatpak-builder
flatpak install --system flathub org.gnome.Sdk//51 org.freedesktop.Sdk.Extension.rust-stable//26.08
bash dev/check-flatpak-tools.sh
```

The first command previews the host package transaction. The second installs the
build driver. The third downloads development runtimes, without packaging Lectern.
The final command checks local tools/refs and prints their commits; exit 0 means
the inventory is complete. Exit 1 lists missing prerequisites. The terminal
commands include no `-y`, automatic
updates, broad overrides, desktop launch or Lectern installation. The approved
chat attempt used `--noninteractive` for Flatpak to avoid an invisible prompt.

APT simulation observed seven NEW packages, zero upgrades/removals:
`appstream-compose`, `debugedit`, `flatpak-builder`, `gir1.2-flatpak-1.0`,
`libappstream-compose0`, `libflatpak0`, `ostree`. Recheck before approval/execution
if the package index changes. Preserve transaction logs and record installation
provenance when updating `dev/cleanup-development.sh` and its mocked tests.
Do not add proposed packages to its removal list before they are installed.
Preserve all pre-existing Flatpak packages and finished-app runtimes. SDK/extension
cleanup later needs an explicit reviewed plan; never run global unused/prune or
cleanup removal during development.

If installation fails, retain the error and retry only the failed approved step
after diagnosis. Do not disable sandboxing, add repositories, change system
settings, install host Rust/GTK development packages or broaden permissions.
The original metadata queries failed DNS within the command sandbox; a narrowly
approved `flatpak remote-info` retry succeeded. The approved follow-up attempted
both installations:

- `sudo -n apt-get install --no-install-recommends flatpak-builder` exited 1:
  this process has the “no new privileges” flag, so sudo cannot become root.
  No APT package was installed.
- `flatpak install --system --noninteractive flathub org.gnome.Sdk//51 org.freedesktop.Sdk.Extension.rust-stable//26.08`
  exited 1: the Rust extension staging `revokefs-fuse` mount/unmount was denied.
  Neither requested ref was installed; partially downloaded cache data may remain.

No restrictions were disabled or privileged helper substituted. The
local tool checker exited 1 before the terminal installation. The successful
follow-up and verified package provenance are recorded above.

## Verification after approved installation

The completed checks above verified Rust/Cargo, `glib-compile-resources` and
pkg-config versions for `gtk4`, `libadwaita-1`, `webkitgtk-6.0`, `librsvg-2.0`,
`gstreamer-1.0`, `gstreamer-app-1.0` and `gstreamer-video-1.0`. The Poppler GLib
check established its absence, recorded above. Check the exact runtime SONAMEs
used in src/pdf_figure.rs, src/export_vector.rs and src/video.rs. An SDK library
alone does not prove the corresponding runtime library or decoder exists.
Use no network, desktop sockets or personal-directory access for this check.
Do not run a Lectern build as a tool check.

No Cargo source-generator installation is needed now. The official Flatpak
Cargo tooling also supports a vendored source tarball. After feature work freezes
Cargo.lock, prepare locked vendor inputs using the existing rootless development
container and cached crates; any missing downloads need approval. Build offline
inside the SDK later, rather than reusing the Ubuntu-linked development binary.
Keep downloaded test-only Plotly/mpld3 inputs out of application dependencies.

## Handoff when the user authorizes packaging

1. Accept final features and freeze the source/lockfile checkpoint. Choose a
   stable application ID (current development ID is `org.example.Lectern.Devel`)
   and confirm private x86_64 delivery. No public listing is required.
2. Add the reviewed manifest, desktop entry, AppStream metadata, selected icon
   and symbolic icon; choose a project license/metadata license explicitly.
   Validate desktop/AppStream files locally before installing anything.
3. Inventory the chosen runtime's exact shared libraries, fonts, GStreamer
   decoders and WebKit helpers. Add only genuinely missing libraries/extensions.
   Verify PDF, SVG and MP4/WebM/GIF support in the installed app later.
4. Vendor the final locked Rust dependencies and build with network disabled.
   Agree on narrow Wayland/fallback display, GPU, media and portal permissions.
   Preserve WebKit child sandboxing. Do not grant home/host filesystem access,
   session-bus access or network access to make a failing workflow pass.
5. With explicit installation/testing authorization, test real project-folder
   portals, linked static/video/HTML companion files, atomic source replacement
   and watching, missing/relink, restart, Save As/rename, design-library storage,
   HTML/PDF export, fonts/math, presenter privacy/Escape and offline isolation.
   Existing native diagnostics do not establish Flatpak portal behavior.
6. Only after acceptance create a private bundle/repository. A single-file app
   bundle does not contain its GNOME runtime; destination/offline machines need
   the runtime and applicable extensions too. No release publication is implied.

Sources: [Flatpak build introduction](https://docs.flatpak.org/en/latest/building-introduction.html),
[official Cargo tooling](https://github.com/flatpak/flatpak-builder-tools/blob/master/cargo/README.md),
[builder reference](https://docs.flatpak.org/en/latest/flatpak-builder-command-reference.html),
and local/remote Flatpak metadata inspected on the date above.
