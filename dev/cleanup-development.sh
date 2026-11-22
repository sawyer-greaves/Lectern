#!/usr/bin/env bash
# Future host cleanup. Preview is the default; never run the whole script as root.
set -euo pipefail

usage() {
    cat <<'HELP'
Usage: bash dev/cleanup-development.sh [--dry-run | --apply] [--remove-image]

Default: preview removal of the 30 packages newly installed for Lectern on
2026-11-20/21, skipping packages already absent. No sudo or removals in preview.

  --apply         Require an interactive typed confirmation, then use sudo
                  and APT's own confirmation to remove the previewed packages.
  --remove-image  Also preview/remove the named Lectern development images,
                  after checking their project/role labels. Never force.
  --help          Show this help.

Use only on the Ubuntu machine where these tools were installed for Lectern,
after the finished app works independently of this development environment.
Do not remove tools you now use for other projects. Review the package plan.
No autoremove, purge, system prune, volume deletion, project deletion, or
removal of pre-existing tools such as Git, Flatpak, GCC, Meson, or Ninja.
HELP
}
fail() { printf 'Cleanup stopped: %s\n' "$*" >&2; exit 1; }

mode=preview
selected_mode=
remove_image=false
for option in "$@"; do
    case "$option" in
        --dry-run)
            [[ $selected_mode != apply ]] || fail 'Choose --dry-run or --apply.'
            selected_mode=preview ;;
        --apply)
            [[ $selected_mode != preview ]] || fail 'Choose --dry-run or --apply.'
            selected_mode=apply; mode=apply ;;
        --remove-image) remove_image=true ;;
        --help|-h) usage; exit 0 ;;
        *) usage >&2; fail "Unknown option: $option" ;;
    esac
done
(( EUID != 0 )) || fail 'Run as your ordinary user; the script requests sudo only for package removal.'

# Provenance: /var/log/apt/history.log, Start-Date 2026-11-20 21:24:54,
# Commandline: apt-get install podman uidmap slirp4netns. All entries were new
# in that transaction, also verified against the pre-install simulation.
# Architecture qualifiers prevent selecting a future foreign-architecture copy.
# Flatpak preparation provenance: /var/log/apt/history.log, Start-Date
# 2026-11-21 22:12:01, apt-get install --no-install-recommends flatpak-builder.
# These seven packages were absent in the recorded pre-install baseline and
# are all NEW in that transaction. Pre-existing Flatpak/runtime tools excluded.
tracked_packages=(
    aardvark-dns:amd64 buildah:amd64 catatonit:amd64 conmon:amd64
    containers-storage:amd64 criu:amd64 crun:amd64 fuse-overlayfs:amd64
    golang-github-containers-common:all golang-github-containers-image:all
    libcompel1:amd64 libcriu2:amd64 libnet9:amd64 libprotobuf-c1:amd64
    libslirp0:amd64 libsubid5:amd64 netavark:amd64 passt:amd64 podman:amd64
    python3-protobuf:amd64 python3-pycriu:all slirp4netns:amd64 uidmap:amd64
    appstream-compose:amd64 debugedit:amd64 flatpak-builder:amd64
    gir1.2-flatpak-1.0:amd64 libappstream-compose0:amd64 libflatpak0:amd64
    ostree:amd64
)
packages=()
declare -A allowed=() planned=()
for package in "${tracked_packages[@]}"; do
    if status=$(dpkg-query -W -f='${db:Status-Status}' "$package" 2>/dev/null) &&
        [[ $status == installed ]]; then
        packages+=("$package")
        allowed["$package"]=$package
        allowed["${package%:*}"]=$package
    fi
done

# Override automatic removal/purge/yes settings in a user's APT configuration.
apt_options=(--no-auto-remove --no-install-recommends
    -o APT::Get::Purge=false -o APT::Get::Assume-Yes=false)
