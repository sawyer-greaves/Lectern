#!/usr/bin/env bash
# Use the existing build image; no Codex login or desktop access is needed.
set -euo pipefail
fail() { printf 'Container build stopped: %s\n' "$*" >&2; exit 1; }

if [[ ${1:-} == --help || ${1:-} == -h ]]; then
    printf 'Usage: bash dev/cargo.sh <cargo arguments...>\n'
    printf '       bash dev/cargo.sh --fetch\n'
    printf '       bash dev/cargo.sh --resolve\n'
    printf 'Cargo commands run offline by default, inside the local development image.\n'
    printf -- '--fetch generates a missing lockfile and downloads locked dependencies.\n'
    printf -- '--resolve allows manifest dependency changes to update Cargo.lock and fetches them.\n'
    printf 'Dependency downloads require manual approval. This script never pulls images.\n'
    exit 0
fi
(( EUID != 0 )) || fail 'Run as your ordinary user, without sudo.'
(($#)) || fail 'Specify a Cargo command, such as build --locked, or --fetch.'
repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
rootless=$(podman info --format '{{.Host.Security.Rootless}}') || fail 'Cannot initialize Podman.'
[[ $rootless == true ]] || fail 'Podman is not rootless.'
image=localhost/lectern-dev:video
labels=$(podman image inspect --format '{{index .Labels "org.lectern.project"}}/{{index .Labels "org.lectern.role"}}' "$image") ||
    fail 'The development image is unavailable. Image installation requires manual approval.'
[[ $labels == Lectern/development-media ]] || fail 'Unexpected development image labels.'

options=(--pull=never --rm --http-proxy=false
    --userns=keep-id:uid=10001,gid=10001 --user=10001:10001
    --cap-drop=all --security-opt=no-new-privileges
    --env CARGO_BUILD_JOBS=2
    --env LECTERN_REQUIRE_MP4=1
    --mount "type=bind,source=$repo_root,destination=/workspace"
    --mount "type=bind,source=$repo_root/.git,destination=/workspace/.git,ro")

if [[ $1 == --fetch || $1 == --resolve ]]; then
    (($# == 1)) || fail 'Dependency download modes do not accept extra commands.'
    printf 'Dependency download: network enabled only for this manually approved step.\n'
    if [[ $1 == --resolve ]]; then
        exec podman run "${options[@]}" \
            --network=slirp4netns:allow_host_loopback=false "$image" cargo fetch
    fi
    exec podman run "${options[@]}" \
        --network=slirp4netns:allow_host_loopback=false "$image" /bin/bash -c \
        'set -euo pipefail; if [[ ! -f Cargo.lock ]]; then cargo generate-lockfile; fi; cargo fetch --locked'
fi

exec podman run "${options[@]}" --network=none "$image" cargo --offline "$@"
