# Packaging discussion after Milestone 7

The user primarily builds Lectern for personal Linux use, currently on Ubuntu/
Debian-derived systems, with current Fedora or Arch systems also possible.
Milestone 7 is accepted. This is a recommendation and planning note, not permission
to start Milestone 8, install tools, add integrations or publish anything.

## Recommendation

Keep Flatpak as the preferred next packaging target for that mix of machines.
Personal use does not require publishing to Flathub: local/private bundles can be
installed directly. The important benefit is a consistent runtime across distro
families, especially for Lectern's GTK4/Libadwaita, WebKitGTK, GStreamer codecs,
Poppler, librsvg and font stack. That reduces the host-library variation already
observed during development. This is an engineering inference for Lectern, not
a claim that packaging or codec behavior has been verified in Flatpak yet.

[Flatpak concepts](https://docs.flatpak.org/en/latest/basic-concepts.html) describe
its distribution-independent runtimes and sandbox/portal model.
[Single-file bundles](https://docs.flatpak.org/en/latest/single-file-bundles.html)
can be installed privately without a public app listing. Bundles do not include
their runtimes/dependencies, so preparing a second machine or fully offline
installation needs those available too. A small private repository is an option
later if convenient updates matter more than copying bundles manually.

| Choice | Fit for your use | Main cost |
|---|---|---|
| Private Flatpak | Recommended for current Ubuntu/Fedora/Arch | Initial runtime/SDK setup and portal/link/restart testing |
| Native .deb | Sensible if committing to a small set of Debian/Ubuntu releases | Host dependency versions; it does not install natively on Fedora/Arch |
| Local executable/build | Good for development or one controlled machine | Every host must provide compatible native libraries/codecs; manual updates/integration |
| AppImage | Possible single-file alternative | Still requires deliberate compatibility and dependency/plugin bundling, especially for WebKit/media |

Debian packages declare required shared libraries and versions; “Debian-based”
alone does not make a binary built on a newer release compatible with all older
ones. See [Debian package relationships](https://www.debian.org/doc/debian-policy/ch-binary.html).
AppImage's own [build guidance](https://docs.appimage.org/reference/best-practices.html)
requires targeting an appropriately old base and bundling the libraries that
cannot be assumed on destination systems. Given Lectern's stack, it is not
obviously less work than Flatpak. No AppImage or .deb build has been attempted.

## What still has to be proven in Milestone 8

A runtime/sandbox is useful only if the app still works. Test chosen project
folders, linked figures/videos/logos, directory watches after atomic source
replacement, relinking, Save As/rename, fresh reopen, fonts, offline math and
HTML/PDF export through actual installed portal permissions. Avoid blanket home
access; don't hide a broken linked-file workflow by granting unrestricted mounts.
Verify media codec availability and the current WebKit video rendering workaround
inside the chosen runtime. Keep the development container workflow separate from
the installed app's sandbox: they solve different problems.

Before starting, choose supported architectures/current distro targets, a stable
application ID, private bundle vs private-repository delivery, runtime/SDK versions
and exact permissions. Present any needed downloads/installations/desktop changes
for manual approval. No separate CLI login, public release or Flathub submission
is a prerequisite. Preserve the accepted native app while the installed build is
tested. The current development executable remains a fallback during that work.
