# Lectern Flatpak preparation

The user accepted final app polish and requested private packaging on 2026-11-21.
Offline building is now authorized. Installation/desktop integration and any new
downloads require review of the concrete scope before proceeding. The user subsequently requested a GitHub release handoff on 2026-11-22.
The user reported all rc.2 manual picker checks passed and requested the final
v1.0.0 release with binary, matching source and checksums. No Flathub publication. Earlier preparation alone did
not build or run the application.

## Approved decisions

- Permanent ID: `io.github.sawyer_greaves.Lectern`.
- Original Lectern code/docs/artwork: GPL-3.0-or-later (`LICENSE`, `LICENSING.md`).
- AppStream descriptive metadata: CC0-1.0 (`CC0-1.0.txt`).
- Initial target: private x86_64 Flatpak using GNOME Platform/SDK 51 and Rust
  SDK extension 26.08. No public Flathub listing. GitHub release publishing is authorized.
- The selected colored icon is installed unchanged from
  `assets/icons/candidates/podium-contrasting-edge.svg`; the blue-papers
  alternative stays in the source tree. A new matching symbolic icon is included.

## Inputs and preparation commands

From the repository root:

```bash
bash dev/check-flatpak-tools.sh
python3 packaging/flatpak/prepare.py
```

The first command inventories installed tools. The second creates a fresh
`.cache/flatpak/prepared-<id>/` containing a source copy, vendored cached Rust
dependencies, checksummed PDF dependency archives, license inventory/notices,
ready-to-build manifest and provenance/checksum record. It never compiles or
executes Lectern or dependency build scripts. Offline `cargo vendor` runs in the
existing rootless Podman image with no network or desktop access. No new tool,
crate or SDK downloads occur. Every attempt uses a new directory, preserving
previous inputs and failures.

The permanent ID is substituted in the snapshot's `src/main.rs` only. The
concurrent feature chat's working source retains its development ID. Review that
single substitution before the first build. Finalize the permanent ID in main
source later when the chats are coordinated; it determines app-owned data paths
and desktop identity. Existing development design-library data is not migrated
automatically into the Flatpak's private XDG directories.

The checked-in manifest deliberately points at `NOT-PREPARED`; use the generated
manifest beside `preparation.json`. Its archive sources are local paths, not
network URLs. Poppler 26.11.0 supplies the missing GLib SONAME 8; poppler-data
0.4.12 supplies PDF character maps. The two approved upstream archives are in
`.cache/flatpak/downloads/`, with URL, size and SHA-256 in `pdf-sources.json`.
They were downloaded over verified HTTPS; detached signature verification was
not performed. No third-party source was executed during inspection.

If these exact approved archives are absent on this development machine,
restore/verify them with the following command from the repository root. It
uses the existing image and downloads only the two size/hash-locked inputs.
It preserves mismatches for investigation and executes no downloaded code.
Do not use it to authorize new sources, versions or software installation.

```bash
podman run --pull=never --rm --http-proxy=false \
  --userns=keep-id:uid=10001,gid=10001 --user=10001:10001 \
  --cap-drop=all --security-opt=no-new-privileges \
  --network=slirp4netns:allow_host_loopback=false \
  --mount "type=bind,source=$PWD,destination=/workspace" \
  --mount "type=bind,source=$PWD/.git,destination=/workspace/.git,ro" \
  localhost/lectern-dev:video python3 packaging/flatpak/cache-pdf-sources.py
```

Poppler's recipe enables Cairo/GLib rendering, fonts, color management and image
decoding while disabling unused Qt/C++ frontends, command-line tools, HTTP,
signature backends, introspection and test programs. SDK headers for its selected
dependencies were inspected; configuration/compilation passed in the installed candidate.
The GPL and poppler-data Adobe/GPL notices are copied into prepared source and
installed by the future recipe. Rust notices are retained in vendor sources and
collected into `third-party-licenses.txt`; `crate-licenses.json` records SPDX
metadata and available notice files. Four WebKit binding crate archives omit
notice files; exact-commit MIT notices are supplied in `upstream-notices/` with
URL/commit/hash provenance in `upstream-notices.json`. Preparation stops on a
new missing notice rather than silently accepting it. This inventory is not a
legal audit.

After preparation, inspect freshness and integrity without building:

```bash
python3 packaging/flatpak/prepare.py --check .cache/flatpak/prepared-<id>
```

