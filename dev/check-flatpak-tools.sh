#!/usr/bin/env bash
# Local inventory only: no downloads, installations, builds or app launches.
set -euo pipefail

if (($#)); then
    printf 'Usage: bash dev/check-flatpak-tools.sh\n' >&2
    exit 2
fi
missing=0
for tool in flatpak flatpak-builder appstreamcli desktop-file-validate; do
    if command -v "$tool" >/dev/null 2>&1; then
        printf 'FOUND %s: %s\n' "$tool" "$(command -v "$tool")"
    else
        printf 'MISSING tool: %s\n' "$tool"
        missing=1
    fi
done
if command -v flatpak >/dev/null 2>&1; then
    flatpak --version
    for ref in org.gnome.Platform//51 org.gnome.Sdk//51 org.freedesktop.Sdk.Extension.rust-stable//26.08; do
        if flatpak info "$ref" >/dev/null 2>&1; then
            printf 'FOUND ref: %s\n' "$ref"
            flatpak info --show-commit "$ref"
        else
            printf 'MISSING ref: %s\n' "$ref"
            missing=1
        fi
    done
fi
if command -v flatpak-builder >/dev/null 2>&1; then
    flatpak-builder --version
fi
if ((missing)); then
    printf 'Tool preparation incomplete. See docs/FLATPAK_PREPARATION.md.\n'
    exit 1
fi
printf 'Tool inventory complete; SDK library compatibility and app packaging remain untested.\n'
