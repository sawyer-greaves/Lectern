#!/usr/bin/env bash
# Host-side verification only: never pulls an image or installs software.
set -euo pipefail

fail() { printf 'Verification stopped: %s\n' "$*" >&2; exit 1; }

(( EUID != 0 )) || fail 'Run as your ordinary user, without sudo.'
command -v podman >/dev/null || fail 'Podman is not installed.'
repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
image=localhost/lectern-dev:video

rootless=$(podman info --format '{{.Host.Security.Rootless}}') ||
    fail 'Podman could not start. Run this from a normal Ubuntu terminal and retain the error.'
[[ $rootless == true ]] || fail 'Podman is not rootless.'
label=$(podman image inspect --format '{{index .Labels "org.lectern.project"}}' "$image") ||
    fail 'The development image is unavailable. Image building requires manual approval.'
[[ $label == Lectern ]] || fail 'The image is missing the expected project label.'

printf 'Host rootless Podman: verified\n'
podman run --pull=never --rm -i \
    --userns=keep-id:uid=10001,gid=10001 \
    --user=10001:10001 \
    --cap-drop=all \
    --security-opt=no-new-privileges \
    --network=none \
    --mount "type=bind,source=$repo_root,destination=/workspace" \
    --mount "type=bind,source=$repo_root/.git,destination=/workspace/.git,ro" \
    "$image" /bin/bash -s <<'CHECKS'
set -euo pipefail
fail() { printf 'Container check failed: %s\n' "$*" >&2; exit 1; }

[[ $(id -u) == 10001 && $(id -g) == 10001 ]] || fail 'Unexpected container user.'
grep -Eq '^NoNewPrivs:[[:space:]]+1$' /proc/self/status || fail 'NoNewPrivs is not set.'
for flag in CapEff CapBnd; do
    value=$(awk -v key="$flag:" '$1 == key {print $2}' /proc/self/status)
    [[ $value =~ ^0+$ ]] || fail "$flag is not zero."
done

workspace_options=$(findmnt --noheadings --output OPTIONS --target /workspace)
git_options=$(findmnt --noheadings --output OPTIONS --target /workspace/.git)
[[ ,$workspace_options, == *,rw,* ]] || fail 'Project is not writable.'
[[ ,$git_options, == *,ro,* ]] || fail 'Git metadata is not read-only.'

for path in /home/sawyer-greaves /run/user/1000 /var/run/docker.sock /run/podman/podman.sock; do
    [[ ! -e $path && ! -L $path ]] || fail "Unexpected host path: $path"
done
awk 'NR > 1 && $2 == "00000000" {bad=1} END {exit bad}' /proc/net/route ||
    fail 'A default IPv4 network route is present.'
for interface in /sys/class/net/*; do
    [[ ${interface##*/} == lo ]] || fail "Unexpected network interface: $interface"
done

printf '\nActual mounts (review for unexpected host user-data paths):\n'
findmnt --raw --noheadings --output TARGET,SOURCE,FSTYPE,OPTIONS
printf '\nUser mappings:\n'
cat /proc/self/uid_map /proc/self/gid_map
printf '\nCompiler and native library versions:\n'
rustc --version
cargo --version
pkg-config --modversion gtk4 libadwaita-1 webkitgtk-6.0
dpkg-query -W -f='${Package} ${Version}\n' libpoppler-glib8t64 gstreamer1.0-libav
[[ -r /usr/lib/x86_64-linux-gnu/libpoppler-glib.so.8 ]] || fail 'Poppler GLib runtime is missing.'
printf '\nContainer checks passed: user, capabilities, mounts, absent host paths, network, tools.\n'
CHECKS

printf '\nReview the mount output before recording isolation as verified.\n'
printf 'This checks the development container, not the parent desktop chat or external tools.\n'
