# Single-page PDF figures: runtime-only Poppler GLib ABI, no Rust downloads.
FROM localhost/lectern-dev:milestone1
USER 0:0
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install --no-install-recommends -y \
        libpoppler-glib8t64
LABEL org.lectern.project="Lectern" \
      org.lectern.role="development-pdf"
USER 10001:10001