Expected: exit 0 and a checksum/source-match message. The check also rejects
runtime/SDK/Rust deployment changes since preparation. Active feature edits make
the snapshot stale by design. Rerun preparation once final source and Cargo.lock
are accepted. On error, preserve logs/inputs and diagnose it; do not delete old
snapshots, fetch crates, change the lockfile, broaden mounts or install tools as
a workaround. If a cached crate is missing, request approval for that exact fetch.

Local metadata inspection (no app build/execution):

```bash
desktop-file-validate packaging/flatpak/io.github.sawyer_greaves.Lectern.desktop
appstreamcli validate --no-net packaging/flatpak/io.github.sawyer_greaves.Lectern.metainfo.xml
flatpak-builder --show-manifest packaging/flatpak/io.github.sawyer_greaves.Lectern.json
```

Success is zero exits; AppStream may report nonfatal pedantic suggestions for a
private development preview. No screenshots, ratings or public release claims
have been fabricated. The development release entry follows Cargo's version;
the snapshot refreshes that version if final features change it. No broad JSON
file association is registered: Lectern's project format is a named directory,
and claiming every JSON file would be inappropriate. Open remains available in
the app and a file can be explicitly passed to the launcher.

## Proposed sandbox permissions

The recipe requests Wayland, X11 fallback with shared IPC, DRI graphics and
PulseAudio for the accepted media feature. These take effect only if the future
Flatpak is installed/run; no permission overrides are set during preparation.
It requests no network, home/host filesystem, unrestricted session/system bus,
camera, microphone device, USB or printer device access. PulseAudio can provide
audio capture as well as output; the manifest does not provide an output-only
guarantee. No sound/camera/mic test is authorized here.

Use portals for selected projects and external sources. Default portal access
does not establish durable directory grants or sibling-file access. Do not add
filesystem grants to conceal a broken project rename/watch workflow. Rust file
access, WebKit child sandboxing and imported-HTML isolation all need installed
acceptance later. The dev WebKit video workaround is preserved in app source;
it passed muted installed diagnostics in this GNOME runtime.

## Offline build and installed acceptance

After final feature acceptance, regenerate/check one snapshot and review its
manifest and permissions. Confirm runtime/SDK/extension commits still match the
recorded environment; investigate changes before building. Then, with explicit
authorization, a build can use this command (replace `<id>`):

```bash
flatpak-builder --sandbox --ccache --disable-rofiles-fuse --disable-download --jobs=2 --default-branch=stable \
  --state-dir=.cache/flatpak/builder-state \
  --repo=.cache/flatpak/repo \
  .cache/flatpak/build-<id> \
  .cache/flatpak/prepared-<id>/io.github.sawyer_greaves.Lectern.json
```

`--ccache` uses the already-installed SDK compiler cache, retained under the
project-local builder state; it installs no host tool.

`--disable-rofiles-fuse` uses ordinary copies instead of a FUSE cache optimization
that cannot mount in this development environment; it does not change the app
sandbox. `--jobs=2` bounds compilation concurrency.

Lectern’s module supplies `RUSTFLAGS="-L native=/app/lib"` so its direct Rust
Poppler FFI links the bundled library rather than relying on SDK library paths.

The private recipe uses `build-options.strip: true`: installed ELF binaries
are stripped with the existing GNU `strip`; no separate debug-symbol extension
is generated. This avoids requiring the absent host `eu-strip`/`eu-elfcompress`
utilities. A local SDK C-fixture build verified this option before retrying Lectern.

This is an actual compile/export, not a preparation check. The build directory
must be new; do not add force-clean. No automatic install or dependency fetching.
If missing SDK/library/source errors occur, retain the logs and request narrow
fixes; do not disable WebKit sandboxing or grant host/network access.

Installed acceptance is separate: initial launch/icons, new/open/save/reopen,
project-folder portals, rename/Save As/overwrite protection, linked static/PDF/
video/HTML companion monitoring including atomic replacement, missing/relink,
design library/XDG storage, fonts/math, HTML/PDF export, codecs and presenter
notes privacy/navigation/Escape. Exercise actual portal grants after restart.
Use the existing feature guides in `docs/` as the workflow checklist. Hardware
display/audio/printer tests need their separately scoped authorization.

For the authorized GitHub release, create the bundle after installed checks.
The user accepted rc.2 real-picker testing on 2026-11-22:

