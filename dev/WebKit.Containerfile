# Incremental Milestone 1 image. Build context is dev/ only.
FROM localhost/lectern-dev:milestone0

USER 0:0
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install --no-install-recommends -y \
        libwebkitgtk-6.0-dev

LABEL org.lectern.project="Lectern" \
      org.lectern.role="development-webkit"
USER 10001:10001
