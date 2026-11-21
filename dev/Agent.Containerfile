# Context: .cache/agent-build/, containing ONLY the two reviewed executables.
# Build only after manual approval. Never pull or use networking for this image.
FROM localhost/lectern-dev:milestone0

LABEL org.lectern.project="Lectern" \
      org.lectern.role="development-agent"

COPY --chmod=0755 codex /usr/local/bin/codex
COPY --chmod=0755 bwrap /usr/local/bin/bwrap

# Inherits USER 10001:10001, /workspace, and development cache locations.
# Login state is created later by the user in a separate container-managed volume.
