#!/usr/bin/env bash
# Run this manually in Ubuntu Terminal after the agent image is approved/built.
# This does not reconnect or migrate an existing desktop chat.
set -euo pipefail
fail() { printf 'Agent startup stopped: %s\n' "$*" >&2; exit 1; }

mode=${1:-start}
case "$mode" in
    start|--login|--check) ;;
    --help|-h)
        printf 'Usage: bash dev/run-agent.sh [start | --login | --check]\n'
        printf -- '--check: offline executable check. --login: user-initiated device login.\n'
        exit 0 ;;
    *) fail "Unknown mode: $mode" ;;
esac
(($# <= 1)) || fail 'Unexpected extra arguments.'
(( EUID != 0 )) || fail 'Run as your ordinary user, without sudo.'
repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
rootless=$(podman info --format '{{.Host.Security.Rootless}}') || fail 'Cannot initialize Podman.'
[[ $rootless == true ]] || fail 'Podman is not rootless.'
image=localhost/lectern-agent:milestone0
labels=$(podman image inspect --format '{{index .Labels "org.lectern.project"}}/{{index .Labels "org.lectern.role"}}' "$image") ||
    fail 'The agent image is unavailable. Its preparation requires manual approval.'
[[ $labels == Lectern/development-agent ]] || fail 'Unexpected image labels.'

options=(--pull=never --rm --http-proxy=false
    --userns=keep-id:uid=10001,gid=10001 --user=10001:10001
    --cap-drop=all --security-opt=no-new-privileges
    --mount "type=bind,source=$repo_root,destination=/workspace"
    --mount "type=bind,source=$repo_root/.git,destination=/workspace/.git,ro")
if [[ $mode == --check ]]; then
    # No authentication, network, persistent credential volume, or model calls.
    exec podman run "${options[@]}" --network=none -i "$image" /bin/bash -s <<'CHECKS'
set -euo pipefail
id
codex --version
bwrap --version
codex --no-daemon sandbox --permission-profile :workspace --cd /workspace -- /bin/sh -c '
    set -eu
    printf verified > /workspace/.cache/sandbox-proof
    if ( : > /home/developer/lectern-unexpected-write ) 2>/dev/null; then
        printf "ERROR: nested sandbox allowed a home write\n" >&2
        exit 1
    fi
    test ! -e /home/sawyer-greaves
    printf "Nested sandbox: project write allowed, home write denied, host home absent\n"
'
CHECKS
fi

[[ -t 0 && -t 1 ]] || fail 'Login and agent use require an interactive Ubuntu terminal.'
printf 'This manually started container gets outbound networking for login/model calls.\n'
printf 'It has no host home, SSH, browser, engine socket, or desktop mounts.\n'
printf 'Login state stays in the container-managed lectern-agent-home volume.\n'
options+=(-it --network=slirp4netns:allow_host_loopback=false
    --volume lectern-agent-home:/home/developer)
if [[ $mode == --login ]]; then
    exec podman run "${options[@]}" "$image" codex login --device-auth
fi

exec podman run "${options[@]}" "$image" codex \
    --no-daemon --sandbox workspace-write --ask-for-approval on-request --cd /workspace \
    'Read SPEC.md, AGENTS.md, and NOTES.md. Continue Milestone 0 only. First verify your own container mounts, user, capabilities, and sandbox operation. Software installation, dependency downloads, and desktop integration require manual user approval. Build the smallest native Rust/GTK4/Libadwaita window only after verifying your execution boundary. Record observed results and stop for user testing and approval before Milestone 1.'
