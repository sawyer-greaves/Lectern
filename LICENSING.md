# Lectern licensing

Lectern's original application code, documentation and artwork are licensed
under the GNU General Public License, version 3 or (at your option) any later
version, as approved by the project owner on 2026-11-21. See [LICENSE](LICENSE).
This software is provided without warranty, as described in that license.

The descriptive AppStream metadata in `packaging/flatpak/*.metainfo.xml` is
dedicated to the public domain under CC0-1.0. See
<https://creativecommons.org/publicdomain/zero/1.0/legalcode>.

Third-party software, fonts, data and notices retain their own licenses.
This grant does not relicense dependencies or imported user content. Bundled
KaTeX has its original MIT notice in `assets/vendor/katex/LICENSE`.
Cached Plotly/mpld3/D3 compatibility fixtures are development inputs, not
application dependencies, and are excluded from packaging source snapshots.

The Flatpak recipe bundles Poppler and poppler-data with their upstream notices.
Poppler's README explains its GPL requirements; poppler-data includes separate
Adobe and GPL notices. The preparation workflow retains the complete archives
and vendored crate notices. Rust crate license metadata is inventoried in the
prepared inputs; the installed Rust SDK standard-library copyright/license
notices are also retained and installed. GNOME runtime components retain their
upstream licenses.

Before distributing any binary, retain its exact corresponding source,
dependency sources, license notices and build instructions. The prepared local
inputs support that step; no public release or source publication is implied.