```bash
flatpak build-bundle .cache/flatpak/repo \
  .cache/flatpak/Lectern-1.0.0-x86_64.flatpak \
  io.github.sawyer_greaves.Lectern stable
```

Choose the filename's version from the accepted source. Keep the exact prepared
source/vendor/archive/license inputs alongside the binary and provide matching
source to recipients as required by the dependency licenses. Do not ship the
local `preparation.json` without reviewing host paths/provenance. App bundles do
not include GNOME runtimes; offline destination setup must be planned separately.
No signing key, remote repository, MIME registration or release publication has
been created by this preparation.


## Runtime font enumeration workaround

The installed GNOME 51 runtime exposed host WOFF faces with empty family names.
A WebKit child backtrace located a startup spin in Skia/Fontconfig family
enumeration, matching [WebKit bug 326509](https://bugs.webkit.org/show_bug.cgi?id=326509).
The recipe installs `fonts.conf` as `/app/etc/fonts/local.conf` to exclude
WOFF/WOFF2 from installed-font enumeration while preserving TTF/OTF faces.
This location is visible inside WebKit's child sandbox; user-specific app config
is not sufficient. No host font or sandbox permissions change. CSS-loaded
webfonts (including bundled KaTeX) remain separately verified by native checks.
Reassess this narrow workaround when the runtime incorporates the upstream fix.


Installed diagnostics should launch from the app's private data directory and use
`LECTERN_VERIFY_DIRECTORY=<absolute disposable portal path>` for fixtures.
Rust getcwd can fail inside the document-portal mount even when explicit paths
work. The developer helper `examples/portal-filesystem-check.rs` exercises the
same project I/O through an explicit granted parent without WebKit. It retains
uniquely named test projects; it does not grant access or replace picker testing.

A project opened with only a root-directory grant needs its containing folder
selected once during Rename and Save. The confirmation explains this additional
picker; only the selected containing folder is granted. The app validates portal
origin paths and exact saved revision before rebasing to that alias. Test wrong
parent selection and cancellation as well as successful rename. Projects created
under a previously granted parent use the existing direct rename path.


Release inputs also retain the exact installed Rust standard-library copyright
bundle, copied from the pinned SDK extension and checksummed in preparation.json.
It is installed under /app/share/licenses/rust-standard-library. No download or
host-wide license/config changes. Public source archives omit preparation.json
(host-local paths) and use sanitized build metadata and relative checksums.


## Current 1.3 release authorization — 2026-11-23

The user explicitly requested finishing/pushing 1.3, creating its GitHub release
and installing the exact current Flatpak. This supersedes the earlier no-install
boundary for this version. Use existing offline inputs and unchanged sandbox;
no new downloads, Flathub publication or separate login. Verify the exact bundle
in the installed app, retain matching source/notices/checksums and preserve prior
releases/data/development app. See NOTES.md for observed results. The new 1.4
handoff is ordered object appearances only; it does not authorize automatic
1.4 publication or replacement installation.


## Current 1.5 release authorization — 2026-11-24

User explicitly requested the finished 1.5 work as a GitHub release. Publish a
matching 1.5.0 bundle/prepared source/notices/checksums after validation. No
installation was requested: preserve the installed1.3.0 and its origin. This
supersedes the older per-version publication gate above, without inheriting 1.3's
installation request. Native + uninstalled Platform-runtime checks are release
evidence; do not claim new installed/real-picker/hardware acceptance.
Use existing offline inputs and identical finish-args. Export into a fresh,
unregistered .cache/flatpak/repo-v150-<id> so building does not update the installed
app's local origin. Preserve existing repos/builds/releases, and do not add a
remote or install/update a runtime/app. No Flathub or 1.6 work.

## Current1.7 release authorization — 2026-11-25

The user explicitly requested a GitHub1.7.0 release and will manually install and
run acceptance from GitHub. After final checks, freeze validated source and build
with the existing offline inputs and unchanged finish-args. Use a fresh,
unregistered `.cache/flatpak/repo-v170-<id>`; never export into the installed app's
origin. Verify source/bundle/metadata/commit/digests and uninstalled Platform51
runtime behavior, then publish matching artifacts and installation instructions.
No installation/update or new downloads, remotes, keys or Flathub integration.
See SPEC66 and docs/RELEASE_1_7.md. Installed/picker/hardware acceptance is the
user's next step; publication does not claim it has passed.
