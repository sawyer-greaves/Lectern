# Optional MP4/H.264/AAC decoder layer. Manual approval required to build.
# Build context is dev/ only; no host packages or Rust dependencies installed.
FROM localhost/lectern-dev:milestone5-pdf
USER 0:0
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install --no-install-recommends -y \
        gstreamer1.0-libav
LABEL org.lectern.project="Lectern" \
      org.lectern.role="development-media"
USER 10001:10001