if ((${#packages[@]})); then
    printf 'APT preview: only packages recorded as newly installed for Lectern.\n'
    if ! plan=$(LC_ALL=C apt-get --simulate "${apt_options[@]}" remove "${packages[@]}" 2>&1); then
        printf '%s\n' "$plan" >&2
        fail 'APT simulation failed. Nothing removed; retain the error for review.'
    fi
    printf '%s\n' "$plan"
    while read -r action package _; do
        case "$action" in
            Remv)
                [[ -n ${allowed[$package]+present} ]] ||
                    fail "APT would remove an unrecorded package: $package. Nothing removed."
                planned["${allowed[$package]}"]=1
                ;;
            Inst|Conf|Purg)
                fail 'APT proposed installation, configuration, or purging. Nothing removed.'
                ;;
        esac
    done <<< "$plan"
    ((${#planned[@]} == ${#packages[@]})) ||
        fail 'APT did not report exactly the expected removals. Nothing removed.'
else
    printf 'None of the recorded host packages are currently installed.\n'
fi

image_names=()
image_ids=()
image_roles=()
image_labels='{{index .Labels "org.lectern.project"}}/{{index .Labels "org.lectern.role"}}'
if $remove_image && command -v podman >/dev/null; then
    rootless=$(podman info --format '{{.Host.Security.Rootless}}') ||
        fail 'Cannot inspect Podman. Use a normal Ubuntu terminal and retain the error.'
    [[ $rootless == true ]] || fail 'Image cleanup requires rootless Podman.'
    # Media descends from PDF/WebKit; WebKit and the optional agent share Milestone 0.
    for role in development-media development-pdf development-webkit development-agent development; do
        case "$role" in
            development-media) image=localhost/lectern-dev:video ;;
            development-pdf) image=localhost/lectern-dev:milestone5-pdf ;;
            development-webkit) image=localhost/lectern-dev:milestone1 ;;
            development-agent) image=localhost/lectern-agent:milestone0 ;;
            development) image=localhost/lectern-dev:milestone0 ;;
        esac
        if podman image exists "$image"; then
            labels=$(podman image inspect --format "$image_labels" "$image")
            [[ $labels == "Lectern/$role" ]] || fail 'Image labels do not match the expected Lectern role.'
            image_id=$(podman image inspect --format '{{.ID}}' "$image")
            [[ -n $image_id ]] || fail 'Could not determine the image ID.'
            image_names+=("$image"); image_ids+=("$image_id"); image_roles+=("$role")
            printf '\nOptional image removal: %s (%s)\n' "$image" "$image_id"
        else
            result=$?
            (( result == 1 )) || fail 'Image inspection failed. Nothing removed.'
            printf '\nImage already absent: %s\n' "$image"
        fi
    done
elif $remove_image; then
    printf '\nPodman is absent; image cleanup must wait until it is available.\n'
    fail 'Cannot perform the requested image inspection. Nothing removed.'
fi

if [[ $mode == preview ]]; then
    printf '\nPREVIEW ONLY: no software, images, caches, or project files removed.\n'
    printf 'To remove later, review this plan and rerun with --apply.\n'
    exit 0
fi
if ((${#packages[@]} == 0 && ${#image_names[@]} == 0)); then
    printf 'Nothing to remove.\n'
    exit 0
fi

# Uninstalling an engine with existing containers can interrupt other work.
# Do not stop or delete containers automatically, even if they are stopped.
if command -v podman >/dev/null; then
    rootless=$(podman info --format '{{.Host.Security.Rootless}}') ||
        fail 'Cannot inspect Podman before cleanup. Nothing removed.'
    [[ $rootless == true ]] || fail 'Cleanup requires rootless Podman.'
    containers=$(podman container ls --all --quiet) || fail 'Cannot list containers.'
    [[ -z $containers ]] || fail 'Podman has containers. Review them manually before removing its tools.'
fi
[[ -t 0 ]] || fail '--apply requires an interactive terminal. Nothing removed.'
printf '\nProceed only when these tools are unnecessary for all your work.\n'
printf 'APT will show a fresh plan and ask again; decline if it differs.\n'
read -r -p 'Type REMOVE LECTERN DEVELOPMENT TOOLS to continue: ' confirmation ||
    fail 'Confirmation was not received. Nothing removed.'
[[ $confirmation == 'REMOVE LECTERN DEVELOPMENT TOOLS' ]] || {
    printf 'Cancelled. Nothing removed.\n'; exit 0;
}

for index in "${!image_names[@]}"; do
    image=${image_names[$index]}
    current_id=$(podman image inspect --format '{{.ID}}' "$image")
    current_labels=$(podman image inspect --format "$image_labels" "$image")
    [[ $current_id == "${image_ids[$index]}" && $current_labels == "Lectern/${image_roles[$index]}" ]] ||
        fail 'The image changed since the preview. Rerun the preview.'
    # No --force or --all. Other tags, parent images, and all volumes stay intact.
    podman image rm --no-prune "$image" ||
        fail 'Image removal failed; no host packages removed. Retain the error.'
done
if ((${#packages[@]})); then
    sudo -- env LC_ALL=C apt-get "${apt_options[@]}" remove "${packages[@]}"
fi
printf '\nRequested cleanup finished. Project files, caches, and unrelated tools were not removed.\n'
